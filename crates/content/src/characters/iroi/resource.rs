//! Moon is reserved by Dream; its live balance drains on the released clock.
use super::awakenings::State;
use crate::simulation::{ExactFraction as F, GameActorConfig, state::ActorRuntime};

pub(crate) fn initial_value(initial: Option<crate::formula::Ratio>) -> Result<F, String> {
    let value = initial.map(F::from_ratio).transpose()?.unwrap_or_default();
    if value
        .try_cmp(F::new(100, 1)?)
        .map_err(|e| e.to_string())?
        .is_gt()
    {
        return Err("Iroi initial Moon exceeds capacity100.".into());
    }
    Ok(value)
}

pub(crate) fn initialize(config: &GameActorConfig, actor: &mut ActorRuntime) -> Result<(), String> {
    let value = initial_value(config.initial_resources.moon)?;
    actor.character.iroi_mut()?.moon = if config.awakening.has_effect(1) {
        F::new(100, 1)?
    } else {
        value
    };
    Ok(())
}

pub(crate) fn duration_us(moon: F) -> Result<u64, String> {
    moon.mul(F::new(125_000, 1)?)?.round_u64()
}

// A1 restores three Moon per World second. Reads project the balance without
// consuming the interval. Field entry commits the balance and overflow once.
fn recovered(state: &State, world: u64) -> Result<(F, F), String> {
    let Some(since) = state.off_field_since_world_us else {
        return Ok((state.moon, F::default()));
    };
    let gain = F::new(u128::from(world - since) * 3, 1_000_000)?;
    let balance = state.moon.add(gain)?;
    let cap = F::new(100, 1)?;
    if balance.try_cmp(cap).map_err(|e| e.to_string())?.is_gt() {
        Ok((cap, balance.sub(cap)?))
    } else {
        Ok((balance, F::default()))
    }
}

pub(crate) fn remaining(state: &State, now: u64, world: u64) -> Result<F, String> {
    if !state.dream_active {
        return Ok(recovered(state, world)?.0);
    }
    if now <= state.dream_release_us {
        return Ok(state.moon);
    }
    if now >= state.dream_end_us {
        return Ok(F::default());
    }
    let spent = F::new(u128::from(now - state.dream_release_us), 125_000)?;
    if spent
        .try_cmp(state.moon)
        .map_err(|e| e.to_string())?
        .is_ge()
    {
        Ok(F::default())
    } else {
        state.moon.sub(spent)
    }
}

pub(crate) fn dream_active(state: &State, now: u64) -> bool {
    state.dream_active && now < state.dream_end_us
}

pub(crate) fn on_field_change(
    ctx: &mut crate::runtime_api::CallbackContext<'_>,
    owner: usize,
    entered: bool,
) -> Result<(), String> {
    if !ctx.request.actors[owner].awakening.has_effect(1) {
        return Ok(());
    }
    let actor = &mut ctx.state.actors[owner];
    let world = actor.world_time_us;
    let state = actor.character.iroi_mut()?;
    if entered && actor.hp > 0 && !state.dream_active {
        let (balance, overflow) = recovered(state, world)?;
        state.moon = balance;
        state.moon_overflow = state.moon_overflow.add(overflow)?;
    }
    state.off_field_since_world_us = (!entered && actor.hp > 0).then_some(world);
    Ok(())
}
