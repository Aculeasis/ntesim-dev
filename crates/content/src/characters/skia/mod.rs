pub(crate) mod awakenings;
pub(crate) mod entry_state;
pub(crate) mod kit;
mod parameters;
pub(crate) mod preview;
pub(crate) mod skill;
pub(crate) mod timing;

pub(crate) const SUPPORT: crate::runtime_api::SinglePacketSupport =
    crate::runtime_api::SinglePacketSupport::new(
        "GA_Skia_QTE",
        "GE_Player_Skia_QTE1_Damage",
        1_077_783,
        1_325_741,
        1_210_463,
        0,
    );

pub(crate) const SOURCE_SUPPORT: crate::runtime_api::SinglePacketSupport =
    crate::runtime_api::SinglePacketSupport {
        // Both QTE gates fall after the 400 ms contact pause at 20% playback speed.
        connected_pause_us: 320_000,
        ..SUPPORT
    };

pub(crate) fn primary_packet(ability: &str) -> Option<&'static str> {
    match ability {
        "GA_Skia_Melee" => Some("GE_Player_Skia_Melee1_Damage"),
        "GA_Skia_Skill" => Some("GE_Player_Skia_Skill1_Damage"),
        "GA_Skia_UltraSkill" => Some("GE_Player_Skia_UltraSkill1_Damage"),
        "GA_Skia_QTE" => Some(SUPPORT.entry.damage_effect_id),
        _ => None,
    }
}

pub(crate) fn buff_duration(
    awakening: &ntesim_data::AwakeningSelection,
    ability: &str,
) -> Option<u64> {
    if ability == "GA_Skia_Skill" && awakening.has_effect(2) {
        Some(parameters::PARAMETERS.a2_duration_us)
    } else {
        None
    }
}

// GA_Skia_UltraSkill's pause component listens to Common.EndAbilitySkill.
pub(crate) const CINEMATIC_RELEASE: super::cinematics::Release =
    super::cinematics::Release::Notify {
        progress_us: 4_162_118,
        montage: "Skia_UltraSkill",
    };
