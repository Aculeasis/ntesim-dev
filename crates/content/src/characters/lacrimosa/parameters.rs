use crate::simulation::ExactFraction;

pub(super) struct Parameters {
    pub(super) resonance_defense_ignore: ExactFraction,
    pub(super) a2_damage_bonus: ExactFraction,
    pub(super) a2_duration_us: u64,
}

// Global 2026-10-04 DT_LacrimosaEffectFigure; only consumed owner parameters.
pub(super) const PARAMETERS: Parameters = Parameters {
    resonance_defense_ignore: ExactFraction {
        numerator: 1,
        denominator: 5,
    },
    a2_damage_bonus: ExactFraction {
        numerator: 3,
        denominator: 20,
    },
    a2_duration_us: 15000000,
};

// DT_CharacterAbilityConfig/1004/PassiveAbilityList.
pub(super) const TOMATO_BANQUET_BREAKTHROUGH: u8 = 2;
pub(super) const SLEEP_IN_BREAKTHROUGH: u8 = 4;

pub(super) fn passive_unlocked(
    config: &crate::simulation::GameActorConfig,
    required: u8,
) -> Result<bool, String> {
    let stage = ntesim_data::skill_levels::breakthrough(
        &config.character_id,
        config.character_level,
        config.character_max_level,
    )?;
    Ok(stage >= u32::from(required))
}
