mod config;
pub(crate) use config::validate_config;
pub(crate) mod projection;
use crate::callbacks::ContentEvent;
use crate::runtime_api::{CallbackContext, CastContext, HitModifiers};
use crate::simulation::events::{GameEventData, ScheduledGameEvent};
use crate::simulation::metadata::{DamageElement, PacketMetadata};
use crate::simulation::{ExactFraction, GameActorConfig, GearProcConfig};
use ntesim_core::execution::CausalPriority;
use ntesim_core::formula::Ratio;

pub(crate) const BUFF_ID: &str = "moon.crit_damage";
pub(crate) const SOURCE: &str = "weapon:fork_moon";

#[derive(Clone, Debug, Default)]
pub(crate) struct State {
    pub(crate) ready_at_us: u64,
}

pub(crate) fn damage_bonus(
    config: &GameActorConfig,
    packet: &PacketMetadata,
    mut modifiers: HitModifiers,
) -> Result<HitModifiers, String> {
    if packet.element == Some(DamageElement::Psyche) {
        for proc in &config.gear_procs {
            if let GearProcConfig::Moon { psyche_bonus, .. } = proc {
                modifiers = modifiers.add_damage(ExactFraction::from_ratio(*psyche_bonus)?)?;
            }
        }
    }
    Ok(modifiers)
}

pub(crate) fn on_hit(ctx: &mut CastContext<'_>) -> Result<(), String> {
    let is_psyche = ctx.packet_metadata.as_ref().is_some_and(|p| {
        p.element == Some(DamageElement::Psyche)
            || p.native_damage_type_ex == "EExecutionDamageTypeEX::DAMAGE_TYPE_PSYCHE"
    });
    if !is_psyche {
        return Ok(());
    }

    for proc in &ctx.config.gear_procs {
        if let GearProcConfig::Moon {
            crit_damage_per_stack,
            duration_us,
            icd_us,
            ..
        } = proc
        {
            if ctx.time_us < ctx.actor.equipment.moon.ready_at_us {
                continue;
            }
            ctx.actor.equipment.moon.ready_at_us = ctx
                .time_us
                .checked_add(*icd_us)
                .ok_or("Stellar Veil cooldown deadline overflow")?;

            crate::runtime_api::increment_sequence(ctx.sequence)?;
            ctx.queue.push(ScheduledGameEvent {
                time_us: ctx.time_us,
                priority: CausalPriority::ProcCallback,
                seq: *ctx.sequence,
                data: GameEventData::Content(ContentEvent::MoonCritStack {
                    actor_index: ctx.actor_index,
                    stack_amount: *crit_damage_per_stack,
                    duration_us: *duration_us,
                }),
            });
        }
    }
    Ok(())
}

pub(crate) fn apply(
    ctx: &mut CallbackContext<'_>,
    actor_index: usize,
    stack_amount: Ratio,
    duration_us: u64,
) -> Result<(), String> {
    let buff = super::settlement::StackBuff {
        id: BUFF_ID,
        source: SOURCE,
        cap: 10,
        stat: "crit_damage_bonus",
        overflow: "Stellar Veil expiry overflow",
    };
    buff.apply_crit_stack(
        ctx,
        actor_index,
        stack_amount,
        duration_us,
        "moon_crit_stack",
    )
}
