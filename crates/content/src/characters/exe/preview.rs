use crate::formula::Ratio;
use crate::registry::PreviewCharacterProfile;

pub(crate) fn profile() -> PreviewCharacterProfile {
    PreviewCharacterProfile {
        slug: "exe",
        character_id: super::ID,
        awakening: ntesim_data::AwakeningSelection::prefix(0),
        weapon_id: "weapon:fork_exe",
        set_id: None,
        weapon_tier: 1,
        base_atk: 676,
        atk_ratio: Ratio {
            numerator: 1246,
            denominator: 1,
        },
        hp: 15_271,
        def: 884,
        ability_id: super::SKILL,
        damage_effect_id: super::REDIRECT,
        external_atk_rate_claim: Ratio {
            numerator: 73,
            denominator: 100,
        },
        energy_cost: 0,
        gear_procs: Vec::new(),
    }
}
