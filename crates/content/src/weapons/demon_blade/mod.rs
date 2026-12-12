mod config;
pub(crate) use config::validate_config;
pub(crate) mod projection;
use crate::callbacks::ContentEvent;
use crate::runtime_api::{CallbackContext, CastContext};
use crate::simulation::events::{GameEventData, ScheduledGameEvent};
use crate::simulation::metadata::DamageElement;
use crate::simulation::{ExactFraction, GameActorConfig, GearProcConfig};
use ntesim_core::execution::CausalPriority;
use ntesim_core::formula::Ratio;

pub(crate) const BUFF_ID: &str = "demon_blade.crit_damage";
pub(crate) const SOURCE: &str = "weapon:fork_DemonBlade";

#[derive(Clone, Debug, Default)]
pub(crate) struct State {
    pub(crate) ready_at_us: u64,
}

pub(crate) fn crit_rate_bonus(config: &GameActorConfig) -> Result<ExactFraction, String> {
    let mut total = ExactFraction::new(0, 1)?;
    for proc in &config.gear_procs {
        if let GearProcConfig::DemonBlade {
            crit_rate_bonus, ..
        } = proc
        {
            total = total.add(ExactFraction::from_ratio(*crit_rate_bonus)?)?;
        }
    }
    Ok(total)
}

pub(crate) fn on_hit(ctx: &mut CastContext<'_>) -> Result<(), String> {
    let is_incantation = ctx.packet_metadata.as_ref().is_some_and(|p| {
        p.element == Some(DamageElement::Incantation)
            || p.native_damage_type_ex == "EExecutionDamageTypeEX::DAMAGE_TYPE_INCANTATION"
    });
    if !is_incantation {
        return Ok(());
    }

    for proc in &ctx.config.gear_procs {
        if let GearProcConfig::DemonBlade {
            crit_damage_per_stack,
            duration_us,
            icd_us,
            ..
        } = proc
        {
            if ctx.time_us < ctx.actor.equipment.demon_blade.ready_at_us {
                continue;
            }
            ctx.actor.equipment.demon_blade.ready_at_us = ctx
                .time_us
                .checked_add(*icd_us)
                .ok_or("Demon Blade cooldown deadline overflow")?;

            crate::runtime_api::increment_sequence(ctx.sequence)?;
            ctx.queue.push(ScheduledGameEvent {
                time_us: ctx.time_us,
                priority: CausalPriority::ProcCallback,
                seq: *ctx.sequence,
                data: GameEventData::Content(ContentEvent::DemonBladeCritStack {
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
        cap: 7,
        stat: "crit_damage_bonus",
        overflow: "Demon Blade expiry overflow",
    };
    buff.apply_crit_stack(
        ctx,
        actor_index,
        stack_amount,
        duration_us,
        "demon_blade_crit_stack",
    )
}
