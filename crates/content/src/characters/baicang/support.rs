//! Ordinary Support requires the real outgoing full Cycle and supported pair.
use crate::runtime_api::SupportEntry;
use crate::simulation::{GameScenarioRequest, state::GameSimulatorState};

pub(crate) const ENTRY: SupportEntry = SupportEntry {
    ability_id: "GA_Cang_QTE",
    damage_effect_id: "GE_Player_Cang_QTE_Damage",
    hit_delay_us: 1_000_358,
    recovery_us: 1_566_945,
    extra_damage_effects: &[],
};

pub(crate) fn select(
    _request: &GameScenarioRequest,
    state: &GameSimulatorState,
    new: usize,
    qualified_support: bool,
    _required: bool,
) -> Result<Option<&'static SupportEntry>, String> {
    if state.actors[new].locked_until_us > state.current_time_us || !qualified_support {
        return Ok(None);
    }
    Ok(Some(&ENTRY))
}
