pub(crate) mod awakenings;
pub(crate) mod branch;
pub(crate) mod bud_copy;
pub(crate) mod callback;
pub(crate) mod clock;
pub(crate) mod dream;
pub(crate) mod kit;
mod parameters;
pub(crate) mod plunge;
pub(crate) mod preview;
pub(crate) mod regression;
pub(crate) mod resource;
pub(crate) mod riposte;
pub(crate) mod skill;
mod switch;

// Player lambs, summoned sheep and Branch5 each apply this cap per request.
const SHEEP_TARGET_CAP: usize = 10;

fn sheep_targets(
    state: &crate::simulation::state::GameSimulatorState,
) -> impl Iterator<Item = usize> + '_ {
    state
        .targets
        .iter()
        .enumerate()
        .filter_map(|(index, target)| (target.hp_current > 0).then_some(index))
        .take(SHEEP_TARGET_CAP)
}

pub(crate) fn primary_packet(ability: &str) -> Option<&'static str> {
    match ability {
        "GA_Oneiroi_Melee" => Some("GE_Player_Oneiroi_Melee1_Damage"),
        "GA_Oneiroi_Skill" => Some("GE_Player_Oneiroi_Skill_Gun_Damage"),
        "GA_Oneiroi_UltraSkill" => Some("GE_Player_Oneiroi_UltraSkill_Damage"),
        "GA_Oneiroi_QTE" => Some("GE_Player_Oneiroi_QTE_Damage"),
        _ => None,
    }
}

pub(crate) fn buff_duration(ability: &str) -> Option<u64> {
    (ability == "GA_Oneiroi_Skill").then_some(20000000)
}

// Common.EndAbilitySkill; retrieved configuration, selected timer model.
pub(crate) const CINEMATIC_RELEASE: super::cinematics::Release =
    super::cinematics::Release::Notify {
        progress_us: 4004747,
        montage: "Oneiroi_UltraSkill",
    };
