use crate::HypothesisId;
mod config;
pub(crate) use config::validate_config;
pub(crate) mod projection;
use crate::runtime_api::{CastContext, DamageContext, HitModifiers};
use crate::simulation::state::{ActorRuntime, effective_hp_max};
use crate::simulation::{ExactFraction, GearProcConfig};
use ntesim_core::buffs::dispatch::BuffManager;
use std::cmp::Ordering;

pub(crate) const HYPOTHESIS_ID: HypothesisId = HypothesisId::WeaponsForgottenHpThresholdV1;

pub(crate) fn on_cast(ctx: &mut CastContext<'_>) -> Result<(), String> {
    if ctx
        .config
        .gear_procs
        .iter()
        .any(|proc| matches!(proc, GearProcConfig::ForgottenHpStats { .. }))
    {
        ctx.record_hypothesis(HYPOTHESIS_ID)?;
    }
    Ok(())
}

pub(crate) fn hit_modifiers(
    ctx: &DamageContext<'_>,
    modifiers: HitModifiers,
) -> Result<HitModifiers, String> {
    modifiers.add_def_percent(def_percent(
        &ctx.config.gear_procs,
        ctx.actor,
        ctx.buffs,
        ctx.actor_index,
    )?)
}

pub(crate) fn compare_hp_to_half(
    actor: &ActorRuntime,
    buffs: &BuffManager,
    actor_index: usize,
) -> Result<Ordering, String> {
    let max_hp = effective_hp_max(
        buffs,
        actor.hp_max_base,
        &actor.hp_max_static_bonus,
        actor_index,
        actor.hp_max,
    )?;
    Ok((u128::from(actor.hp) * 2).cmp(&u128::from(max_hp)))
}

pub(crate) fn def_percent(
    procs: &[GearProcConfig],
    actor: &ActorRuntime,
    buffs: &BuffManager,
    actor_index: usize,
) -> Result<ExactFraction, String> {
    let mut total = ExactFraction::new(0, 1)?;
    for proc in procs {
        let GearProcConfig::ForgottenHpStats { def_bonus, .. } = proc else {
            continue;
        };
        if compare_hp_to_half(actor, buffs, actor_index)?.is_lt() {
            total = total.add(ExactFraction::from_ratio(*def_bonus)?)?;
        }
    }
    Ok(total)
}
