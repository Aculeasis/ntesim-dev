pub(crate) fn validate_deadline(
    ctx: &crate::gear::validation::DeadlineContext<'_>,
    cooldown_us: &u64,
) -> Result<(), String> {
    let t = ctx.time_us;
    let hit_delay_us = ctx.hit_delay_us;
    let i = ctx.action_index;
    t.checked_add(hit_delay_us)
        .and_then(|hit_t| hit_t.checked_add(*cooldown_us))
        .ok_or_else(|| format!("action {i} Be Happy deadline overflow"))?;
    Ok(())
}
pub(crate) mod projection;
use crate::runtime_api::CallbackContext;
use crate::simulation::{ExactFraction, GearProcConfig};
use ntesim_core::execution::CausalPriority;

#[derive(Clone, Debug, Default)]
pub(crate) struct State {
    pub(crate) ready_at_us: u64,
}

pub(crate) fn on_cast(_ctx: &mut crate::runtime_api::CastContext<'_>) -> Result<(), String> {
    Ok(())
}

pub(crate) fn on_target_defeated(
    ctx: &mut CallbackContext<'_>,
    actor_index: usize,
    target_index: usize,
) -> Result<(), String> {
    let config = &ctx.request.actors[actor_index];
    let time_us = ctx.state.current_time_us;
    for proc in &config.gear_procs {
        let GearProcConfig::BeHappy {
            heal_ratio,
            cooldown_us,
        } = proc
        else {
            continue;
        };
        if !super::settlement::reserve_cooldown(
            &mut ctx.state.actors[actor_index].equipment.be_happy.ready_at_us,
            time_us,
            *cooldown_us,
            "Be Happy cooldown deadline overflow",
        )? {
            continue;
        }
        let base_heal = super::settlement::defeat_heal(ctx, actor_index, *heal_ratio)?;
        ctx.enqueue_content(
            time_us,
            CausalPriority::ProcCallback,
            crate::callbacks::ContentEvent::BeHappyHeal {
                actor_index,
                target_index,
                base_heal,
            },
        )?;
    }
    Ok(())
}

pub(crate) fn apply(
    ctx: &mut CallbackContext<'_>,
    actor_index: usize,
    target_index: usize,
    base_heal: ExactFraction,
) -> Result<(), String> {
    super::settlement::settle_heal(
        ctx,
        actor_index,
        target_index,
        base_heal,
        "be_happy_heal",
        "Be Happy owner actor missing",
    )
}
