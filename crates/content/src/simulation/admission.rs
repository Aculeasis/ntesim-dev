use super::events::{GameEventData, ScheduledGameEvent};
use super::{
    ExactFraction, GameActionCommand, GameEventPayload, GameEventReceipt, NativeScalingStat,
};
use crate::execution::CausalPriority;
use crate::formula::Ratio;
mod normal_input;
mod utility;

/// The route that admitted the invocation, independent of the packet it delivers.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum AdmissionOrigin {
    Authored,
    PlayerInput,
    SupportDispatch,
}

pub(super) fn admit(
    ctx: &mut super::context::EventContext<'_>,
    command_index: usize,
) -> Result<Option<super::rejection::AdmissionFailure>, String> {
    let command = &ctx.request.actions[command_index];
    let resource_result = match *command {
        GameActionCommand::SetMenacingGaze {
            actor_index,
            stacks,
            ..
        } => {
            let on_field = ctx.state.active_actor_index == actor_index;
            let setter = crate::registry::lookup_kit(&ctx.request.actors[actor_index].character_id)
                .and_then(|kit| kit.menacing_gaze())
                .ok_or("Setting Menacing Gaze requires Shinku in the party.")?;
            setter(
                &ctx.request.actors[actor_index],
                &mut ctx.state.actors[actor_index],
                on_field,
                stacks,
            )
        }
        GameActionCommand::SetCycleEnergy {
            actor_index,
            energy,
            ..
        } => {
            let actor = &mut ctx.state.actors[actor_index];
            actor.cycle_ledger.set_energy(&mut actor.cycle, energy)
        }
        GameActionCommand::TargetGauge {
            target_index,
            gauge,
            ..
        } => {
            return super::break_state::admit_authored(ctx, command_index, target_index, gauge);
        }
        GameActionCommand::PlayerInput {
            actor_index,
            input,
            critical_success,
            ..
        } => {
            return super::inputs::admit(ctx, command_index, actor_index, input, critical_success);
        }
        _ => return admit_ability(ctx, command_index, command, None, AdmissionOrigin::Authored),
    };
    Ok(resource_result
        .err()
        .map(|message| super::rejection::AdmissionFailure {
            reason: super::GameAdmissionReason::Other {
                message: message.clone(),
            },
            message,
        }))
}

fn unpack_command(command: &GameActionCommand) -> AdmittedInvocation {
    match command {
        GameActionCommand::InvokeAbility {
            actor_index,
            ability_id,
            array_index,
            damage_effect_id,
            atk_rate,
            scaling_stat,
            energy_cost,
            recovery_us,
            cooldown_us,
            hit_delay_us,
            ..
        } => AdmittedInvocation {
            actor_idx: *actor_index,
            ability_id: ability_id.clone(),
            arr_idx: *array_index,
            damage_effect_id: damage_effect_id.clone(),
            atk_rate: *atk_rate,
            scaling_stat: *scaling_stat,
            energy_cost: *energy_cost,
            recovery_us: *recovery_us,
            cooldown_us: *cooldown_us,
            hit_delay_us: *hit_delay_us,
            utility: None,
        },
        _ => unreachable!(),
    }
}

struct AdmittedInvocation {
    actor_idx: usize,
    ability_id: String,
    arr_idx: usize,
    damage_effect_id: String,
    atk_rate: Ratio,
    scaling_stat: NativeScalingStat,
    energy_cost: u64,
    recovery_us: u64,
    cooldown_us: u64,
    hit_delay_us: u64,
    utility: Option<crate::runtime_api::UtilityInvocation>,
}

struct EnergySpendTrace<'a> {
    actor_idx: usize,
    command_index: usize,
    ability_id: &'a str,
    cost: u64,
    energy_before: u64,
    energy_after: u64,
    charge_before: ExactFraction,
    charge_after: ExactFraction,
    utility_id: Option<&'a str>,
}

fn resolve_action_selection(
    request: &super::GameScenarioRequest,
    command_index: usize,
    config: &super::GameActorConfig,
    actor: &super::state::ActorRuntime,
    time_us: u64,
    cmd: &mut AdmittedInvocation,
    prepared: &super::metadata::ActionPacketMetadata,
) -> Result<
    Result<Option<super::metadata::ActionPacketMetadata>, super::rejection::AdmissionFailure>,
    String,
> {
    if let Some(selected) =
        crate::registry::utility_invocation(config, actor, &cmd.ability_id, time_us)
    {
        return Ok(Ok(Some(utility::select(cmd, prepared, selected))));
    }
    let held = match crate::registry::held_normal_override(request, command_index, actor, time_us) {
        Ok(selected) => selected,
        Err(message) => {
            return Ok(Err(super::rejection::AdmissionFailure {
                reason: super::GameAdmissionReason::Other {
                    message: message.clone(),
                },
                message,
            }));
        }
    };
    let replacement = if let Some(input) = request.plunge_inputs.get(&command_index) {
        crate::registry::lookup_kit(&config.character_id)
            .map_or(Ok(None), |kit| kit.plunge_override(actor, *input, time_us))?
    } else {
        held.or_else(|| crate::registry::normal_action_override(config, actor, time_us))
    };
    let selected = normal_input::select(
        request,
        config,
        actor,
        replacement,
        &cmd.ability_id,
        cmd.arr_idx,
        prepared,
    )?;
    if let Some(selection) = &selected {
        cmd.damage_effect_id = selection.metadata.packet.damage_effect_id.clone();
        cmd.arr_idx = selection.coordinate;
        cmd.atk_rate = selection.rate;
        cmd.scaling_stat = selection.scaling;
        if let Some((recovery, delay)) = selection.timing {
            cmd.recovery_us = recovery;
            cmd.hit_delay_us = delay;
        }
    }
    Ok(Ok(selected.map(|s| s.metadata)))
}

fn apply_actor_admission_lock(
    actor: &mut super::state::ActorRuntime,
    ability_id: &str,
    primary_slot: Option<super::metadata::PrimaryActionSlot>,
    energy_cost: u64,
    timing: ntesim_core::kernel::action::TimingAdmission,
    time_us: u64,
    preserve_cooldown: bool,
) -> Result<(u64, ExactFraction), String> {
    if matches!(
        primary_slot,
        Some(
            super::metadata::PrimaryActionSlot::Skill
                | super::metadata::PrimaryActionSlot::Ultimate
        )
    ) {
        actor.aiming = false;
    }
    let energy_before = actor.combat_energy_whole(time_us)?;
    let charge_remainder = actor.charge_remainder;
    actor.spend_energy(energy_cost)?;
    actor.locked_until_us = timing.locked_until_us;
    actor.single_support_start_us = None;
    if !preserve_cooldown {
        actor
            .ability_cooldowns
            .insert(ability_id.to_string(), timing.ready_at_us);
    }
    actor.last_action_start_us = time_us;
    Ok((energy_before, charge_remainder))
}

fn record_admission_trace(
    trace: &mut crate::simulation::GameTrace,
    time_us: u64,
    active_actor: usize,
    spend: EnergySpendTrace<'_>,
) {
    trace.detail(|| GameEventReceipt {
        time_us,
        phase: "ActionAdmission".into(),
        event_kind: if spend.utility_id.is_some() {
            "utility_ability"
        } else {
            "invoke_ability"
        }
        .into(),
        active_actor,
        hit_index: None,
        from_actor: Some(spend.actor_idx),
        to_actor: None,
        energy_change: Some(super::GameEnergyReceipt::Spend(
            super::GameEnergySpendReceipt {
                source: super::GameEnergySpendSource::AbilityCost,
                source_actor_index: spend.actor_idx,
                recipient_actor_index: spend.actor_idx,
                command_index: spend.command_index,
                ability_id: spend.ability_id.to_string(),
                energy_before: spend.energy_before,
                spent: spend.cost,
                energy_after: spend.energy_after,
                charge_remainder_before: (!spend.charge_before.is_zero())
                    .then_some(spend.charge_before),
                charge_remainder_after: (!spend.charge_after.is_zero())
                    .then_some(spend.charge_after),
            },
        )),
        energy_fanout: None,
        data: spend.utility_id.map(|utility| GameEventPayload {
            utility_id: Some(utility.to_string()),
            ..Default::default()
        }),
    });
}

fn enqueue_hit_delivery(
    queue: &mut crate::simulation::timer_queue::EventQueue,
    seq: &mut u64,
    time_us: u64,
    command_index: usize,
    cmd: &AdmittedInvocation,
    target_index: usize,
    metadata: std::sync::Arc<super::metadata::ActionPacketMetadata>,
) -> Result<u64, String> {
    let hit_time_us = time_us
        .checked_add(cmd.hit_delay_us)
        .ok_or("hit delivery deadline overflow")?;
    *seq = seq.checked_add(1).ok_or("event sequence overflow")?;
    queue.push(ScheduledGameEvent {
        time_us: hit_time_us,
        priority: CausalPriority::HitDelivery,
        seq: *seq,
        data: GameEventData::HitDelivery {
            command_index,
            actor_index: cmd.actor_idx,
            target_index,
            ability_id: cmd.ability_id.clone(),
            damage_effect_id: cmd.damage_effect_id.clone(),
            atk_rate: cmd.atk_rate,
            scaling_stat: cmd.scaling_stat,
            metadata,
        },
    });
    Ok(hit_time_us)
}

pub(super) fn admit_ability(
    ctx: &mut super::context::EventContext<'_>,
    command_index: usize,
    command: &GameActionCommand,
    resolved: Option<super::metadata::SharedPacketMetadata>,
    origin: AdmissionOrigin,
) -> Result<Option<super::rejection::AdmissionFailure>, String> {
    let request = ctx.request;
    // Keep every skippable rejection before the first state change.
    let state = &*ctx.state;
    let mut cmd = unpack_command(command);

    // The startup blocks new player commands, including switches. A queued
    // entry continues the already admitted switch independently of the Arc.
    if origin != AdmissionOrigin::SupportDispatch
        && let Some(until_us) = crate::gear::arc::Arc::startup_recovery_deadline(
            &state.actors[cmd.actor_idx],
            state.current_time_us,
        )
    {
        let message = format!(
            "ARC_UNAVAILABLE: actor {}; Black Tome startup is pending until {until_us}us",
            cmd.actor_idx
        );
        return Ok(Some(super::rejection::AdmissionFailure {
            reason: super::GameAdmissionReason::Recovery { until_us },
            message,
        }));
    }

    let config = &request.actors[cmd.actor_idx];
    let prepared = resolved
        .as_ref()
        .or_else(|| {
            ctx.prepared_packets
                .get(command_index)
                .and_then(Option::as_ref)
        })
        .ok_or("prepared ability packet missing")?;
    let research_packet = prepared.is_authored_research_packet();
    let selected_override = if research_packet {
        None
    } else {
        crate::registry::validate_ability_admission(
            request,
            config,
            &state.actors[cmd.actor_idx],
            &cmd.ability_id,
            state.current_time_us,
        )?;
        match resolve_action_selection(
            request,
            command_index,
            config,
            &state.actors[cmd.actor_idx],
            state.current_time_us,
            &mut cmd,
            prepared,
        )? {
            Ok(opt) => opt,
            Err(failure) => return Ok(Some(failure)),
        }
    };
    let selected_override = selected_override.map(super::metadata::SharedPacketMetadata::new);
    let metadata = selected_override.as_ref().unwrap_or(prepared);

    validate_packet(
        config,
        &state.actors[cmd.actor_idx],
        &cmd.ability_id,
        metadata,
        cmd.scaling_stat,
        state.current_time_us,
    )?;

    let actor = &state.actors[cmd.actor_idx];
    let recovery_override = if research_packet
        || crate::registry::lookup_kit(&config.character_id)
            .is_some_and(|kit| kit.plunge_packet(&cmd.damage_effect_id))
        || request.plunge_inputs.contains_key(&command_index)
    {
        None
    } else {
        crate::registry::input_recovery(
            request,
            config,
            actor,
            &crate::runtime_api::RecoveryInput {
                ability: &cmd.ability_id,
                hold: request.hold_inputs.get(&command_index).copied(),
                approach: request.approach_inputs.contains(&command_index),
                ..Default::default()
            },
            state.current_time_us,
            crate::runtime_api::RecoveryPhase::Admission,
        )?
    };
    // A timestamped Ultimate can cut the animation. All state, cost and
    // cooldown checks still run before committing the replacement cast.
    use crate::registry::traits::UltimateInterrupt;
    let authored_ultimate = request.uses_source_timing()
        && !research_packet
        && origin == AdmissionOrigin::Authored
        && metadata.action.primary_slot == Some(super::metadata::PrimaryActionSlot::Ultimate);
    let interrupt = if authored_ultimate
        && actor.interruptible_cast
        && let Some(kit) = actor.character.kit()
    {
        kit.ultimate_interrupt(actor)
    } else {
        UltimateInterrupt::Blocked
    };
    let cancel_domain = actor.action_clock.filter(|_| {
        interrupt != UltimateInterrupt::Blocked
            && state.current_time_us < actor.locked_until_us
            && actor
                .character
                .kit()
                .and_then(|kit| kit.producer_release(actor))
                .is_none_or(|release| release > state.current_time_us)
    });
    let replace_skill_pause = interrupt == UltimateInterrupt::SkillPause
        && state
            .cinematic_casts
            .get(&cmd.actor_idx)
            .is_some_and(|cast| actor.redirect_cast == Some(cast.context.generation as usize));
    let owner_cost = (!research_packet)
        .then(|| state.actors[cmd.actor_idx].owner_energy())
        .flatten()
        .map(|pool| pool.cost(&cmd.ability_id));
    let ordinary_cost = if owner_cost.is_some() {
        0
    } else {
        cmd.energy_cost
    };
    let timing = match state.prepare_ability_with_timing(
        cmd.actor_idx,
        &cmd.ability_id,
        ordinary_cost,
        cmd.recovery_us,
        cmd.cooldown_us,
        super::state::AbilityTimingOverrides {
            replace_skill_pause,
            recovery_lock: if interrupt != UltimateInterrupt::Blocked {
                Some(state.current_time_us)
            } else {
                recovery_override
            },
            ready_at: if research_packet {
                None
            } else {
                cmd.utility.map(|action| action.ready_at_us).or_else(|| {
                    crate::registry::cooldown_override(
                        config,
                        &state.actors[cmd.actor_idx],
                        &cmd.ability_id,
                        &cmd.damage_effect_id,
                    )
                })
            },
        },
    ) {
        Ok(timing) => timing,
        Err(error) => return Ok(Some(error)),
    };

    if !research_packet
        && let Some(failure) = crate::registry::resource_admission_failure(
            request,
            command_index,
            config,
            &state.actors[cmd.actor_idx],
            &cmd.ability_id,
            state.current_time_us,
            state.combat_stamina.as_ref(),
        )
    {
        return Ok(Some(failure));
    }
    let mut team_hp_buf = [crate::runtime_api::TeamMemberHp::default(); 4];
    let team_hp_len = team_hp_snapshot(state, &mut team_hp_buf)?;
    let team_hp_snapshot = &team_hp_buf[..team_hp_len];

    let state = &mut *ctx.state;
    let queue = &mut *ctx.queue;
    let seq = &mut *ctx.sequence;
    let trace = &mut *ctx.trace;
    let actor = &mut state.actors[cmd.actor_idx];
    let (energy_before, charge_remainder) = apply_actor_admission_lock(
        actor,
        &cmd.ability_id,
        metadata.action.primary_slot,
        ordinary_cost,
        timing,
        state.current_time_us,
        cmd.utility.is_some()
            || crate::registry::preserves_cooldown(config, &cmd.ability_id, &cmd.damage_effect_id),
    )?;

    if authored_ultimate {
        queue.inherit_hit_pauses(cmd.actor_idx, command_index, cancel_domain);
    }
    if let Some(domain) = cancel_domain {
        let kit = actor.character.kit();
        queue.interrupt_cast(domain, |effect, remaining| {
            kit.is_some_and(|kit| kit.launched_contact(effect, remaining))
        });
    }
    let cost = owner_cost.unwrap_or(cmd.energy_cost);
    record_admission_trace(
        trace,
        state.current_time_us,
        state.active_actor_index,
        EnergySpendTrace {
            actor_idx: cmd.actor_idx,
            command_index,
            ability_id: &cmd.ability_id,
            cost,
            energy_before,
            energy_after: energy_before
                .checked_sub(cost)
                .ok_or("admitted energy cost exceeds balance")?,
            charge_before: charge_remainder,
            charge_after: actor.charge_remainder,
            utility_id: cmd.utility.map(|action| action.ability_id),
        },
    );

    let hit_time_us = enqueue_hit_delivery(
        queue,
        seq,
        state.current_time_us,
        command_index,
        &cmd,
        request.aim_target(command_index),
        metadata.clone(),
    )?;

    let actor_config = &request.actors[cmd.actor_idx];
    let mut cast_ctx = crate::runtime_api::CastContext {
        origins: &mut state.origins,
        command_index,
        native_array_index: Some(cmd.arr_idx),
        config: actor_config,
        request,
        actor_index: cmd.actor_idx,
        active_actor_index: state.active_actor_index,
        target_index: request.aim_target(command_index),
        ability_id: &cmd.ability_id,
        action_metadata: &metadata.action,
        packet_metadata: Some(&metadata.packet),
        hit_time_us,
        world_time_us: state.mode_clock.relative_us(),
        time_us: state.current_time_us,
        buffs: &mut state.buffs,
        actor,
        stamina: state.combat_stamina.as_mut(),
        team_hp_snapshot,
        targets: &state.targets,
        queue,
        sequence: seq,
    };
    let triggers_cast = cmd.utility.is_none()
        && crate::registry::lookup_kit(&actor_config.character_id)
            .is_none_or(|kit| kit.triggers_cast_effects(&cmd.ability_id, &cmd.damage_effect_id));
    if triggers_cast {
        if research_packet {
            crate::gear::on_research_cast(&mut cast_ctx)?;
        } else {
            crate::gear::on_cast(&mut cast_ctx)?;
        }
    }
    if !research_packet {
        crate::registry::on_cast(&mut cast_ctx)?;
    }

    finish_admission(ctx, command_index, &cmd, metadata, origin, triggers_cast)?;
    Ok(None)
}

fn finish_admission(
    ctx: &mut super::context::EventContext<'_>,
    command_index: usize,
    cmd: &AdmittedInvocation,
    metadata: &super::metadata::SharedPacketMetadata,
    origin: AdmissionOrigin,
    triggers_cast: bool,
) -> Result<(), String> {
    let request = ctx.request;
    let state = &mut *ctx.state;
    let research_packet = metadata.is_authored_research_packet();
    if !research_packet {
        use super::metadata::{InputActionRole, PrimaryActionSlot};
        state.actors[cmd.actor_idx].interruptible_cast = origin != AdmissionOrigin::SupportDispatch
            && (matches!(
                metadata.action.primary_slot,
                Some(PrimaryActionSlot::Normal | PrimaryActionSlot::Skill)
            ) || matches!(
                metadata.action.input_role,
                Some(InputActionRole::CriticalRiposte | InputActionRole::ParryAttack)
            ));
        super::pause::committed(
            state,
            request,
            ctx.queue,
            ctx.sequence,
            cmd.actor_idx,
            command_index,
            metadata.action.primary_slot,
            &cmd.ability_id,
            &cmd.damage_effect_id,
        )?;
        if triggers_cast {
            crate::characters::team::observe_admission(
                request,
                state,
                cmd.actor_idx,
                command_index,
                &metadata.action,
                ctx.trace,
                ctx.queue,
                ctx.sequence,
            )?;
        }
    }
    if state.record_detail {
        ctx.action_metadata_ledger.detail.push(admission_receipt(
            request,
            state,
            command_index,
            cmd.actor_idx,
            &cmd.ability_id,
            metadata,
        )?);
    } else if cmd.utility.is_none() && origin != AdmissionOrigin::PlayerInput {
        // A control's own invocation is counted by its player receipt.
        ctx.action_metadata_ledger.compact.push((
            cmd.actor_idx,
            super::report_actions::admitted_kind(
                metadata.action.input_role,
                metadata.action.primary_slot,
            ),
        ));
    }
    if !triggers_cast {
        return Ok(());
    }
    crate::gear::observe_team_admission(
        request,
        state,
        cmd.actor_idx,
        command_index,
        &metadata.action,
    )?;
    if research_packet {
        return Ok(());
    }
    crate::registry::observe_recorded_admission(
        request,
        state,
        ctx.trace,
        origin,
        crate::registry::RecordedAdmission {
            owner: cmd.actor_idx,
            command_index,
            ability_id: &cmd.ability_id,
            array_index: cmd.arr_idx,
            damage_effect_id: &cmd.damage_effect_id,
            atk_rate: cmd.atk_rate,
            scaling_stat: cmd.scaling_stat,
            hit_delay_us: cmd.hit_delay_us,
            metadata,
        },
    )?;
    Ok(())
}

fn validate_packet(
    config: &super::GameActorConfig,
    actor: &super::state::ActorRuntime,
    ability_id: &str,
    metadata: &super::metadata::ActionPacketMetadata,
    scaling_stat: super::NativeScalingStat,
    time_us: u64,
) -> Result<(), String> {
    if scaling_stat.uses_hp()
        && !crate::build::supports_hp_packet(
            &config.character_id,
            ability_id,
            &metadata.packet.damage_effect_id,
        )
    {
        return Err("HP scaling is unsupported for this native owner/action/packet".into());
    }
    if metadata.is_authored_research_packet() {
        return Ok(());
    }
    crate::registry::validate_packet_admission(
        config,
        actor,
        ability_id,
        &metadata.packet.damage_effect_id,
        time_us,
    )
}

pub(crate) fn team_hp_snapshot(
    state: &super::state::GameSimulatorState,
    out: &mut [crate::runtime_api::TeamMemberHp; 4],
) -> Result<usize, String> {
    let count = state.actors.len().min(4);
    let max_hp = super::state::HpMaxModifiers::new(&state.buffs);
    for (index, actor) in state.actors.iter().enumerate().take(count) {
        out[index] = crate::runtime_api::TeamMemberHp {
            current: actor.hp,
            max: max_hp.for_actor(index, actor)?,
            body_present: crate::registry::body_present(state, index),
        };
    }
    Ok(count)
}

fn admission_receipt(
    request: &super::GameScenarioRequest,
    state: &mut super::state::GameSimulatorState,
    command_index: usize,
    actor_index: usize,
    ability_id: &str,
    metadata: &super::metadata::SharedPacketMetadata,
) -> Result<super::ActionMetadataOccurrence, String> {
    let metadata_id = state.intern_action_packet_metadata(metadata)?;
    Ok(super::ActionMetadataOccurrence {
        switch_origin: super::GameSwitchOrigin::support(request, command_index),
        command_indices: vec![command_index],
        actor_index,
        ability_id: ability_id.into(),
        damage_effect_id: metadata.packet.damage_effect_id.clone(),
        metadata_id,
        energy_group_id: metadata.binding.energy_group_id.clone(),
    })
}
