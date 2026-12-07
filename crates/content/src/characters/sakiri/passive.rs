//! Sakiri Passive 1 (Breakthrough >= 2, `GA_Sagiri_Passive_1` -> `Buff_Reaction_ZhouAn8_1003`)
//! and Passive 2 (Breakthrough >= 4, `GA_Sagiri_Passive_2` -> `Buff_Sagiri003_Passive1`).
use crate::simulation::state::GameSimulatorState;
use crate::simulation::{ExactFraction, GameActorConfig, GameScenarioRequest};

const SOURCE: &str = "character:1003";
const PASSIVE1_MIN_BREAKTHROUGH: u64 = 2;
const PASSIVE2_MIN_BREAKTHROUGH: u64 = 4;
const SCORCH_DOT_MAX_HANDLES: usize = 4;

fn breakthrough(config: &GameActorConfig) -> Result<u32, String> {
    ntesim_data::skill_levels::breakthrough(
        &config.character_id,
        config.character_level,
        config.character_max_level,
    )
}

pub(crate) fn passive1_unlocked(config: &GameActorConfig) -> Result<bool, String> {
    Ok(config.character_id == SOURCE
        && u64::from(breakthrough(config)?) >= PASSIVE1_MIN_BREAKTHROUGH)
}

pub(crate) fn passive2_unlocked(config: &GameActorConfig) -> Result<bool, String> {
    Ok(config.character_id == SOURCE
        && u64::from(breakthrough(config)?) >= PASSIVE2_MIN_BREAKTHROUGH)
}

pub(crate) fn scorch_extension_eligible(
    request: &GameScenarioRequest,
    state: &GameSimulatorState,
) -> bool {
    request.actors.iter().enumerate().any(|(index, actor)| {
        state.actors.get(index).is_some_and(|rt| rt.hp > 0)
            && passive1_unlocked(actor).unwrap_or(false)
    })
}

/// Active DoT handle count on `target_index` while Scorch is active (`Buff_Reaction_ZhouAn8_1003`
/// / `Cau_AnHunZhou8_1003`: `+0.25 * handles` FinalDamageUp, capped at `+1.0`).
pub(crate) fn scorch_dot_final_bonus(
    request: &GameScenarioRequest,
    state: &GameSimulatorState,
    target_index: usize,
    now_us: u64,
) -> Result<Option<ExactFraction>, String> {
    if !scorch_extension_eligible(request, state) {
        return Ok(None);
    }
    let scorch_active = state
        .reactions
        .scorch
        .get(&target_index)
        .is_some_and(|scorch| scorch.expires_at_us > now_us);
    if !scorch_active {
        return Ok(None);
    }
    // The active Scorch carrier adds one effect to the owner-managed count.
    let handles =
        crate::registry::active_dot_effects(request, state, target_index, now_us).saturating_add(1);
    let capped = handles.min(SCORCH_DOT_MAX_HANDLES) as u128;
    Ok(Some(ExactFraction::new(capped, 4)?))
}
