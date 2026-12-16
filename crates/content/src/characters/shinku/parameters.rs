use crate::simulation::ExactFraction;

pub(crate) const BOX_TARGET_CAP: usize = 10;
pub(crate) const REACTION_TARGET_CAP: usize = 30;

pub(crate) struct Parameters {
    pub(crate) rage_damage_bonus: ExactFraction,
    pub(crate) resonance_rage_damage_bonus: ExactFraction,
    pub(crate) a6_rage_skill_ratio_add: ExactFraction,
    pub(crate) resonance_crit_rate: ExactFraction,
    pub(crate) a1_defense_ignore: ExactFraction,
    pub(crate) resonance_defense_ignore: ExactFraction,
    pub(crate) normal_recoveries_us: [u64; 5],
    pub(crate) skill_recovery_us: u64,
    pub(crate) skill_cooldown_us: u64,
    pub(crate) skill_rage_recovery_us: u64,
    pub(crate) burst_cooldown_us: u64,
    pub(crate) burst_default_cinematic_us: u64,
    pub(crate) burst_default_recovery_us: u64,
    pub(crate) burst_boss_cinematic_us: u64,
    pub(crate) burst_boss_recovery_us: u64,
    pub(crate) judgment_first_recovery_us: u64,
    pub(crate) judgment_combo_recovery_us: u64,
    pub(crate) verdict_cinematic_us: u64,
    pub(crate) verdict_recovery_us: u64,
    pub(crate) rage_duration_us: u64,
    pub(crate) a2_cosmos_resistance_reduction: ExactFraction,
    pub(crate) a2_resistance_duration_us: u64,
    pub(crate) fading_reason_max: u64,
    pub(crate) passive1_min_breakthrough: u8,
    pub(crate) passive1_aoe_icd_us: u64,
    pub(crate) passive1_atk_per_stack: ExactFraction,
    pub(crate) passive1_atk_duration_us: u64,
    pub(crate) passive1_atk_max_stacks: u32,
    pub(crate) passive2_min_breakthrough: u8,
    pub(crate) passive2_non_boss_ultra_damage: ExactFraction,
    pub(crate) watch_unattack_us: u64,
    pub(crate) watch_tick_us: u64,
    pub(crate) watch_max_stacks: u32,
    pub(crate) watch_a4_max_stacks: u32,
    pub(crate) a5_def_percent: ExactFraction,
    pub(crate) a5_heal_atk_multiplier: u64,
}

// Consumed DT_ShinkuEffectFigure, CoolDwonCurveTable, DT_ReactionExtendDataTable, and blueprint parameters.
pub(crate) const PARAMETERS: Parameters = Parameters {
    rage_damage_bonus: ExactFraction {
        numerator: 3,
        denominator: 10,
    },
    resonance_rage_damage_bonus: ExactFraction {
        numerator: 3,
        denominator: 10,
    },
    a6_rage_skill_ratio_add: ExactFraction {
        numerator: 3,
        denominator: 10,
    },
    resonance_crit_rate: ExactFraction {
        numerator: 1,
        denominator: 10,
    },
    a1_defense_ignore: ExactFraction {
        numerator: 3,
        denominator: 25,
    },
    resonance_defense_ignore: ExactFraction {
        numerator: 3,
        denominator: 20,
    },
    // BreakSkill_AnySkill on the corresponding grounded Normal and Skill montages.
    normal_recoveries_us: [1_100_024, 849_980, 1_133_364, 1_200_323, 966_858],
    skill_recovery_us: 949_872,
    skill_cooldown_us: 3_000_000,
    skill_rage_recovery_us: 983_251,
    burst_cooldown_us: 20_000_000,
    burst_default_cinematic_us: 7_249_997,
    burst_default_recovery_us: 7_253_918,
    burst_boss_cinematic_us: 6_050_122,
    burst_boss_recovery_us: 6_050_162,
    judgment_first_recovery_us: 516_977,
    judgment_combo_recovery_us: 683_255,
    verdict_cinematic_us: 5_300_056,
    verdict_recovery_us: 5_300_172,
    rage_duration_us: 13_000_000,
    a2_cosmos_resistance_reduction: ExactFraction {
        numerator: 1,
        denominator: 10,
    },
    a2_resistance_duration_us: 20_000_000,
    fading_reason_max: 12,
    passive1_min_breakthrough: 2,
    passive1_aoe_icd_us: 1_000_000,
    passive1_atk_per_stack: ExactFraction {
        numerator: 1,
        denominator: 20,
    },
    passive1_atk_duration_us: 30_000_000,
    passive1_atk_max_stacks: 10,
    passive2_min_breakthrough: 4,
    passive2_non_boss_ultra_damage: ExactFraction {
        numerator: 1,
        denominator: 2,
    },
    watch_unattack_us: 2_000_000,
    watch_tick_us: 1_000_000,
    watch_max_stacks: 8,
    watch_a4_max_stacks: 16,
    a5_def_percent: ExactFraction {
        numerator: 1,
        denominator: 2,
    },
    a5_heal_atk_multiplier: 3,
};
