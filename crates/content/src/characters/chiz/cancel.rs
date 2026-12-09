//! Actual owner gates and remaining hit-pause inheritance across montage inputs.
use crate::runtime_api::CallbackContext;
use crate::simulation::{GameScenarioRequest, PlayerInput, state::ActorRuntime};
use ntesim_core::kernel::timing::HitlagWindow;

pub(crate) fn inherited_windows(
    _request: &GameScenarioRequest,
    actor: &ActorRuntime,
    now: u64,
) -> Vec<HitlagWindow> {
    {
        let mut windows = super::pressed::live_windows(actor, now);
        {
            windows.extend(super::clock::live_windows(actor, now));
        }
        windows
    }
}
pub(crate) fn recovery(
    request: &GameScenarioRequest,
    actor: &ActorRuntime,
    input: &str,
    now: u64,
) -> Option<u64> {
    if (input != "GA_Chiichan073_Melee" || request.uses_source_timing())
        && let Some(gate) = super::clock::input_gate(actor, input)
    {
        return Some(gate);
    }
    if let Some(gate) = super::pressed::input_gate(actor, input) {
        return Some(gate);
    }
    if input == "jump" {
        if let Some(gate) = super::clock::jump_gate(actor) {
            return Some(gate);
        }
        if !super::pressed::has_active(actor) && !super::clock::has_active(actor) {
            return Some(now);
        }
    }
    None
}
pub(crate) fn player_input(
    _request: &GameScenarioRequest,
    actor: &mut ActorRuntime,
    input: PlayerInput,
) -> Result<(), String> {
    if input == PlayerInput::Jump {
        super::pressed::mark_jump(actor)?;
    }
    Ok(())
}
pub(crate) fn committed_input(
    ctx: &mut CallbackContext<'_>,
    owner: usize,
    input: PlayerInput,
) -> Result<(), String> {
    if input != PlayerInput::Jump {
        return Ok(());
    }
    super::pressed::commit_jump(&mut ctx.state.actors[owner], ctx.queue)?;
    super::clock::stop(
        &mut ctx.state.actors[owner],
        ctx.queue,
        ctx.state.current_time_us,
    )?;
    let state = ctx.state.actors[owner].character.chiz_mut()?;
    state.normal_stage = 0;
    state.normal_started_us = None;
    Ok(())
}
