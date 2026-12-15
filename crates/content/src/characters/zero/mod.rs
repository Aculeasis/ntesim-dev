pub(crate) mod awakenings;
pub(crate) mod callback;
pub(crate) mod kit;
mod parameters;
pub(crate) mod preview;
pub(crate) mod secondary;
pub(crate) mod skill;
pub(crate) mod support;
pub(crate) mod timing;

// GA_Female046 inherits these CoolDwonCurveTable bindings from GA_Female051.
pub(crate) const SKILL_COOLDOWN_US: u64 = 16_000_000;
pub(crate) const BURST_COOLDOWN_US: u64 = 15_000_000;

const TARGET_CAP: usize = 10;
const BURST_END_US: u64 = 4_167_317;

fn breakthrough(config: &crate::simulation::GameActorConfig) -> Result<u64, String> {
    ntesim_data::skill_levels::breakthrough(
        &config.character_id,
        config.character_level,
        config.character_max_level,
    )
    .map(u64::from)
}

pub(crate) fn primary_packet(ability: &str) -> Option<&'static str> {
    match ability {
        "GA_Female046_Melee" => Some("GE_Player_Female046_Melee1_Damage"),
        "GA_Female046_Skill" => Some("GE_Player_Female046_Skill1_Damage"),
        "GA_Female046_UltraSkill" => Some("GE_Player_Female046_UltraSkill1_Damage"),
        "GA_Female046_QTE" => Some("GE_Player_Female046_QTE1_Damage"),
        _ => None,
    }
}

pub(crate) fn buff_duration(
    awakening: &ntesim_data::AwakeningSelection,
    ability: &str,
) -> Option<u64> {
    if awakening.has_effect(5) && ability == "GA_Female046_QTE" {
        Some(parameters::PARAMETERS.support_atk_duration_us)
    } else {
        None
    }
}

// Explicit owner completion fallback; no reliable release notify is bound.
pub(crate) const CINEMATIC_RELEASE: super::cinematics::Release =
    super::cinematics::Release::ActionCompletion;
pub(crate) const AUTHORED_CINEMATIC_RELEASE: super::cinematics::Release =
    super::cinematics::Release::Notify {
        progress_us: BURST_END_US,
        montage: "char_m_skill_utraskill_Montage",
    };
