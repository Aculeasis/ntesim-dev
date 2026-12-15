pub(crate) mod air;
pub(crate) mod awakenings;
pub(crate) mod branch;
pub(crate) mod burst;
pub(crate) mod clock;
pub(crate) mod combat;
pub(crate) mod cyclone;
pub(crate) mod gaze;
pub(crate) mod held;
pub(crate) mod kit;
mod parameters;
pub(crate) mod power;
pub(crate) mod preview;
pub(crate) mod remora;
pub(crate) mod secondary;
pub(crate) mod skill;

const BOX_CAP: usize = 10;

fn box_targets(
    targets: &[crate::simulation::state::TargetRuntime],
    aim: usize,
) -> impl Iterator<Item = usize> + '_ {
    std::iter::once(aim)
        .chain((0..targets.len()).filter(move |&i| i != aim))
        .filter(move |&i| targets.get(i).is_some_and(|target| target.hp_current > 0))
        .take(BOX_CAP)
}

pub(crate) fn buff_duration(ability: &str) -> Option<u64> {
    match ability {
        "GA_Hathor_UltraSkill" => Some(parameters::PARAMETERS.emergency_duration_us),
        _ => None,
    }
}

pub(crate) fn primary_packet(ability: &str) -> Option<&'static str> {
    match ability {
        "GA_Hathor_Melee" => Some("GE_Player_Hathor_Melee1_Damage"),
        "GA_Hathor_Skill" => Some("GE_Player_Hathor_Skill1_Damage"),
        "GA_Hathor_UltraSkill" => Some("GE_Player_Hathor_UltraSkill1_Damage"),
        "GA_Hathor_QTE" => Some(secondary::QTE),
        _ => None,
    }
}

// Common.EndAbilitySkill; retrieved configuration, selected timer model.
const BURST_END_US: u64 = 4_518_597;
pub(crate) const CINEMATIC_RELEASE: super::cinematics::Release =
    super::cinematics::Release::Notify {
        progress_us: BURST_END_US,
        montage: "Hathor_UltraSkill",
    };
