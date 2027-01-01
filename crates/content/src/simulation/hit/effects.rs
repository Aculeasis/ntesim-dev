use super::calculation::{CalculatedHit, RolledHit};
use super::*;
use crate::simulation::hit_history::{ConnectedHit, HitDetails, SettledHit};

pub(super) struct HitOutcome {
    pub hit_index: usize,
    pub applied_hp_loss: u64,
    pub connected: bool,
    pub critical: bool,
    pub target_defeated: bool,
}

pub(super) fn apply_damage(
    ctx: &mut EventContext<'_>,
    delivery: &HitDelivery,
    preview: &mut Option<ntesim_core::buffs::dispatch::BuffPreview>,
    calculated: CalculatedHit,
    rolled: RolledHit,
) -> Result<HitOutcome, String> {
    let HitIdentity {
        command_index,
        actor_index,
        target_index,
        ..
    } = delivery.identity;
    let _ability_id = &delivery.ability_id;
    let atk_rate = delivery.atk_rate;
    let scaling_stat = delivery.scaling_stat;
    let metadata = &delivery.metadata;
    let request = ctx.request;
    let state = &mut *ctx.state;
    let (report_command_index, autonomous_event_index) =
        state.origins.identify(request, command_index)?;
    let trace = &mut *ctx.trace;
    let actor_config = &request.actors[actor_index];
    let target = &state.targets[target_index];
    let non_crit = calculated.non_crit;
    let crit_damage = calculated.crit_damage;
    let rate = calculated.crit_rate;
    let critical = rolled.critical;
    let damage_exact = rolled.damage;
    let dmg_u64 = damage_exact.round_u64()?;
    let mut target_vitals = ntesim_core::state::VitalState::new(
        target.hp_current,
        target.hp_max,
        ntesim_core::state::ShieldOrder::OldestFirst,
    )
    .map_err(|error| format!("target vital state failed: {error:?}"))?;
    let settlement = target_vitals
        .damage(dmg_u64)
        .map_err(|error| format!("target damage settlement failed: {error:?}"))?;
    let applied_hp_loss = settlement.hp_lost;
    let target_defeated = settlement.died;
    // Exact contact commits the status even if damage rounds to zero.
    if let Some(preview) = preview.take()
        && damage_exact.is_zero()
    {
        preview.restore(&mut state.buffs);
    }
    state.targets[target_index].hp_current = target_vitals.hp();
    state.hits_settled = state
        .hits_settled
        .checked_add(1)
        .ok_or("settled hit count overflow")?;
    state.add_rounded_damage(dmg_u64)?;
    if rolled.uses_actor_rate
        && let Some(stats) = ctx.hits.crit_overcap.get_mut(actor_index)
    {
        stats.record(rate, dmg_u64)?;
    }
    let hit_index = ctx.hits.len();
    let switch_origin = if let Some(parent) = delivery.identity.parent_hit_index {
        ctx.hits
            .get(parent)
            .ok_or("Follow-up damage parent missing")?
            .switch_origin
            .clone()
    } else {
        super::super::GameSwitchOrigin::support(request, command_index)
    };
    let metadata_id = state.intern_action_packet_metadata(metadata)?;
    let static_general_damage_bonus =
        ExactFraction::from_ratio(actor_config.static_stats.damage_bonus)?;
    ctx.hits.push(
        SettledHit {
            parent_hit_index: delivery.identity.parent_hit_index,
            autonomous_event_index,
            switch_origin,
            command_index: report_command_index,
            time_us: state.current_time_us,
            actor_index,
            target_index,
            metadata_id,
            rounded_damage: dmg_u64,
            applied_hp_loss,
        },
        metadata,
        || {
            use crate::simulation::hit_history::DamageRoll;
            Some(if let Some(variants) = calculated.variants {
                use crate::simulation::hit_history::VariantDraw;
                DamageRoll::Variants {
                    damage: variants.ok()?,
                    draw: if rolled.sampled {
                        VariantDraw::Actor(rate)
                    } else {
                        VariantDraw::Fixed(critical)
                    },
                    overcap: request.relaxed_crit
                        && rolled.uses_actor_rate
                        && rate.numerator > rate.denominator,
                }
            } else if rolled.sampled {
                DamageRoll::Actor {
                    rate,
                    damage: DamageRoll::alternatives(non_crit, crit_damage)?,
                }
            } else {
                DamageRoll::Fixed
            })
        },
        || HitDetails {
            active_actor_index: state.active_actor_index,
            cast_instance: (delivery.playback || metadata.binding.retained_playback).then_some(1),
            damage_base_override: calculated.damage_base_override,
            control_applications: Vec::new(),
            break_contribution: None,
            static_general_damage_bonus,
            static_element_damage_bonus: calculated.static_element_bonus,
            static_mental_damage_bonus: calculated.static_mental_bonus,
            scaling_stat,
            scaling_rate: atk_rate,
            non_crit_damage: non_crit,
            crit_damage,
            crit_rate: rate,
            critical,
            damage: damage_exact,
            crit_sample: rolled.crit_sample,
        },
    );

    if state.record_detail {
        let stacks = crate::gear::active_stacks(&state.buffs, actor_index);
        trace.detail(|| GameEventReceipt {
            time_us: state.current_time_us,
            phase: "HitDelivery".into(),
            event_kind: "hit_damage".into(),
            active_actor: state.active_actor_index,
            hit_index: Some(hit_index),
            from_actor: None,
            to_actor: None,
            energy_change: None,
            energy_fanout: None,
            data: (stacks > 0).then(|| GameEventPayload {
                stacks: Some(stacks),
                ..Default::default()
            }),
        });
    }

    Ok(HitOutcome {
        hit_index,
        applied_hp_loss,
        target_defeated,
        critical,
        connected: !damage_exact.is_zero(),
    })
}

pub(super) fn after_damage(
    ctx: &mut EventContext<'_>,
    delivery: &HitDelivery,
    outcome: &HitOutcome,
) -> Result<(), String> {
    let HitIdentity {
        command_index,
        actor_index,
        target_index,
        ..
    } = delivery.identity;
    let ability_id = &delivery.ability_id;
    let metadata = &delivery.metadata;
    let request = ctx.request;
    let actor_config = &request.actors[actor_index];
    let applied_hp_loss = outcome.applied_hp_loss;
    let target_defeated = outcome.target_defeated;
    let connected_hit = outcome.connected;
    let separate_parry_packet = metadata.packet.is_separate_parry();
    let arc_packet = metadata.packet.is_arc_chain();
    let (authored_command_index, autonomous_event_index) =
        ctx.state.origins.identify(request, command_index)?;
    // Autonomous effects such as Linko's field pulses can use an Ultimate
    // damage row without being a direct hit from the player's action.
    if authored_command_index.is_some() {
        observe_positive_direct(ctx, delivery, outcome, separate_parry_packet, arc_packet)?;
    }
    let state = &mut *ctx.state;
    let queue = &mut *ctx.queue;
    let seq = &mut *ctx.sequence;
    let trace = &mut *ctx.trace;
    if !separate_parry_packet && !arc_packet {
        let active_gained = crate::simulation::energy::ordinary_hit_grants(
            request,
            &request.actors,
            &mut state.actors,
            state.active_actor_index,
            command_index,
            outcome.hit_index,
            actor_index,
            target_index,
            state.origins.aim_target(request, command_index),
            applied_hp_loss,
            delivery.identity.resource_multiplier,
            metadata,
            trace,
            state.current_time_us,
        )?;
        let active_actor = state.active_actor_index;
        crate::simulation::energy::notify_active_actor_energy_gain(
            &mut crate::runtime_api::CallbackContext {
                state,
                request,
                queue,
                sequence: seq,
                trace,
            },
            active_actor,
            active_gained,
        )?;
    }
    let mut controls = crate::runtime_api::HitControls::default();
    if connected_hit && !separate_parry_packet && !arc_packet {
        // Kit hits have always observed whole units (e.g. Shinku's Defiant
        // Spirit). Keep that threshold while excluding overflow.
        let active_energy_before = state.actors[state.active_actor_index].energy.current();
        crate::registry::on_hit(&mut crate::runtime_api::ActorHitContext {
            hit_index: outcome.hit_index,
            packet_group_id: metadata.binding.energy_group_id.as_deref(),
            resource_multiplier: delivery.identity.resource_multiplier,
            authored_command_index,
            autonomous_event_index,
            target_alive: !target_defeated,
            controls: &mut controls,
            applied_hp_loss,
            active_actor_index: state.active_actor_index,
            command_index,
            request,
            action_metadata: &metadata.action,
            target_level: request.targets[target_index].level,
            queue,
            sequence: seq,
            config: actor_config,
            actor_index,
            ability_id,
            damage_effect_id: &delivery.damage_effect_id,
            world_time_us: state.mode_clock.relative_us(),
            time_us: state.current_time_us,
            target_index,
            target_airborne: state.targets[target_index].airborne_until_us > state.current_time_us,
            buffs: &mut state.buffs,
            actor: &mut state.actors[actor_index],
            trace,
        })?;
        if let Some(receipt) = ctx.hits.receipt_mut(outcome.hit_index) {
            receipt
                .control_applications
                .clone_from(&controls.applications);
        }
        let active_actor = ctx.state.active_actor_index;
        let active_gained = ctx.state.actors[active_actor].energy.current() > active_energy_before;
        crate::simulation::energy::notify_active_actor_energy_gain(
            &mut crate::runtime_api::CallbackContext {
                state: ctx.state,
                request: ctx.request,
                queue: ctx.queue,
                sequence: ctx.sequence,
                trace: ctx.trace,
            },
            active_actor,
            active_gained,
        )?;
    }
    if connected_hit && !separate_parry_packet {
        trigger_equipment_hit(ctx, delivery, outcome, controls.attempted)?;
    }
    if target_defeated {
        observe_party_defeat(ctx, actor_index, target_index)?;
    }
    let state = &mut *ctx.state;
    let queue = &mut *ctx.queue;
    let seq = &mut *ctx.sequence;
    let trace = &mut *ctx.trace;
    if target_defeated {
        crate::characters::team::on_target_defeated(request, state, target_index, trace)?;
        if !separate_parry_packet {
            for (config, actor) in request.actors.iter().zip(&mut state.actors) {
                crate::registry::on_target_defeated(config, actor, state.current_time_us)?;
            }
            crate::gear::on_target_defeated(
                &mut crate::runtime_api::CallbackContext {
                    state,
                    request,
                    queue,
                    sequence: seq,
                    trace,
                },
                actor_index,
                target_index,
            )?;
        }
        super::super::reactions::clear_target_statuses(&mut state.buffs, target_index);
    }
    if !separate_parry_packet {
        use super::super::break_damage::BreakTrigger;
        super::super::break_state::schedule_unbalance(
            state,
            queue,
            seq,
            match delivery.original_support {
                Some(id) => BreakTrigger::OriginalSupport(id),
                None => BreakTrigger::Command(command_index),
            },
            actor_index,
            target_index,
            super::super::break_state::GaugeChange::for_packet(
                actor_config,
                &state.actors[actor_index],
                command_index,
                ability_id,
                &metadata.packet,
            )?,
            connected_hit,
            target_defeated,
        )?;
    }
    if connected_hit && !target_defeated && !separate_parry_packet {
        crate::gear::on_broken_target_hit(
            &mut crate::runtime_api::CallbackContext {
                state,
                request,
                queue,
                sequence: seq,
                trace,
            },
            actor_index,
            target_index,
        )?;
    }
    if connected_hit && !separate_parry_packet && !arc_packet {
        crate::registry::on_connected_packet(
            &mut crate::runtime_api::CallbackContext {
                state,
                request,
                queue,
                sequence: seq,
                trace,
            },
            command_index,
            &ConnectedHit {
                hit: &ctx.hits[outcome.hit_index],
                companion_damage: ctx
                    .hits
                    .group
                    .as_ref()
                    .map_or(&[], |group| group.damage(outcome.hit_index)),
                damage_effect_id: &delivery.damage_effect_id,
                energy_group_id: delivery.metadata.binding.energy_group_id.as_deref(),
            },
        )?;
    }
    Ok(())
}

fn observe_party_defeat(
    ctx: &mut EventContext<'_>,
    owner: usize,
    target: usize,
) -> Result<(), String> {
    crate::registry::on_party_target_defeated(
        &mut crate::runtime_api::CallbackContext {
            state: ctx.state,
            request: ctx.request,
            queue: ctx.queue,
            sequence: ctx.sequence,
            trace: ctx.trace,
        },
        owner,
        target,
    )
}

fn observe_positive_direct(
    ctx: &mut EventContext<'_>,
    delivery: &HitDelivery,
    outcome: &HitOutcome,
    parry: bool,
    arc: bool,
) -> Result<(), String> {
    if outcome.applied_hp_loss == 0 || parry || arc {
        return Ok(());
    }
    crate::registry::observe_team_direct_hit(
        &mut crate::runtime_api::CallbackContext {
            state: ctx.state,
            request: ctx.request,
            queue: ctx.queue,
            sequence: ctx.sequence,
            trace: ctx.trace,
        },
        delivery.identity.command_index,
        delivery.identity.actor_index,
        delivery.identity.target_index,
        &delivery.metadata,
    )
}

fn trigger_equipment_hit(
    ctx: &mut EventContext<'_>,
    delivery: &HitDelivery,
    outcome: &HitOutcome,
    attempted_control: Option<crate::simulation::GameControlKind>,
) -> Result<(), String> {
    let HitIdentity {
        command_index,
        actor_index,
        target_index,
        ..
    } = delivery.identity;
    let metadata = &delivery.metadata;
    let applied_hp_loss = outcome.applied_hp_loss;
    let mut hit_context = ctx.equipment_hit(
        command_index,
        actor_index,
        target_index,
        &delivery.ability_id,
        metadata,
    );
    if applied_hp_loss > 0 {
        crate::registry::on_hp_loss_hit(&mut hit_context)?;
        crate::gear::on_hp_loss_hit(
            &mut hit_context,
            metadata.binding.energy_group_id.as_deref(),
        )?;
    }
    if let Some(kind) = attempted_control {
        crate::gear::on_control_attempt(&mut hit_context, kind)?;
    }
    crate::gear::on_hit(&mut hit_context, outcome.critical, target_index)?;
    if applied_hp_loss > 0 {
        let callback_time_us = ctx.state.current_time_us;
        crate::gear::on_team_hit(
            &mut crate::runtime_api::CallbackContext {
                state: ctx.state,
                request: ctx.request,
                queue: ctx.queue,
                sequence: ctx.sequence,
                trace: ctx.trace,
            },
            actor_index,
            &metadata.packet,
            callback_time_us,
        )?;
    }
    Ok(())
}
