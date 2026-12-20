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

pub(crate) fn on_jump(
    ctx: &mut crate::runtime_api::CallbackContext<'_>,
    owner: usize,
) -> Result<(), String> {
    super::clock::exit(ctx, owner, false)?;
    let state = ctx.state.actors[owner].character.chaos_mut()?;
    state.normal_stage = 0;
    state.normal_started_us = None;
    Ok(())
}
