//! Armed action packets and awakening triggers.
use crate::callbacks::ContentEvent;
use crate::runtime_api::CastContext;
use crate::simulation::events::{GameEventData, ScheduledGameEvent};
use ntesim_core::execution::CausalPriority;
use ntesim_core::formula::Ratio;

pub(crate) fn cancel_after_defeat(effect_id: &str) -> bool {
    effect_id.starts_with("GE_Player_Female046_") || effect_id.starts_with("GE_Player_Female051_")
}

fn extra_effect(config: &crate::simulation::GameActorConfig) -> &'static str {
    super::profile::build(config).extra[usize::from(config.awakening.has_effect(6))]
}

fn extra_hit_eligible(config: &crate::simulation::GameActorConfig, target_level: u32) -> bool {
    target_level < config.character_level
        || (target_level == config.character_level && config.awakening.has_effect(1))
}

fn handle_melee(ctx: &mut CastContext<'_>) -> Result<(), String> {
    let profile = super::profile::build(ctx.config);
    if ctx
        .packet_metadata
        .map(|packet| packet.damage_effect_id.as_str())
        != Some(profile.normals[0].hits[0].0)
    {
        return Err("Zero Normal chain requires Melee1 as its admitted primary packet".into());
    }
    let state = ctx.actor.character.zero_mut()?;
    let stage = super::timing::normal_stage(state, ctx.time_us);
    state.normal_stage = (stage + 1) % 5;
    state.normal_started_us = Some(ctx.time_us);
    let normal = &profile.normals[stage];
    let (primary, impact) = normal.hits[0];
    if ctx.request.uses_source_timing() {
        let recovery = if stage == 4 {
            normal.any_skill
        } else {
            super::timing::NORMAL_RECOVERY
        };
        ctx.set_primary_timing(impact, recovery)?;
        super::timing::track_cast(ctx, Some(super::timing::Kind::Normal(stage)))?;
    }
    if stage != 0 {
        ctx.replace_native_primary_packet(primary)?;
    }
    ctx.scope_primary_capped_aoe_group(primary, super::TARGET_CAP)?;
    for &(packet, offset) in &normal.hits[1..] {
        ctx.schedule_native_capped_aoe_packet(
            packet,
            contact_time(ctx, offset)?,
            super::TARGET_CAP,
        )?;
    }
    Ok(())
}

fn contact_time(ctx: &CastContext<'_>, offset: u64) -> Result<u64, String> {
    if ctx.request.uses_source_timing() {
        ctx.time_us
            .checked_add(offset)
            .ok_or("Zero montage contact overflow".into())
    } else {
        Ok(ctx.hit_time_us)
    }
}

pub(crate) fn on_cast(ctx: &mut CastContext<'_>) -> Result<(), String> {
    let actor_config = ctx.config;
    let profile = super::profile::build(actor_config);
    let actor_idx = ctx.actor_index;
    let ability_id = ctx.ability_id;

    if actor_config.character_id != "character:1046" {
        return Ok(());
    }
    super::timing::replace_cast(ctx)?;
    if super::secondary::on_cast(ctx)? {
        return Ok(());
    }
    if ability_id == "GA_Female046_QTE" {
        super::support::on_cast(ctx)?;
        if actor_config.awakening.has_resonance_6()
            && matches!(
                ctx.request.actions.get(ctx.command_index),
                Some(crate::simulation::GameActionCommand::SwitchActor { target_actor_index, .. })
                    if *target_actor_index == actor_idx
            )
        {
            crate::runtime_api::increment_sequence(ctx.sequence)?;
            ctx.queue.push(ScheduledGameEvent {
                time_us: ctx.time_us,
                priority: CausalPriority::ProcCallback,
                seq: *ctx.sequence,
                data: GameEventData::Content(ContentEvent::ZeroCosmosCycleAtkGrant {
                    actor_index: actor_idx,
                }),
            });
        }
    }
    if ability_id == "GA_Female046_Melee" {
        handle_melee(ctx)?;
    } else {
        let state = ctx.actor.character.zero_mut()?;
        state.normal_stage = 0;
        state.normal_started_us = None;
        let action = match ability_id {
            "GA_Female046_Skill" => Some(super::timing::Kind::Skill),
            "GA_Female046_UltraSkill" => Some(super::timing::Kind::Burst),
            "GA_Female046_QTE" => Some(super::timing::Kind::Support),
            _ => None,
        };
        super::timing::track_cast(ctx, action)?;
    }

    if ability_id == "GA_Female046_Skill" {
        if ctx
            .packet_metadata
            .map(|packet| packet.damage_effect_id.as_str())
            != Some(profile.skill[0].0)
        {
            return Err(
                "Zero ordinary Skill train requires Skill1 as its admitted primary packet".into(),
            );
        }
        if actor_config.awakening.has_effect(1)
            || ctx
                .request
                .targets
                .iter()
                .zip(ctx.targets)
                .any(|(config, runtime)| {
                    runtime.hp_current > 0 && extra_hit_eligible(actor_config, config.level)
                })
        {
            ctx.child_packet_metadata(extra_effect(actor_config))?;
        }
        // The selected Skill model fills this owner's Cycle once per admitted
        // cast, independently of recipient count and conventional energy.
        // Replay invokes the same semantic cast and retains the same ledger.
        ctx.actor.cycle_ledger.fill(&mut ctx.actor.cycle)?;
        if ctx.request.uses_source_timing() {
            ctx.set_primary_timing(profile.skill[0].1, profile.skill_recovery)?;
        }
        ctx.scope_primary_capped_aoe_group(profile.skill[0].0, super::TARGET_CAP)?;
        for &(packet, offset) in &profile.skill[1..] {
            ctx.schedule_native_capped_aoe_packet(
                packet,
                contact_time(ctx, offset)?,
                super::TARGET_CAP,
            )?;
        }
    }
    if ability_id == "GA_Female046_UltraSkill" {
        if ctx
            .packet_metadata
            .map(|packet| packet.damage_effect_id.as_str())
            != Some(profile.burst[0])
        {
            return Err(
                "Zero Burst train requires UltraSkill1 as its admitted primary packet".into(),
            );
        }
        let [first, repeated, third, last] = profile.burst;
        let packets = [first, repeated, repeated, repeated, repeated, third, last];
        let offsets = super::timing::BURST_HITS;
        if ctx.request.uses_source_timing() {
            ctx.set_primary_timing(offsets[0], super::timing::BURST_RECOVERY)?;
        }
        for (&packet, offset) in packets.iter().zip(offsets).skip(1) {
            ctx.schedule_native_child_packet(packet, ctx.target_index, contact_time(ctx, offset)?)?;
        }
        // Keep the explicit train in target order, reserving a slot for a living aim.
        let mut remaining =
            super::TARGET_CAP - usize::from(ctx.targets[ctx.target_index].hp_current > 0);
        for target_index in 0..ctx.targets.len() {
            if remaining == 0 {
                break;
            }
            if target_index == ctx.target_index || ctx.targets[target_index].hp_current == 0 {
                continue;
            }
            remaining -= 1;
            for (packet, offset) in packets.into_iter().zip(offsets) {
                ctx.schedule_native_child_packet(packet, target_index, contact_time(ctx, offset)?)?;
            }
        }
    }
    let queue = &mut *ctx.queue;
    let seq = &mut *ctx.sequence;

    if ability_id == "GA_Female046_Skill" && actor_config.awakening.has_effect(2) {
        crate::runtime_api::increment_sequence(seq)?;
        queue.push(ScheduledGameEvent {
            time_us: ctx.time_us,
            priority: CausalPriority::ProcCallback,
            seq: *seq,
            data: GameEventData::Content(ContentEvent::ZeroA2EnergyGrant {
                actor_index: actor_idx,
                amount: super::parameters::PARAMETERS.skill_energy,
            }),
        });
    }

    if ability_id == "GA_Female046_QTE" && actor_config.awakening.has_effect(5) {
        crate::runtime_api::increment_sequence(seq)?;
        queue.push(ScheduledGameEvent {
            time_us: ctx.time_us,
            priority: CausalPriority::ProcCallback,
            seq: *seq,
            data: GameEventData::Content(ContentEvent::ZeroA5AtkBuffGrant {
                actor_index: actor_idx,
                duration_us: super::parameters::PARAMETERS.support_atk_duration_us,
            }),
        });
    }

    Ok(())
}

/// The first eligible connected hit consumes this cast's extra hit.
pub(crate) fn on_hit(ctx: &mut crate::runtime_api::ActorHitContext<'_>) -> Result<(), String> {
    super::secondary::on_hit(ctx)?;
    if ctx.ability_id != "GA_Female046_Skill"
        || super::profile::build(ctx.config)
            .extra
            .contains(&ctx.damage_effect_id)
        || !extra_hit_eligible(ctx.config, ctx.target_level)
    {
        return Ok(());
    }
    let key = ctx.queue.cast_id(ctx.actor_index, ctx.command_index);
    if ctx
        .actor
        .character
        .zero_mut()?
        .skill_extra_hits
        .contains(&key)
    {
        return Ok(());
    }
    let damage_effect_id = extra_effect(ctx.config);
    let metadata = crate::simulation::metadata::resolve_packet_for_action(
        &ctx.request.content_id,
        ntesim_data::skill_levels::frozen::tables(),
        &ctx.config.character_id,
        ctx.action_metadata,
        damage_effect_id,
    )?;
    crate::runtime_api::increment_sequence(ctx.sequence)?;
    ctx.actor.character.zero_mut()?.skill_extra_hits.insert(key);
    ctx.queue.push(ScheduledGameEvent {
        time_us: ctx.time_us,
        priority: CausalPriority::HitDelivery,
        seq: *ctx.sequence,
        data: GameEventData::HitDelivery {
            command_index: ctx.command_index,
            actor_index: ctx.actor_index,
            target_index: ctx.target_index,
            ability_id: ctx.ability_id.into(),
            damage_effect_id: damage_effect_id.into(),
            atk_rate: Ratio {
                numerator: if ctx.config.awakening.has_effect(6) {
                    3
                } else {
                    2
                },
                denominator: 1,
            },
            scaling_stat: crate::simulation::NativeScalingStat::Atk,
            metadata: std::sync::Arc::new(metadata),
        },
    });
    Ok(())
}
