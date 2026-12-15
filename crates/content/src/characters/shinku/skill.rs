use super::events::Event;
use super::parameters::PARAMETERS;
use super::passive;
use super::timing::{Action, Montage};
use crate::callbacks::ContentEvent;
use crate::runtime_api::{ActorHitContext, CallbackContext, CastContext};
use crate::simulation::events::{GameEventData, ScheduledGameEvent};
use crate::simulation::{ExactFraction, GameEventPayload, GameEventReceipt};
use ntesim_core::execution::CausalPriority;

pub(crate) fn is_burst_followup(effect_id: &str) -> bool {
    matches!(
        effect_id,
        "GE_Player_Shinku_UltraSkillPre_Rage_Damage" | "GE_Player_Shinku_UltraSkill_Rage_Damage"
    )
}

fn handle_melee(ctx: &mut CastContext<'_>) -> Result<(), String> {
    if ctx
        .packet_metadata
        .map(|packet| packet.damage_effect_id.as_str())
        == super::primary_packet("GA_Shinku_Melee")
    {
        let montage = Montage::normal(ctx.actor.character.shinku()?, ctx.time_us);
        let Montage::Normal {
            stage,
            rage: in_rage,
            ..
        } = montage
        else {
            unreachable!();
        };
        {
            let state = ctx.actor.character.shinku_mut()?;
            state.normal_stage = (stage + 1) % 5;
            state.normal_started_us = Some(ctx.time_us);
            state.action = ctx.request.uses_source_timing().then_some(Action {
                start: ctx.time_us,
                montage,
            });
        }
        if in_rage {
            match stage {
                0 => {
                    ctx.replace_native_primary_packet("GE_Player_Shinku_Melee1_Rage_Damage")?;
                    ctx.schedule_native_child_packet(
                        "GE_Player_Shinku_Melee1_1_Rage_Damage",
                        ctx.target_index,
                        ctx.hit_time_us,
                    )?;
                }
                1 => {
                    ctx.replace_native_primary_packet("GE_Player_Shinku_Melee2_Rage_Damage")?;
                }
                2 => {
                    ctx.replace_native_primary_packet("GE_Player_Shinku_Melee3_Rage_Damage")?;
                    for _ in 0..5 {
                        ctx.schedule_native_child_packet(
                            "GE_Player_Shinku_Melee3_1_Rage_Damage",
                            ctx.target_index,
                            ctx.hit_time_us,
                        )?;
                    }
                }
                3 => {
                    ctx.replace_native_primary_packet("GE_Player_Shinku_Melee4_Rage_Damage")?;
                    ctx.schedule_native_child_packet(
                        "GE_Player_Shinku_Melee4_1_Rage_Damage",
                        ctx.target_index,
                        ctx.hit_time_us,
                    )?;
                }
                4 => {
                    ctx.replace_native_primary_packet("GE_Player_Shinku_Melee5_Rage_Damage")?;
                }
                _ => unreachable!(),
            }
        } else {
            match stage {
                0 => {}
                1 => {
                    ctx.replace_native_primary_packet("GE_Player_Shinku_Melee1_2_Damage")?;
                    ctx.schedule_native_child_packet(
                        "GE_Player_Shinku_Melee1_2_1_Damage",
                        ctx.target_index,
                        ctx.hit_time_us,
                    )?;
                }
                2 => {
                    ctx.replace_native_primary_packet("GE_Player_Shinku_Melee1_3_Damage")?;
                    ctx.schedule_native_child_packet(
                        "GE_Player_Shinku_Melee1_3_1_Damage",
                        ctx.target_index,
                        ctx.hit_time_us,
                    )?;
                    ctx.schedule_native_child_packet(
                        "GE_Player_Shinku_Melee1_3_2_Damage",
                        ctx.target_index,
                        ctx.hit_time_us,
                    )?;
                    ctx.schedule_native_child_packet(
                        "GE_Player_Shinku_Melee1_3_3_Damage",
                        ctx.target_index,
                        ctx.hit_time_us,
                    )?;
                }
                3 => {
                    ctx.replace_native_primary_packet("GE_Player_Shinku_Melee1_4_Damage")?;
                    ctx.schedule_native_child_packet(
                        "GE_Player_Shinku_Melee1_4_1_Damage",
                        ctx.target_index,
                        ctx.hit_time_us,
                    )?;
                }
                4 => {
                    ctx.replace_native_primary_packet("GE_Player_Shinku_Melee1_5_Damage")?;
                }
                _ => unreachable!(),
            }
        }
    } else {
        let state = ctx.actor.character.shinku_mut()?;
        state.normal_stage = 0;
        state.normal_started_us = None;
        state.action = None;
    }
    Ok(())
}

pub(crate) fn on_cast(ctx: &mut CastContext<'_>) -> Result<(), String> {
    let actor_config = ctx.config;
    let ability_id = ctx.ability_id;

    if actor_config.character_id != "character:1076" {
        return Ok(());
    }

    if ability_id == "GA_Shinku_Melee" {
        handle_melee(ctx)?;
    } else {
        let state = ctx.actor.character.shinku_mut()?;
        state.normal_stage = 0;
        state.normal_started_us = None;
        state.action = None;
    }

    if matches!(
        ability_id,
        "GA_Shinku_Melee" | "GA_Shinku_Skill" | "GA_Shinku_UltraSkill" | "GA_Shinku_QTE"
    ) {
        passive::on_attack_cast(ctx)?;
    }

    super::SUPPORT.scope_explicit_cast(ctx)?;
    match ability_id {
        "GA_Shinku_Skill" => cast_skill(ctx),
        "GA_Shinku_UltraSkill" => cast_burst(ctx),
        _ => Ok(()),
    }
}

// The primary and its train are already queued. Reserve a slot only for a living aim.
fn other_box_targets<'a>(ctx: &CastContext<'a>) -> impl Iterator<Item = usize> + use<'a> {
    let targets = ctx.targets;
    let aim = ctx.target_index;
    let reserved = usize::from(targets[aim].hp_current > 0);
    (0..targets.len())
        .filter(move |&i| i != aim && targets[i].hp_current > 0)
        .take(super::parameters::BOX_TARGET_CAP - reserved)
}

// Ordinary Skill does not activate Surging Crimson.
fn cast_skill(ctx: &mut CastContext<'_>) -> Result<(), String> {
    let packet_id = ctx
        .packet_metadata
        .map(|packet| packet.damage_effect_id.as_str());
    let rage = packet_id == Some("GE_Player_Shinku_Skill1_Rage_Damage");
    if rage {
        ctx.schedule_native_child_packet(
            "GE_Player_Shinku_Skill2_Rage_Damage",
            ctx.target_index,
            ctx.hit_time_us,
        )?;
        for target_index in other_box_targets(ctx) {
            for packet in [
                "GE_Player_Shinku_Skill1_Rage_Damage",
                "GE_Player_Shinku_Skill2_Rage_Damage",
            ] {
                ctx.schedule_native_child_packet(packet, target_index, ctx.hit_time_us)?;
            }
        }
        let fading_cost = ExactFraction::new(PARAMETERS.fading_reason_max.into(), 1)?;
        let shinku = ctx.actor.character.shinku_mut()?;
        if let Some(pool) = &mut shinku.fading_reason {
            pool.spend_up_to(fading_cost)?;
        }
        shinku.skill_rage_ready_us = ctx
            .time_us
            .checked_add(PARAMETERS.skill_rage_cooldown_us)
            .ok_or("Shinku Scarlet Descent cooldown overflow")?;
        shinku.scarlet_descent_casts += 1;
        // The first three casts each unlock one Judgment for this stance.
        if shinku.scarlet_descent_casts <= 3 {
            shinku.crimson_judgment_stacks += 1;
        }

        if ctx.config.awakening.has_effect(5) {
            crate::runtime_api::increment_sequence(ctx.sequence)?;
            ctx.queue.push(ScheduledGameEvent {
                time_us: ctx.hit_time_us,
                priority: CausalPriority::ProcCallback,
                seq: *ctx.sequence,
                data: GameEventData::Content(ContentEvent::Shinku(Event::ScarletDescentHeal {
                    owner: ctx.actor_index,
                    command: ctx.command_index,
                })),
            });
        }
    } else if packet_id == Some("GE_Player_Shinku_Skill1_1_Damage") {
        for packet in [
            "GE_Player_Shinku_Skill1_2_Damage",
            "GE_Player_Shinku_Skill1_3_Damage",
        ] {
            ctx.schedule_native_child_packet(packet, ctx.target_index, ctx.hit_time_us)?;
        }
        for target_index in other_box_targets(ctx) {
            for packet in [
                "GE_Player_Shinku_Skill1_1_Damage",
                "GE_Player_Shinku_Skill1_2_Damage",
                "GE_Player_Shinku_Skill1_3_Damage",
            ] {
                ctx.schedule_native_child_packet(packet, target_index, ctx.hit_time_us)?;
            }
        }
    } else {
        return Err(
            "Shinku ordinary Skill train requires the modeled first packet as its admitted primary"
                .into(),
        );
    }
    if ctx.request.uses_source_timing() {
        ctx.actor.character.shinku_mut()?.action = Some(Action {
            start: ctx.time_us,
            montage: Montage::Skill { rage },
        });
    }
    Ok(())
}

fn cast_burst(ctx: &mut CastContext<'_>) -> Result<(), String> {
    let ability_id = ctx.ability_id;
    let packet_id = ctx
        .packet_metadata
        .map(|packet| packet.damage_effect_id.as_str());
    if packet_id == Some("GE_Player_Shinku_UltraSkillPre_Rage_Damage") {
        let is_judgment_dash = ctx
            .actor
            .character
            .shinku()
            .map(|s| {
                s.surging_crimson_until_us > ctx.time_us
                    && s.surging_crimson_until_us.saturating_sub(ctx.time_us) <= 4_000_000
                    && s.crimson_judgment_stacks > 0
            })
            .unwrap_or(false);
        if is_judgment_dash {
            for _ in 0..3 {
                ctx.schedule_native_child_packet(
                    "GE_Player_Shinku_UltraSkillPre_Rage_Damage",
                    ctx.target_index,
                    ctx.hit_time_us,
                )?;
            }
            for target_index in other_box_targets(ctx) {
                for _ in 0..4 {
                    ctx.schedule_native_child_packet(
                        "GE_Player_Shinku_UltraSkillPre_Rage_Damage",
                        target_index,
                        ctx.hit_time_us,
                    )?;
                }
            }
            let shinku = ctx.actor.character.shinku_mut()?;
            shinku.crimson_judgment_stacks = shinku.crimson_judgment_stacks.saturating_sub(1);
            if ctx.request.uses_source_timing() {
                shinku.action = Some(Action {
                    start: ctx.time_us,
                    montage: Montage::Judgment {
                        combo: shinku.crimson_judgment_combo,
                    },
                });
            }
            shinku.crimson_judgment_combo = true;
        }
    } else if packet_id == Some("GE_Player_Shinku_UltraSkill_Rage_Damage") {
        let is_verdict = ctx
            .actor
            .character
            .shinku()
            .map(|s| {
                s.surging_crimson_until_us > ctx.time_us
                    && s.surging_crimson_until_us.saturating_sub(ctx.time_us) <= 4_000_000
                    && s.crimson_judgment_stacks == 0
            })
            .unwrap_or(false);
        if is_verdict {
            for _ in 0..9 {
                ctx.schedule_native_child_packet(
                    "GE_Player_Shinku_UltraSkill_Rage_Damage",
                    ctx.target_index,
                    ctx.hit_time_us,
                )?;
            }
            ctx.schedule_native_child_packet(
                "GE_Player_Shinku_UltraSkill2_Rage_Damage",
                ctx.target_index,
                ctx.hit_time_us,
            )?;
            for target_index in other_box_targets(ctx) {
                for _ in 0..10 {
                    ctx.schedule_native_child_packet(
                        "GE_Player_Shinku_UltraSkill_Rage_Damage",
                        target_index,
                        ctx.hit_time_us,
                    )?;
                }
                ctx.schedule_native_child_packet(
                    "GE_Player_Shinku_UltraSkill2_Rage_Damage",
                    target_index,
                    ctx.hit_time_us,
                )?;
            }
            // Client GA_Shinku_UltraSkill_Rage.EndAbilityRemoveGEs clears Surging Crimson
            // after Verdict's hits settle, rather than before damage evaluation.
            crate::runtime_api::increment_sequence(ctx.sequence)?;
            ctx.queue.push(ScheduledGameEvent {
                time_us: ctx.hit_time_us,
                priority: CausalPriority::ProcCallback,
                seq: *ctx.sequence,
                data: GameEventData::Content(ContentEvent::Shinku(Event::EndVerdictRage {
                    owner: ctx.actor_index,
                    command: ctx.command_index,
                })),
            });
        }
    } else {
        if packet_id != super::primary_packet(ability_id) {
            return Err(
                "Shinku Burst train requires the modeled first packet as its admitted primary"
                    .into(),
            );
        }
        // The source descriptor precedes aim resolution. Bind recovery to the same
        // target that selects the cinematic when the command commits.
        let boss_entry = ctx.request.targets[ctx.target_index].is_boss;
        let recovery_us = if boss_entry {
            PARAMETERS.burst_boss_recovery_us
        } else {
            PARAMETERS.burst_default_recovery_us
        };
        if ctx.request.uses_source_timing() {
            ctx.actor.locked_until_us = ctx
                .time_us
                .checked_add(recovery_us)
                .ok_or("Shinku Burst recovery overflow")?;
        }
        // The aimed target selects one montage for the entire cast. The primary
        // packet on that target is already scheduled by action admission.
        let aim = ctx.target_index;
        for target in std::iter::once(aim).chain(other_box_targets(ctx)) {
            let mut hit =
                |effect| ctx.schedule_native_child_packet(effect, target, ctx.hit_time_us);
            if target != aim {
                hit("GE_Player_Shinku_UltraSkill1_Damage")?;
            }
            if !boss_entry {
                hit("GE_Player_Shinku_UltraSkill2_Damage")?;
            }
            // Both the ordinary .3 and Boss .8 events use UltraSkill3 damage.
            for _ in 0..5 {
                hit("GE_Player_Shinku_UltraSkill3_Damage")?;
            }
            if boss_entry {
                hit("GE_Player_Shinku_UltraSkill7_Damage")?;
            } else {
                hit("GE_Player_Shinku_UltraSkill4_Damage")?;
                hit("GE_Player_Shinku_UltraSkill5_Damage")?;
            }
        }
        let fading_max = ExactFraction::new(PARAMETERS.fading_reason_max.into(), 1)?;
        let paid_burst_until_us = ctx
            .actor
            .ability_cooldowns
            .get(ability_id)
            .copied()
            .ok_or("Shinku Burst admission did not commit a cooldown")?;
        let shinku = ctx.actor.character.shinku_mut()?;
        if let Some(pool) = &mut shinku.fading_reason {
            pool.spend_up_to(fading_max)?;
        }
        shinku.paid_burst_until_us = paid_burst_until_us;
        shinku.surging_crimson_until_us = ctx
            .time_us
            .checked_add(PARAMETERS.rage_duration_us)
            .ok_or("Shinku surging_crimson deadline overflow")?;
        shinku.skill_rage_ready_us = 0;
        shinku.scarlet_descent_casts = 0;
        shinku.crimson_judgment_stacks = 0;
        shinku.crimson_judgment_combo = false;
        ctx.actor.ability_cooldowns.remove("GA_Shinku_Skill");
        if ctx.config.awakening.has_effect(5) {
            passive::apply_a5_def_buff(
                ctx.buffs,
                ctx.actor_index,
                ctx.world_time_us,
                PARAMETERS.rage_duration_us,
            )?;
        }
    }

    Ok(())
}

pub(crate) fn end_verdict_rage(ctx: &mut CallbackContext<'_>, owner: usize) -> Result<(), String> {
    if ctx.state.actors[owner].hp == 0 {
        return Ok(());
    }
    passive::remove_a5_def_buff(&mut ctx.state.buffs, owner);
    let shinku = ctx.state.actors[owner].character.shinku_mut()?;
    shinku.surging_crimson_until_us = 0;
    shinku.skill_rage_ready_us = 0;
    shinku.crimson_judgment_stacks = 0;
    shinku.scarlet_descent_casts = 0;
    if let Some(pool) = &mut shinku.fading_reason {
        let max = ExactFraction::new(PARAMETERS.fading_reason_max.into(), 1)?;
        pool.spend_up_to(max)?;
    }
    Ok(())
}

pub(crate) fn apply_a5_heal(ctx: &mut CallbackContext<'_>, owner: usize) -> Result<(), String> {
    if ctx.state.actors[owner].hp == 0 {
        return Ok(());
    }
    let base_atk = ctx.request.actors[owner].static_stats.base_atk;
    let base_heal = ExactFraction::new(
        u128::from(base_atk) * u128::from(PARAMETERS.a5_heal_atk_multiplier),
        1,
    )?;
    let settlement = ctx.settle_healing(owner, owner, base_heal)?;
    ctx.trace.detail(|| GameEventReceipt {
        time_us: ctx.state.current_time_us,
        phase: "ProcCallback".into(),
        event_kind: "shinku_a5_scarlet_descent_heal".into(),
        active_actor: ctx.state.active_actor_index,
        hit_index: None,
        from_actor: Some(owner),
        to_actor: Some(owner),
        energy_change: None,
        energy_fanout: None,
        data: Some(GameEventPayload {
            gross: Some(settlement.gross),
            ..Default::default()
        }),
    });
    Ok(())
}

pub(super) fn is_rage_melee(effect_id: &str) -> bool {
    matches!(
        effect_id,
        "GE_Player_Shinku_Melee1_Rage_Damage"
            | "GE_Player_Shinku_Melee1_1_Rage_Damage"
            | "GE_Player_Shinku_Melee2_Rage_Damage"
            | "GE_Player_Shinku_Melee3_Rage_Damage"
            | "GE_Player_Shinku_Melee3_1_Rage_Damage"
            | "GE_Player_Shinku_Melee4_Rage_Damage"
            | "GE_Player_Shinku_Melee4_1_Rage_Damage"
            | "GE_Player_Shinku_Melee5_Rage_Damage"
    )
}

fn hit_resource_gain(
    effect_id: &str,
    in_rage: bool,
    resource_multiplier: u32,
    content_id: &str,
) -> Result<Option<ExactFraction>, String> {
    let scale = match effect_id {
        // Watch captures the consumed stacks. Lone Stride uses the unscaled
        // ChargeAdd of its own AoE, separately from the team reaction grant.
        "GE_Player_Shinku_Watch_Damage" | "GE_Player_Shinku_ReactionAOE_Damage" => {
            ExactFraction::new(resource_multiplier.into(), 1)?
        }
        "GE_Player_Shinku_QTE_Damage" if !in_rage => ExactFraction::new(1, 1)?,
        _ if in_rage && is_rage_melee(effect_id) => {
            // 13 Fading Reason per full Tidal Assault from 12.998 total ChargeAdd.
            ExactFraction::new(6500, 6499)?
        }
        "GE_Player_Shinku_Melee1_1_Damage"
        | "GE_Player_Shinku_Melee1_2_Damage"
        | "GE_Player_Shinku_Melee1_2_1_Damage"
        | "GE_Player_Shinku_Melee1_3_Damage"
        | "GE_Player_Shinku_Melee1_3_1_Damage"
        | "GE_Player_Shinku_Melee1_3_2_Damage"
        | "GE_Player_Shinku_Melee1_3_3_Damage"
        | "GE_Player_Shinku_Melee1_4_Damage"
        | "GE_Player_Shinku_Melee1_4_1_Damage"
        | "GE_Player_Shinku_Melee1_5_Damage"
            if !in_rage =>
        {
            // 18 Defiant Spirit per full ordinary chain from 17.6 total ChargeAdd.
            ExactFraction::new(45, 44)?
        }
        "GE_Player_Shinku_Skill1_1_Damage"
        | "GE_Player_Shinku_Skill1_2_Damage"
        | "GE_Player_Shinku_Skill1_3_Damage"
            if !in_rage =>
        {
            // 5 Defiant Spirit per Skill from 5.2 total ChargeAdd.
            ExactFraction::new(25, 26)?
        }
        _ => return Ok(None),
    };
    let scalar = ntesim_data::native_damage::charge_add(
        content_id,
        ntesim_data::skill_levels::frozen::tables(),
        effect_id,
    )?
    .ok_or_else(|| format!("Shinku hit {effect_id} missing ChargeAdd"))?;
    let native_charge = crate::simulation::native_fraction(scalar)?;
    Ok(Some(native_charge.mul(scale)?))
}

fn grant_gauges_on_hit(ctx: &mut ActorHitContext<'_>) -> Result<(), String> {
    // Ungrouped Skill copies follow the aimed-packet rule used by Cycle and teammate energy.
    if ctx.applied_hp_loss == 0
        || (ctx.packet_group_id.is_none()
            && ctx.target_index != ctx.request.aim_target(ctx.command_index))
    {
        return Ok(());
    }
    let in_rage = ctx.actor.character.shinku()?.surging_crimson_until_us > ctx.time_us;
    let Some(amount) = hit_resource_gain(
        ctx.damage_effect_id,
        in_rage,
        ctx.resource_multiplier,
        &ctx.request.content_id,
    )?
    else {
        return Ok(());
    };
    if amount.is_zero() {
        return Ok(());
    }
    if let Some(group) = ctx.packet_group_id
        && !ctx
            .actor
            .character
            .shinku_mut()?
            .granted_resource_groups
            .insert(group.to_owned())
    {
        return Ok(());
    }
    if in_rage {
        let state = ctx.actor.character.shinku_mut()?;
        let pool = state
            .fading_reason
            .as_mut()
            .ok_or("Shinku Fading Reason pool missing")?;
        let (applied, _) = pool.grant(amount)?;
        if !applied.is_zero() {
            ctx.trace.detail(|| GameEventReceipt {
                time_us: ctx.time_us,
                phase: "HitDelivery".into(),
                event_kind: "shinku_fading_reason_grant".into(),
                active_actor: ctx.active_actor_index,
                hit_index: Some(ctx.hit_index),
                from_actor: Some(ctx.actor_index),
                to_actor: Some(ctx.actor_index),
                energy_change: None,
                energy_fanout: None,
                data: Some(GameEventPayload {
                    reason: Some(format!("{}/{}", applied.numerator, applied.denominator)),
                    ..Default::default()
                }),
            });
        }
    } else {
        let snapshot = crate::simulation::energy::EnergySnapshot::capture(ctx.actor);
        ctx.actor.grant_unscaled_fractional_energy(amount)?;
        let receipt = snapshot.receipt(
            ctx.actor,
            crate::simulation::GameEnergySource::ShinkuHit,
            ctx.actor_index,
            ctx.actor_index,
            Some(amount),
        )?;
        ctx.trace.push(GameEventReceipt {
            time_us: ctx.time_us,
            phase: "HitDelivery".into(),
            event_kind: "shinku_ordinary_hit_energy_grant".into(),
            active_actor: ctx.active_actor_index,
            hit_index: Some(ctx.hit_index),
            from_actor: Some(ctx.actor_index),
            to_actor: Some(ctx.actor_index),
            energy_change: Some(receipt),
            energy_fanout: None,
            data: None,
        });
    }
    Ok(())
}

pub(crate) fn on_hit(ctx: &mut ActorHitContext<'_>) -> Result<(), String> {
    if ctx.config.character_id != "character:1076" {
        return Ok(());
    }
    if ctx.config.awakening.has_effect(2)
        && super::awakenings::is_ultra_packet(ctx.damage_effect_id)
    {
        let reductions = std::collections::BTreeMap::from([(
            "ECharacterElementType::CHARACTER_ELEMENT_TYPE_COSMOS".into(),
            PARAMETERS.a2_cosmos_resistance_reduction,
        )]);
        ctx.refresh_status(
            "shinku.pre_dawn",
            PARAMETERS.a2_resistance_duration_us,
            reductions,
        )?;
    }
    grant_gauges_on_hit(ctx)?;
    passive::try_trigger_watch_hits(ctx)?;
    Ok(())
}
