//! Owner montage coordinates in microseconds, rounded up before local hit pause.

pub(super) const N1: &str = "GE_Player_Nitsa_Melee1_1_Damage";
pub(super) const SOW: &str = "GE_Player_Nitsa_Skill1_1_Damage";
pub(super) const EMPATHY: &str = "GE_Player_Nitsa_Sup_Skill_2_Damage";
pub(super) const D1: &str = "GE_Player_Nitsa_Sup_Skill1_1_Damage";
pub(super) const D1_END: &str = "GE_Player_Nitsa_Sup_Skill1_2_Damage";
pub(super) const D2: &str = "GE_Player_Nitsa_Sup_Skill2_1_Damage";
pub(super) const D3: &str = "GE_Player_Nitsa_Sup_Skill3_2_Damage";
pub(super) const ULTIMATE: &str = "GE_Player_Nitsa_UltraSkill_Damage";
pub(super) const CHECKMATE: &str = "GE_Player_Nitsa_SuperSkill_End_1_Damage";
pub(super) const FINAL: &str = "GE_Player_Nitsa_SuperSkill_End_4_Damage";
pub(super) const PLUNGE: &str = "GE_Player_Nitsa_AirAttack_Damage";
pub(super) const RIPOSTE: &str = "GE_Player_Nitsa_PerfectEvadeAttack_Damage";
pub(super) const SUPPORT: &str = "GE_Player_Nitsa_QTE_Damage";

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Kind {
    Normal(usize),
    Air,
    Riposte,
    Support,
    Sow,
    Into,
    Dread1,
    Dread2,
    Dread3,
    Checkmate,
    Burst,
}

use Kind::*;

#[derive(Clone, Copy)]
pub(super) struct Gates {
    pub recovery: u64,
    pub jump: u64,
    pub movement: u64,
    pub any: u64,
    pub switch: u64,
}

const fn gates(recovery: u64, jump: u64, movement: u64, any: u64, switch: u64) -> Gates {
    Gates {
        recovery,
        jump,
        movement,
        any,
        switch,
    }
}

type Hit = (&'static str, u64);
const NORMAL: [&[Hit]; 5] = [
    &[(N1, 122_083), ("GE_Player_Nitsa_Melee1_2_Damage", 369_047)],
    &[
        ("GE_Player_Nitsa_Melee2_1_Damage", 195_546),
        ("GE_Player_Nitsa_Melee2_2_Damage", 397_468),
    ],
    &[
        ("GE_Player_Nitsa_Melee3_1_Damage", 121_161),
        ("GE_Player_Nitsa_Melee3_2_Damage", 218_185),
        ("GE_Player_Nitsa_Melee3_3_Damage", 361_622),
    ],
    &[
        ("GE_Player_Nitsa_Melee4_1_Damage", 125_671),
        ("GE_Player_Nitsa_Melee4_2_Damage", 356_482),
        ("GE_Player_Nitsa_Melee4_3_Damage", 565_010),
        ("GE_Player_Nitsa_Melee4_4_Damage", 628_161),
        ("GE_Player_Nitsa_Melee4_3_Damage", 689_033),
        ("GE_Player_Nitsa_Melee4_4_Damage", 767_598),
        ("GE_Player_Nitsa_Melee4_3_Damage", 832_787),
        ("GE_Player_Nitsa_Melee4_4_Damage", 898_651),
        ("GE_Player_Nitsa_Melee4_3_Damage", 980_809),
        ("GE_Player_Nitsa_Melee4_4_Damage", 1_039_016),
    ],
    &[
        ("GE_Player_Nitsa_Melee5_1_Damage", 112_330),
        ("GE_Player_Nitsa_Melee5_2_Damage", 627_044),
    ],
];

impl Kind {
    pub(super) fn select(effect: &str, stage: usize) -> Option<Self> {
        Some(match effect {
            N1 => Normal(stage),
            PLUNGE => Air,
            RIPOSTE => Riposte,
            SUPPORT => Support,
            SOW => Sow,
            EMPATHY => Into,
            D1 => Dread1,
            D2 => Dread2,
            D3 => Dread3,
            CHECKMATE => Checkmate,
            ULTIMATE => Burst,
            _ => return None,
        })
    }

    pub(super) const fn hits(self) -> &'static [Hit] {
        match self {
            Normal(stage) => NORMAL[stage],
            Air => &[(PLUNGE, 33_334)],
            Riposte => &[(RIPOSTE, 179_204)],
            Support => &[(SUPPORT, 709_914)],
            Sow => &[
                (SOW, 245_029),
                ("GE_Player_Nitsa_Skill1_2_Damage", 454_960),
                ("GE_Player_Nitsa_Skill1_3_Damage", 706_893),
                ("GE_Player_Nitsa_Skill1_4_Damage", 948_349),
            ],
            Into => &[
                (EMPATHY, 360_519),
                (EMPATHY, 610_252),
                ("GE_Player_Nitsa_Sup_Skill_3_Damage", 1_402_005),
            ],
            Dread1 => &[(D1, 133_312), (D1, 254_976), (D1_END, 505_549 + 420_000)],
            Dread2 => &[
                (D2, 358_475),
                (D2, 438_300),
                (D2, 549_134),
                (D2, 625_337),
                (D2, 1_161_882),
            ],
            Dread3 => &[(D3, 666_230 + 400_000)],
            Checkmate => &[
                (CHECKMATE, 642_582),
                ("GE_Player_Nitsa_SuperSkill_End_2_Damage", 947_503),
                ("GE_Player_Nitsa_SuperSkill_End_3_Damage", 1_242_115),
                ("GE_Player_Nitsa_SuperSkill_End_3_Damage", 1_303_255),
                ("GE_Player_Nitsa_SuperSkill_End_3_Damage", 1_374_758),
                ("GE_Player_Nitsa_SuperSkill_End_3_Damage", 1_446_260),
                ("GE_Player_Nitsa_SuperSkill_End_3_Damage", 1_526_812),
                (FINAL, 2_015_107),
                ("GE_Player_Nitsa_SuperSkill_End_4_Damage_Ex", 2_015_107),
            ],
            Burst => &[
                (ULTIMATE, 4_552_228),
                (ULTIMATE, 4_580_861),
                (ULTIMATE, 4_611_881),
                (ULTIMATE, 4_639_321),
                (ULTIMATE, 4_665_568),
                (ULTIMATE, 4_712_097),
                ("GE_Player_Nitsa_UltraSkill_Damage1", 5_341_519),
            ],
        }
    }

    pub(super) const fn gates(self) -> Gates {
        // TriggerEndAbilityEffect is the fallback where an input has no earlier gate.
        match self {
            Normal(stage) => [
                gates(1_162_228, 546_063, 601_115, 582_371, 1_162_228),
                gates(1_300_403, 856_686, 961_776, 936_477, 1_300_403),
                gates(1_370_463, 862_524, 1_014_322, 920_908, 1_370_463),
                gates(1_753_417, 1_476_607, 1_618_068, 1_550_394, 1_753_417),
                gates(2_004_492, 2_004_492, 1_012_750, 954_846, 2_004_492),
            ][stage],
            Air => gates(532_204, 147_006, 565_294, 296_056, 532_204),
            Riposte => gates(1_346_500, 0, 667_511, 667_511, 1_346_500),
            Support => gates(1_205_203, 1_139_644, 1_139_644, 1_139_644, 819_408),
            Sow => gates(2_758_866, 1_087_784, 1_659_942, 1_157_314, 0),
            Into => gates(2_704_502, 2_505_611, 2_561_871, 2_505_611, 1_432_040),
            Dread1 => gates(1_482_670, 990_906, 1_221_195, 1_164_506, 1_164_506),
            Dread2 => gates(1_547_520, 1_341_685, 1_518_800, 1_468_414, 1_468_414),
            Dread3 => gates(2_133_009, 1_565_207, 1_682_260, 1_638_311, 1_499_331),
            Checkmate => gates(2_758_866, 2_159_392, 2_327_061, 2_192_327, 2_070_879),
            Burst => gates(6_688_554, 6_022_539, 6_501_652, 6_022_539, 6_240_488),
        }
    }

    // BP_JumpSection LinkValue + nFrame/60 + explicit fDelayTriggerTime.
    pub(super) fn chain(self) -> Option<std::ops::Range<u64>> {
        Some(match self {
            Normal(0) => 456_790..1_162_228,
            Normal(1) => 659_064..827_494,
            Normal(2) => 789_914..843_063,
            Normal(3) => 1_110_714..1_434_686,
            Riposte => 805_373..836_041,
            Into => 2_019_944..2_339_380,
            Dread1 => 879_248..1_038_882,
            Dread2 => 1_258_475..1_289_999,
            Dread3 => 1_443_153..1_735_487,
            _ => return None,
        })
    }

    pub(super) const fn cap(self) -> usize {
        match self {
            Support | Burst => 12,
            _ => 10,
        }
    }
}

pub(super) fn pause(effect: &str) -> Option<(u64, u32)> {
    Some(match effect {
        N1 | PLUNGE => (50_000, 20_000),
        "GE_Player_Nitsa_Melee1_2_Damage" | "GE_Player_Nitsa_Melee2_1_Damage" | D1 => {
            (40_000, 20_000)
        }
        "GE_Player_Nitsa_Melee2_2_Damage" | SOW | CHECKMATE => (30_000, 20_000),
        "GE_Player_Nitsa_Melee3_1_Damage" => (40_000, 10_000),
        "GE_Player_Nitsa_Melee3_2_Damage" | "GE_Player_Nitsa_Melee3_3_Damage" | D2 => {
            (20_000, 10_000)
        }
        "GE_Player_Nitsa_Melee4_1_Damage" | "GE_Player_Nitsa_Melee4_2_Damage" => (20_000, 20_000),
        "GE_Player_Nitsa_Melee5_1_Damage" => (20_000, 40_000),
        "GE_Player_Nitsa_Melee5_2_Damage" | D1_END => (60_000, 20_000),
        RIPOSTE => (50_000, 40_000),
        SUPPORT => (50_000, 30_000),
        "GE_Player_Nitsa_Sup_Skill_3_Damage" => (30_000, 40_000),
        "GE_Player_Nitsa_Skill1_2_Damage"
        | "GE_Player_Nitsa_Skill1_3_Damage"
        | "GE_Player_Nitsa_Skill1_4_Damage"
        | D3
        | FINAL
        | "GE_Player_Nitsa_UltraSkill_Damage1"
        | "GE_Player_Nitsa_Level3_Qiantai_1_Damage" => (80_000, 40_000),
        _ => return None,
    })
}
