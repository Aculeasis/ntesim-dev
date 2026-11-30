//! Source-local integer PowerBullets, independent of Ultimate energy and Cycle.
use crate::simulation::{ExactFraction as F, GameActorConfig, state::ActorRuntime};

pub(crate) const CAPACITY: u8 = 6;

pub(crate) fn add(actor: &mut ActorRuntime, amount: u8) -> Result<(), String> {
    if actor.hp > 0 {
        let state = actor.character.jiuyuan_mut()?;
        state.bullets = state.bullets.saturating_add(amount).min(CAPACITY);
    }
    Ok(())
}

pub(crate) fn initial_value(initial: Option<crate::formula::Ratio>) -> Result<u8, String> {
    let value = initial.map(F::from_ratio).transpose()?.unwrap_or_default();
    if value.denominator != 1 || value.numerator > u128::from(CAPACITY) {
        return Err("Jiuyuan PowerBullets must be integral in 0..6.".into());
    }
    u8::try_from(value.numerator).map_err(|_| "Jiuyuan initial PowerBullets overflow".into())
}

pub(crate) fn initialize(config: &GameActorConfig, actor: &mut ActorRuntime) -> Result<(), String> {
    let state = actor.character.jiuyuan_mut()?;
    state.bullets = initial_value(config.initial_resources.bullets)?;
    let progression = ntesim_data::skill_levels::progression(
        &config.character_id,
        config.character_level,
        config.character_max_level,
    )?;
    state.breakthrough = progression["breakthrough"]
        .as_u64()
        .ok_or("Jiuyuan breakthrough missing")?;
    Ok(())
}

pub(crate) fn defeat(actor: &mut ActorRuntime) {
    if let crate::characters::RuntimeState::Jiuyuan(state) = &mut actor.character {
        state.bullets = 0;
    }
}
