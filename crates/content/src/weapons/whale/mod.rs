mod config;
pub(crate) use config::validate_config;
pub(crate) mod projection;
use crate::runtime_api::{CallbackContext, DamageContext, HitModifiers};
use crate::simulation::metadata::PacketMetadata;
use crate::simulation::{ExactFraction, GearProcConfig};
use ntesim_core::execution::CausalPriority;

pub(crate) const BROKEN_STATUS_TAG: &str = "ntesim.status.broken";

#[derive(Clone, Debug, Default)]
pub(crate) struct State {
    pub(crate) ready_at_us: u64,
}

pub(crate) fn initialize(_ctx: &mut CallbackContext<'_>) -> Result<(), String> {
    Ok(())
}

pub(crate) fn damage_bonus(
    ctx: &DamageContext<'_>,
    _packet: &PacketMetadata,
    mut modifiers: HitModifiers,
) -> Result<HitModifiers, String> {
    for proc in &ctx.config.gear_procs {
        let GearProcConfig::WhaleAtk {
            broken_damage_bonus,
            ..
        } = proc
        else {
            continue;
        };
        let broken = crate::simulation::state::target_tagged_status_stacks(
            ctx.buffs,
            ctx.target_index,
            BROKEN_STATUS_TAG,
            ctx.world_time_us,
        )?;
        if broken > 0 {
            modifiers = modifiers.add_damage(ExactFraction::from_ratio(*broken_damage_bonus)?)?;
        }
    }
    Ok(modifiers)
}

pub(crate) fn on_target_defeated(
    ctx: &mut CallbackContext<'_>,
    actor_index: usize,
    target_index: usize,
) -> Result<(), String> {
    let config = &ctx.request.actors[actor_index];
    let time_us = ctx.state.current_time_us;
    for proc in &config.gear_procs {
        let GearProcConfig::WhaleAtk {
            kill_heal,
            kill_heal_cooldown_us,
            ..
        } = proc
        else {
            continue;
        };
        let broken = crate::simulation::state::target_tagged_status_stacks(
            &ctx.state.buffs,
            target_index,
            BROKEN_STATUS_TAG,
            ctx.state.mode_clock.relative_us(),
        )?;
        if broken == 0 {
            continue;
        }
        if !super::settlement::reserve_cooldown(
            &mut ctx.state.actors[actor_index].equipment.whale.ready_at_us,
            time_us,
            *kill_heal_cooldown_us,
            "Song of the Whale kill-heal cooldown deadline overflow",
        )? {
            continue;
        }
        let base_heal = super::settlement::defeat_heal(ctx, actor_index, *kill_heal)?;
        ctx.enqueue_content(
            time_us,
            CausalPriority::ProcCallback,
            crate::callbacks::ContentEvent::WhaleHeal {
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
        "whale_heal",
        "Song of the Whale owner actor missing",
    )
}
