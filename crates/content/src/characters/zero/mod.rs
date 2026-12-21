pub(crate) mod awakenings;
pub(crate) mod callback;
pub(crate) mod kit;
mod parameters;
mod profile;
pub(crate) mod secondary;
pub(crate) mod skill;
pub(crate) mod support;
pub(crate) mod timing;

// GA_Female046 inherits these CoolDwonCurveTable bindings from GA_Female051.
pub(crate) const SKILL_COOLDOWN_US: u64 = 16_000_000;
pub(crate) const BURST_COOLDOWN_US: u64 = 15_000_000;

const TARGET_CAP: usize = 10;

fn breakthrough(config: &crate::simulation::GameActorConfig) -> Result<u64, String> {
    ntesim_data::skill_levels::breakthrough(
        &config.character_id,
        config.character_level,
        config.character_max_level,
    )
    .map(u64::from)
}

pub(crate) fn primary_packet(ability: &str) -> Option<&'static str> {
    profile::MALE.primary(ability)
}

pub(crate) fn female_direct_binding(ability: &str, packet: &str) -> Option<&'static str> {
    if !profile::FEMALE.owns(ability, packet) {
        return None;
    }
    Some(match ability {
        "GA_Female046_Melee" if packet == profile::FEMALE.riposte => return None,
        "GA_Female046_Melee" => "GA_Female051_Melee",
        "GA_Female046_Skill" => "GA_Female051_Skill",
        "GA_Female046_UltraSkill" => "GA_Female051_UltraSkill",
        "GA_Female046_QTE" => "GA_Female051_QTE",
        _ => return None,
    })
}

pub(crate) fn project_female(action: &mut crate::build::PublicAction) {
    if let crate::simulation::GameActionCommand::InvokeAbility {
        ability_id,
        damage_effect_id,
        ..
    } = &mut action.command
    {
        let profile = &profile::FEMALE;
        if damage_effect_id == profile::MALE.plunge {
            *damage_effect_id = profile.plunge.into();
        } else if let Some(packet) = profile.primary(ability_id) {
            *damage_effect_id = packet.into();
        }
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
