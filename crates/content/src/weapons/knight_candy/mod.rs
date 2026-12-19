pub(crate) fn validate_deadline(
    ctx: &crate::gear::validation::DeadlineContext<'_>,
    duration_us: &u64,
) -> Result<(), String> {
    let t = ctx.time_us;
    let hit_delay_us = ctx.hit_delay_us;
    let i = ctx.action_index;
    t.checked_add(hit_delay_us)
        .and_then(|hit_t| hit_t.checked_add((*duration_us).max(COOLDOWN_US)))
        .ok_or_else(|| format!("action {i} gear proc deadline overflow"))?;
    Ok(())
}
use crate::callbacks::ContentEvent;
use crate::runtime_api::{CallbackContext, CastContext};
use crate::simulation::GearProcConfig;
use crate::simulation::events::{GameEventData, ScheduledGameEvent};
use ntesim_core::execution::CausalPriority;
use ntesim_core::formula::Ratio;

const BUFF_ID: &str = "knight_candy.crit_damage";
const SOURCE: &str = "weapon:fork_KnightCandy";
// Buff_Fork_KnightCandy_CD blocks the wearer's next crit proc for 0.3s.
const COOLDOWN_US: u64 = 300_000;

#[derive(Clone, Debug, Default)]
pub(crate) struct State {
    pub(crate) ready_at_us: u64,
}

pub(crate) fn on_cast(_ctx: &mut CastContext<'_>) -> Result<(), String> {
    Ok(())
}

pub(crate) fn on_hit(ctx: &mut CastContext<'_>, critical: bool) -> Result<(), String> {
    if !critical || ctx.time_us < ctx.actor.equipment.knight_candy.ready_at_us {
        return Ok(());
    }
    for proc in &ctx.config.gear_procs {
        if let GearProcConfig::KnightCandyCritDamage {
            crit_damage_per_stack,
            duration_us,
        } = proc
        {
            ctx.actor.equipment.knight_candy.ready_at_us = ctx
                .time_us
                .checked_add(COOLDOWN_US)
                .ok_or("Knight Candy cooldown deadline overflow")?;
            crate::runtime_api::increment_sequence(ctx.sequence)?;
            ctx.queue.push(ScheduledGameEvent {
                time_us: ctx.time_us,
                priority: CausalPriority::ProcCallback,
                seq: *ctx.sequence,
                data: GameEventData::Content(ContentEvent::KnightCandyCritStack {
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
        overflow: "Knight Candy expiry overflow",
    };
    buff.apply_crit_stack(
        ctx,
        actor_index,
        stack_amount,
        duration_us,
        "knight_candy_crit_stack",
    )
}
