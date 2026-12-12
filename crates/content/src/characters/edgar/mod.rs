pub(crate) mod awakenings;
pub(crate) mod clock;
pub(crate) mod effects;
pub(crate) mod kit;
mod parameters;
pub(crate) mod preview;
pub(crate) mod secondary;
pub(crate) mod skill;

pub(crate) fn buff_duration(
    _awakening: &ntesim_data::AwakeningSelection,
    ability: &str,
) -> Option<u64> {
    if ability == "GA_Edgar_UltraSkill" {
        Some(13_000_000)
    } else {
        None
    }
}

pub(crate) fn primary_packet(ability: &str) -> Option<&'static str> {
    match ability {
        "GA_Edgar_QTE" => Some("GE_Player_Edgar_QTE_Damage"),
        "GA_Edgar_Melee" => Some("GE_Player_Edgar_Melee1_Damage"),
        "GA_Edgar_Skill" => Some("GE_Player_Edgar_Skill_Damage"),
        "GA_Edgar_UltraSkill" => Some("GE_Player_Edgar_UltraSkill_Damage"),
        _ => None,
    }
}

pub(crate) fn observe_admission(
    request: &crate::simulation::GameScenarioRequest,
    state: &mut crate::simulation::state::GameSimulatorState,
    actor_index: usize,
    _ability: &str,
    metadata: &crate::simulation::metadata::ActionMetadata,
    trace: &mut crate::simulation::GameTrace,
) -> Result<(), String> {
    effects::observe_support(request, state, actor_index, metadata, trace)
}

// Common.EndAbilitySkill; retrieved configuration, selected timer model.
pub(crate) const BURST_CINEMATIC_RELEASE_US: u64 = 3_402_224;
pub(crate) const CINEMATIC_RELEASE: super::cinematics::Release =
    super::cinematics::Release::Notify {
        progress_us: BURST_CINEMATIC_RELEASE_US,
        montage: "Edgar_UltraSkill",
    };
