//! Sakiri direct damage requests, Burst grants and the selected A5 reset.
use crate::callbacks::ContentEvent;
use crate::runtime_api::CastContext;
use crate::simulation::{
    ExactFraction, GameEventReceipt,
    events::{GameEventData, ScheduledGameEvent},
};
use ntesim_core::execution::CausalPriority;

type Contact = (&'static str, u64);

// Each montage request owns its recipient cap and Energy/Cycle opportunity.
// Caller-timed commands retain the authored coincident impact.
fn train(ctx: &mut CastContext<'_>, primary: Contact, children: &[Contact]) -> Result<(), String> {
    let source = ctx.request.uses_source_timing();
    if source {
        let recovery = ctx.actor.locked_until_us.saturating_sub(ctx.time_us);
        ctx.set_primary_timing(primary.1, recovery)?;
    }
    if matches!(ctx.ability_id, "GA_Sagiri_Skill" | "GA_Sagiri_UltraSkill") {
        super::control::preflight(ctx.hit_time_us)?;
    }
    ctx.scope_primary_capped_aoe_group(primary.0, super::MAX_TARGETS)?;
    for &(effect, delay) in children {
        let impact = if source {
            ctx.time_us
                .checked_add(delay)
                .ok_or("Sakiri packet time overflow")?
        } else {
            ctx.hit_time_us
        };
        if effect == super::control::FLOAT_PACKET {
            super::control::preflight(impact)?;
        }
        ctx.schedule_native_capped_aoe_packet(effect, impact, super::MAX_TARGETS)?;
    }
    Ok(())
}

pub(crate) fn on_cast(ctx: &mut CastContext<'_>) -> Result<(), String> {
    let actor_config = ctx.config;
    let actor_idx = ctx.actor_index;
    let ability_id = ctx.ability_id;
    if actor_config.character_id != "character:1003" {
        return Ok(());
    }
    if ability_id == "GA_Sagiri_Melee" {
        if super::riposte::on_cast(ctx)? {
            return Ok(());
        }
        let packet_id = ctx
            .packet_metadata
            .map(|packet| packet.damage_effect_id.as_str());
        if packet_id == Some("GE_Player_Sagiri_AirAttack1_Damage") {
            ctx.actor.character.sakiri_mut()?.follow_up = None;
            ctx.scope_primary_capped_aoe_group(
                "GE_Player_Sagiri_AirAttack1_Damage",
                super::MAX_TARGETS,
            )?;
            return Ok(());
        } else {
            if packet_id != super::primary_packet(ability_id) {
                return Err(
                    "Sakiri normal chain requires the modeled first packet as its admitted input"
                        .into(),
                );
            }
            let state = ctx.actor.character.sakiri_mut()?;
            let wraps_finisher = super::timing::wraps_finisher(state, ctx.time_us);
            let stage = super::timing::normal_stage(state, ctx.time_us);
            state.normal_stage = (stage + 1) % 5;
            state.normal_started_us = Some(ctx.time_us);
            super::timing::normal(ctx, stage, wraps_finisher)?;
            let (primary, children): (Contact, &[Contact]) = match stage {
                0 => (
                    (
                        "GE_Player_Sagiri_Melee1_Damage",
                        if wraps_finisher { 316_134 } else { 316_913 },
                    ),
                    &[],
                ),
                1 => (
                    ("GE_Player_Sagiri_Melee2_Damage", 233_636),
                    &[("GE_Player_Sagiri_Melee3_Damage", 399_254)],
                ),
                2 => (
                    ("GE_Player_Sagiri_Melee8_Damage", 450_400),
                    &[("GE_Player_Sagiri_Melee4_Damage", 483_333)],
                ),
                3 => (
                    ("GE_Player_Sagiri_Melee5_Damage", 150_000),
                    &[
                        ("GE_Player_Sagiri_Melee5_Damage", 333_333),
                        ("GE_Player_Sagiri_Melee5_Damage", 500_000),
                    ],
                ),
                _ => (
                    ("GE_Player_Sagiri_Melee6_Damage", 755_060),
                    &[("GE_Player_Sagiri_Melee7_Damage", 799_300)],
                ),
            };
            if stage != 0 {
                ctx.replace_native_primary_packet(primary.0)?;
            }
            return train(ctx, primary, children);
        }
    } else {
        let state = ctx.actor.character.sakiri_mut()?;
        state.normal_stage = 0;
        state.normal_started_us = None;
        if ability_id != "GA_Sagiri_Skill" {
            state.follow_up = None;
        }
        if ability_id == "GA_Sagiri_QTE" {
            super::support::on_cast(ctx)?;
        }
    }
    if matches!(ability_id, "GA_Sagiri_Skill" | "GA_Sagiri_UltraSkill") {
        let packet_id = ctx
            .packet_metadata
            .map(|packet| packet.damage_effect_id.as_str());
        let airborne =
            ability_id == "GA_Sagiri_Skill" && packet_id == Some("GE_Player_Sagiri_Skill3_Damage");
        if !airborne && packet_id != super::primary_packet(ability_id) {
            return Err(
                "Sakiri packet train requires the modeled first packet as its admitted primary"
                    .into(),
            );
        }
        if ability_id == "GA_Sagiri_Skill" {
            super::timing::skill(ctx, airborne)?;
            if airborne {
                // Skill3 identifies the variant. The Skill5 request precedes it in Skill2.
                return train(
                    ctx,
                    ("GE_Player_Sagiri_Skill3_Damage", 687_779),
                    &[
                        (super::control::FLOAT_PACKET, 1_433_755),
                        ("GE_Player_Sagiri_Skill5_Damage", 122_752),
                    ],
                );
            }
            return train(
                ctx,
                ("GE_Player_Sagiri_Skill1_Damage", 464_215),
                &[("GE_Player_Sagiri_Skill2_Damage", 1_249_656)],
            );
        }
        super::timing::burst(ctx)?;
        train(
            ctx,
            ("GE_Player_Sagiri_UltraSkill1_Damage", 2_583_450),
            &[
                ("GE_Player_Sagiri_UltraSkill1_Damage", 2_716_527),
                ("GE_Player_Sagiri_UltraSkill1_Damage", 2_850_084),
                ("GE_Player_Sagiri_UltraSkill1_Damage", 2_983_022),
                ("GE_Player_Sagiri_UltraSkill1_Damage", 3_116_353),
                ("GE_Player_Sagiri_UltraSkill2_Damage", 3_283_418),
            ],
        )?;
        // Separate native ordinary and A4 carriers both use GetAtkBase.
        for a4 in [false, true] {
            if a4 && !actor_config.awakening.has_effect(4) {
                continue;
            }
            let grant =
                ExactFraction::new(actor_config.static_stats.base_atk.into(), 1)?.mul(if a4 {
                    super::parameters::PARAMETERS.a4_base_atk_ratio
                } else {
                    super::parameters::PARAMETERS.team_base_atk_ratio
                })?;
            crate::runtime_api::increment_sequence(ctx.sequence)?;
            ctx.queue.push(ScheduledGameEvent {
                time_us: ctx.time_us,
                priority: CausalPriority::ProcCallback,
                seq: *ctx.sequence,
                data: GameEventData::Content(ContentEvent::SakiriAtkBuffGrant {
                    a4,
                    source_actor_index: actor_idx,
                    atk_add: grant,
                    duration_us: super::parameters::PARAMETERS.team_atk_duration_us,
                }),
            });
        }
    }
    Ok(())
}

pub(crate) fn on_hit(ctx: &mut crate::runtime_api::ActorHitContext<'_>) -> Result<(), String> {
    super::control::on_hit(ctx)?;
    if !ctx.config.awakening.has_effect(5)
        || !super::control::floating_hit(ctx)
        // The airborne interval remains the explicit success input for the floating task.
        || !ctx.target_airborne
        || !ctx
            .actor
            .character
            .sakiri_mut()?
            .a5_reset_commands
            .insert(ctx.queue.cast_id(ctx.actor_index, ctx.command_index))
    {
        return Ok(());
    }

    let before = crate::simulation::energy::EnergySnapshot::capture(ctx.actor);
    let needed = ctx
        .actor
        .energy
        .capacity()
        .saturating_sub(ctx.actor.energy.current());
    if needed > 0 {
        ctx.actor.restore_energy(needed)?;
    }
    ctx.actor.ability_cooldowns.remove("GA_Sagiri_UltraSkill");
    ctx.trace.push(GameEventReceipt {
        time_us: ctx.time_us,
        phase: "ProcCallback".into(),
        event_kind: "sakiri_a5_reset".into(),
        active_actor: ctx.active_actor_index,
        hit_index: None,
        from_actor: Some(ctx.actor_index),
        to_actor: Some(ctx.actor_index),
        energy_change: Some(before.receipt(
            ctx.actor,
            crate::simulation::GameEnergySource::SakiriA5,
            ctx.actor_index,
            ctx.actor_index,
            None,
        )?),
        energy_fanout: None,
        data: Some(crate::simulation::GameEventPayload {
            ability_id: Some("GA_Sagiri_UltraSkill".into()),
            target_index: Some(ctx.target_index),
            amount: Some(needed),
            ..Default::default()
        }),
    });
    Ok(())
}

pub(crate) fn cancel_after_defeat(effect: &str) -> bool {
    effect.starts_with("GE_Player_Sagiri_")
}
