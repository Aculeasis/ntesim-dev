use crate::runtime_api::ScorchEnhancement;
use crate::simulation::{GameScenarioRequest, state::GameSimulatorState};
use std::collections::BTreeSet;

pub(crate) fn policy(
    request: &GameScenarioRequest,
    state: &GameSimulatorState,
) -> Result<Option<ScorchEnhancement>, String> {
    let owner = request
        .actors
        .iter()
        .zip(&state.actors)
        .position(|(config, actor)| config.character_id == "character:1036" && actor.hp > 0);
    let Some(owner_actor_index) = owner else {
        return Ok(None);
    };
    let owner = state.actors[owner_actor_index].character.zankou()?;
    Ok(owner.silent_sunset.then_some(ScorchEnhancement {
        owner_actor_index,
        stack_cap: 3,
    }))
}

pub(crate) fn dot_eligible(
    request: &GameScenarioRequest,
    state: &GameSimulatorState,
    owner_actor_index: usize,
    damage_effect_id: &str,
    semantic_tags: &BTreeSet<String>,
) -> bool {
    request.actors[owner_actor_index].character_id == "character:1036"
        && state.actors[owner_actor_index].hp > 0
        && semantic_tags.contains(crate::characters::packet_semantics::DOT_DAMAGE_TAG)
        && damage_effect_id != "ntesim.reaction.scorch"
}
