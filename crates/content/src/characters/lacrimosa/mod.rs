pub(crate) mod awakenings;
pub(crate) mod bat_exit;
pub(crate) mod dot;
pub(crate) mod gift;
pub(crate) mod kit;
mod parameters;
pub(crate) mod preview;
pub(crate) mod skill;
pub(crate) mod sleep_in;
pub(crate) mod support;

// QTE and PerfectAtk spheres share the player box limit.
const TARGET_CAP: usize = 10;

pub(crate) const SUPPORT: crate::runtime_api::SinglePacketSupport =
    crate::runtime_api::SinglePacketSupport::new(
        "GA_Lacrimosa_QTE",
        "GE_Player_Lacrimosa_QTE1_Damage",
        100_000,
        600_000,
        600_000,
        0,
    )
    .with_target_cap(TARGET_CAP);

pub(crate) const SOURCE_SUPPORT: crate::runtime_api::SinglePacketSupport =
    crate::runtime_api::SinglePacketSupport::new(
        SUPPORT.entry.ability_id,
        SUPPORT.entry.damage_effect_id,
        930_483,
        1_408_210,
        1_408_210,
        // QTE.1's connected hit advances 0.4s at 20% montage speed.
        320_000,
    )
    .with_target_cap(TARGET_CAP);

const RANGED_RELEASE_US: u64 = 3_983_503;

pub(crate) fn primary_packet(ability: &str) -> Option<&'static str> {
    match ability {
        "GA_Lacrimosa_Melee" => Some("GE_Player_Lacrimosa_Melee1_Damage"),
        "GA_Lacrimosa_QTE" => Some(SUPPORT.entry.damage_effect_id),
        "GA_Lacrimosa_Skill" => Some("GE_Player_Lacrimosa_Skill1_Damage"),
        "GA_Lacrimosa_UltraSkill" => Some("GE_Player_Lacrimosa_UltraSkill1_Damage"),
        "GA_Lacrimosa_AirAttack" => Some("GE_Player_Lacrimosa_AirAttack_Damage"),
        "GA_Lacrimosa_ExtremEvadeAtk" => Some("GE_Player_Lacrimosa_PerfectEvadeAttack_Damage"),
        _ => None,
    }
}

pub(crate) fn buff_duration(
    awakening: &ntesim_data::AwakeningSelection,
    ability: &str,
) -> Option<u64> {
    if ability == "GA_Lacrimosa_QTE" && awakening.has_effect(2) {
        Some(parameters::PARAMETERS.a2_duration_us)
    } else {
        None
    }
}

// Explicit timelines supply their own recovery and packet coordinates.
pub(crate) const CINEMATIC_RELEASE: super::cinematics::Release =
    super::cinematics::Release::ActionCompletion;

pub(crate) fn source_cinematic_release(
    actor: &crate::simulation::state::ActorRuntime,
    ability: &str,
) -> Option<super::cinematics::Release> {
    if ability != "GA_Lacrimosa_UltraSkill" {
        return None;
    }
    let super::RuntimeState::Lacrimosa(state) = &actor.character else {
        return None;
    };
    // Both native pause components consume Common.EndAbilitySkill.
    let (progress_us, montage) = if state.melee {
        (4_218_461, "Lacrimosa_UltraSkill_ModB")
    } else {
        (RANGED_RELEASE_US, "Lacrimosa_UltraSkill")
    };
    Some(super::cinematics::Release::Notify {
        progress_us,
        montage,
    })
}
