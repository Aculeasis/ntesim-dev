//! Jump cancels and Normal-to-Verdict holds use source progress, without retries.
use crate::simulation::{GameScenarioRequest, state::ActorRuntime};

pub(crate) fn recovery(
    request: &GameScenarioRequest,
    actor: &ActorRuntime,
    ability: &str,
    now: u64,
) -> Result<Option<u64>, String> {
    use super::clock::cancel::Family;
    let family = match ability {
        "jump" => Family::Jump,
        "dash" => Family::Movement,
        "GA_Chaos071_Skill" => Family::Skill,
        "GA_Chaos071_UltraSkill" => Family::Burst,
        "GA_Chaos071_Melee" if request.uses_source_timing() => Family::Normal,
        _ => return Ok(None),
    };
    super::clock::cancel::gate(actor, now, family)
}

/// Earliest source yield for the minimum hold of the actual native producer.
pub(crate) fn input_window(
    _request: &GameScenarioRequest,
    actor: &ActorRuntime,
    now: u64,
) -> Result<u64, String> {
    super::clock::cancel::input_window(actor, now)
}

pub(crate) fn combo(
    _request: &GameScenarioRequest,
    actor: &ActorRuntime,
    now: u64,
    hold: u64,
) -> Result<Option<u64>, String> {
    super::clock::cancel::combo(actor, now, hold)
}

pub(crate) fn on_jump(
    ctx: &mut crate::runtime_api::CallbackContext<'_>,
    owner: usize,
) -> Result<(), String> {
    super::clock::exit(ctx, owner)?;
    let state = ctx.state.actors[owner].character.chaos_mut()?;
    state.normal_stage = 0;
    state.normal_started_us = None;
    Ok(())
}
