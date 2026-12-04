use crate::simulation::ExactFraction;

pub(super) struct Parameters {
    pub(super) a3_single_mark_damage_bonus: ExactFraction,
    pub(super) a3_multiple_mark_damage_bonus: ExactFraction,
    pub(super) a6_gnaw_ratio_add: ExactFraction,
    pub(super) pack_fang_bonus: ExactFraction,
    pub(super) apprehension_bonus: ExactFraction,
    pub(super) pack_duration_us: u64,
    pub(super) a2_crit_rate: ExactFraction,
    pub(super) a2_duration_us: u64,
    pub(super) resonance_skill_resistance_reduction: ExactFraction,
    pub(super) mark_duration_us: u64,
    pub(super) a4_mark_duration_us: u64,
}

// DT_SkiaEffectFigure. A Skill lock represents three fangs at 2% RES each.
pub(super) const PARAMETERS: Parameters = Parameters {
    a3_single_mark_damage_bonus: ExactFraction {
        numerator: 2,
        denominator: 25,
    },
    a3_multiple_mark_damage_bonus: ExactFraction {
        numerator: 1,
        denominator: 25,
    },
    a6_gnaw_ratio_add: ExactFraction {
        numerator: 1,
        denominator: 5,
    },
    pack_fang_bonus: ExactFraction {
        numerator: 1,
        denominator: 10,
    },
    apprehension_bonus: ExactFraction {
        numerator: 1,
        denominator: 10,
    },
    pack_duration_us: 15_000_000,
    a2_crit_rate: ExactFraction {
        numerator: 1,
        denominator: 10,
    },
    a2_duration_us: 15_000_000,
    resonance_skill_resistance_reduction: ExactFraction {
        numerator: 3,
        denominator: 50,
    },
    mark_duration_us: 6_000_000,
    a4_mark_duration_us: 12_000_000,
};
