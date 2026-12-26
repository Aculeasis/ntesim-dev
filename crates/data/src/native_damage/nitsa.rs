//! Nitsa's static damage rows and conditional ATK coefficients.
use super::{DamageType, Packet, SourceCategory};

/// Additional ATK ratios from DT_NitsaEffectFigure. The owner selects the
/// applicable modifiers independently of each packet's base ATK array.
#[derive(Clone, Copy, Debug)]
pub enum Curve {
    Checkmate,
    UltimateXingling,
    UltimateHun,
    A3Checkmate,
    A3FracturedPsyche,
    A3SingleTarget,
    ResonanceUltimate,
    ResonanceUltimateFinal,
    ResonanceUltimateXingling,
    ResonanceUltimateHun,
}

impl Curve {
    /// One-based effective talent level. 10,000 basis points equal 100% ATK.
    pub fn basis_points(self, level: u32) -> Result<u32, String> {
        let values: &[u32; 13] = match self {
            // Nitsa_Gskill_Ex_Coef
            Self::Checkmate => &[
                21445, 23161, 25013, 27015, 29176, 31510, 34031, 36753, 39693, 42869, 46298, 50002,
                54002,
            ],
            // Nitsa_Ultraskill_Ex_Xingling_Coef
            Self::UltimateXingling => &[
                20049, 21653, 23385, 25256, 27276, 29459, 31815, 34360, 37109, 40078, 43284, 46747,
                50487,
            ],
            // Nitsa_Ultraskill_Ex_Hun_Coef
            Self::UltimateHun => &[
                27750, 29970, 32368, 34957, 37754, 40774, 44036, 47559, 51363, 55472, 59910, 64703,
                69879,
            ],
            // Nitsa_Star3_DamageUP_Qiantai
            Self::A3Checkmate => &[
                10723, 11581, 12507, 13508, 14589, 15756, 17016, 18377, 19848, 21435, 23150, 25002,
                27002,
            ],
            // Nitsa_Star3_DamageUP
            Self::A3FracturedPsyche => &[
                15711, 16968, 18325, 19791, 21375, 23085, 24931, 26926, 29080, 31406, 33919, 36632,
                39563,
            ],
            // Nitsa_star3_Onlyone_Qiantai
            Self::A3SingleTarget => &[
                11580, 12506, 13507, 14587, 15754, 17015, 18376, 19846, 21434, 23148, 25000, 27000,
                29160,
            ],
            // Nitsa_Star3EX_DamageUp
            Self::ResonanceUltimate => &[
                1360, 1469, 1586, 1713, 1850, 1998, 2158, 2331, 2517, 2719, 2936, 3171, 3425,
            ],
            // Nitsa_Star3EX_DamageUp_1
            Self::ResonanceUltimateFinal => &[
                8172, 8826, 9532, 10294, 11118, 12007, 12968, 14005, 15126, 16336, 17643, 19054,
                20578,
            ],
            // Nitsa_Star3_Ex_Coef_Qiantai
            Self::ResonanceUltimateXingling => &[
                8020, 8661, 9354, 10102, 10910, 11784, 12726, 13744, 14844, 16031, 17314, 18699,
                20195,
            ],
            // Nitsa_Star3_Ex_Coef
            Self::ResonanceUltimateHun => &[
                11100, 11988, 12947, 13983, 15101, 16310, 17614, 19023, 20545, 22189, 23964, 25881,
                27952,
            ],
        };
        match level {
            1..=13 => Ok(values[level as usize - 1]),
            _ => Err(format!("invalid Nitsa talent level {level} for {self:?}")),
        }
    }
}

pub(super) fn cycle_milli(id: &str) -> Option<u64> {
    Some(match id {
        "GE_Player_Nitsa_Melee1_1_Damage" => 1030,
        "GE_Player_Nitsa_Melee1_2_Damage" => 2616,
        "GE_Player_Nitsa_Melee2_1_Damage" => 1633,
        "GE_Player_Nitsa_Melee2_2_Damage" => 3755,
        "GE_Player_Nitsa_Melee3_1_Damage" => 1428,
        "GE_Player_Nitsa_Melee3_2_Damage" => 1658,
        "GE_Player_Nitsa_Melee3_3_Damage" => 1658,
        "GE_Player_Nitsa_Melee4_1_Damage" => 1123,
        "GE_Player_Nitsa_Melee4_2_Damage" => 2851,
        "GE_Player_Nitsa_Melee4_3_Damage" => 891,
        "GE_Player_Nitsa_Melee4_4_Damage" => 891,
        "GE_Player_Nitsa_Melee5_1_Damage" => 2663,
        "GE_Player_Nitsa_Melee5_2_Damage" => 10357,
        "GE_Player_Nitsa_AirAttack_Damage" => 2400,
        "GE_Player_Nitsa_QTE_Damage" => 0,
        "GE_Player_Nitsa_Skill1_1_Damage" => 2080,
        "GE_Player_Nitsa_Skill1_2_Damage" => 1747,
        "GE_Player_Nitsa_Skill1_3_Damage" => 2163,
        "GE_Player_Nitsa_Skill1_4_Damage" => 4410,
        "GE_Player_Nitsa_Sup_Skill_2_Damage" => 2500,
        "GE_Player_Nitsa_Sup_Skill_3_Damage" => 11000,
        "GE_Player_Nitsa_Sup_Skill1_1_Damage" => 1039,
        "GE_Player_Nitsa_Sup_Skill1_2_Damage" => 5821,
        "GE_Player_Nitsa_Sup_Skill2_1_Damage" => 2060,
        "GE_Player_Nitsa_Sup_Skill3_2_Damage" => 12800,
        "GE_Player_Nitsa_SuperSkill_End_1_Damage" => 2695,
        "GE_Player_Nitsa_SuperSkill_End_2_Damage" => 1305,
        "GE_Player_Nitsa_SuperSkill_End_3_Damage" => 470,
        "GE_Player_Nitsa_SuperSkill_End_4_Damage" => 3149,
        "GE_Player_Nitsa_PerfectEvadeAttack_Damage" => 6600,
        "GE_Player_Nitsa_UltraSkill_Damage" => 0,
        "GE_Player_Nitsa_UltraSkill_Damage1" => 0,
        "GE_Player_Nitsa_Blur_1_Damage" => 0,
        "GE_Player_Nitsa_Level3_Qiantai_1_Damage" => 0,
        "GE_Player_Nitsa_Level3_Houtai_1_Damage" => 0,
        "GE_Player_Nitsa_SuperSkill_End_4_Damage_Ex" => 0,
        "GE_Player_Nitsa_UltraSkill_PsycheDamage" => 0,
        "GE_Player_Nitsa_UltraSkill_PsychicallyDamage" => 0,
        "GE_Player_Nitsa_Passive1_Damage" => 0,
        "GE_Player_Nitsa_Passive1_1_Damage" => 0,
        _ => return None,
    })
}

// DT_SkillDamageData stores a zero base for the packets supplied entirely
// by conditional curves. Static packet fields use millionths.
pub(super) const PACKETS: &[Packet] = &[
    Packet {
        native_id: "GE_Player_Nitsa_Melee1_1_Damage",
        ability_id: "GA_Nitsa_Melee",
        damage_type: DamageType::Psyche,
        source_category: SourceCategory::A,
        atk: &[
            273000, 295000, 318000, 344000, 371000, 401000, 433000, 468000, 505000, 546000, 589000,
            637000, 687000,
        ],
        def: &[],
        hp: &[],
        charge: 928000,
        unbalance: 127000,
        fixed_crit: 0,
    },
    Packet {
        native_id: "GE_Player_Nitsa_Melee1_2_Damage",
        ability_id: "GA_Nitsa_Melee",
        damage_type: DamageType::Psyche,
        source_category: SourceCategory::A,
        atk: &[
            693000, 748000, 808000, 873000, 943000, 1018000, 1100000, 1188000, 1283000, 1385000,
            1496000, 1616000, 1745000,
        ],
        def: &[],
        hp: &[],
        charge: 2356000,
        unbalance: 321000,
        fixed_crit: 0,
    },
    Packet {
        native_id: "GE_Player_Nitsa_Melee2_1_Damage",
        ability_id: "GA_Nitsa_Melee",
        damage_type: DamageType::Psyche,
        source_category: SourceCategory::A,
        atk: &[
            433000, 468000, 505000, 545000, 589000, 636000, 687000, 742000, 801000, 866000, 935000,
            1010000, 1090000,
        ],
        def: &[],
        hp: &[],
        charge: 1470000,
        unbalance: 201000,
        fixed_crit: 0,
    },
    Packet {
        native_id: "GE_Player_Nitsa_Melee2_2_Damage",
        ability_id: "GA_Nitsa_Melee",
        damage_type: DamageType::Psyche,
        source_category: SourceCategory::A,
        atk: &[
            996000, 1076000, 1162000, 1255000, 1355000, 1463000, 1581000, 1707000, 1844000,
            1991000, 2150000, 2322000, 2508000,
        ],
        def: &[],
        hp: &[],
        charge: 3382000,
        unbalance: 461000,
        fixed_crit: 0,
    },
    Packet {
        native_id: "GE_Player_Nitsa_Melee3_1_Damage",
        ability_id: "GA_Nitsa_Melee",
        damage_type: DamageType::Psyche,
        source_category: SourceCategory::A,
        atk: &[
            379000, 409000, 442000, 477000, 516000, 557000, 601000, 650000, 702000, 758000, 818000,
            884000, 954000,
        ],
        def: &[],
        hp: &[],
        charge: 1286000,
        unbalance: 175000,
        fixed_crit: 0,
    },
    Packet {
        native_id: "GE_Player_Nitsa_Melee3_2_Damage",
        ability_id: "GA_Nitsa_Melee",
        damage_type: DamageType::Psychically,
        source_category: SourceCategory::A,
        atk: &[
            165000, 178000, 192000, 208000, 224000, 242000, 262000, 283000, 305000, 330000, 356000,
            385000, 415000,
        ],
        def: &[],
        hp: &[],
        charge: 1499000,
        unbalance: 199000,
        fixed_crit: 0,
    },
    Packet {
        native_id: "GE_Player_Nitsa_Melee3_3_Damage",
        ability_id: "GA_Nitsa_Melee",
        damage_type: DamageType::Psychically,
        source_category: SourceCategory::A,
        atk: &[
            165000, 178000, 192000, 208000, 224000, 242000, 262000, 283000, 305000, 330000, 356000,
            385000, 415000,
        ],
        def: &[],
        hp: &[],
        charge: 1499000,
        unbalance: 199000,
        fixed_crit: 0,
    },
    Packet {
        native_id: "GE_Player_Nitsa_Melee4_1_Damage",
        ability_id: "GA_Nitsa_Melee",
        damage_type: DamageType::Psyche,
        source_category: SourceCategory::A,
        atk: &[
            298000, 322000, 348000, 375000, 405000, 438000, 473000, 511000, 552000, 596000, 643000,
            695000, 750000,
        ],
        def: &[],
        hp: &[],
        charge: 1011000,
        unbalance: 138000,
        fixed_crit: 0,
    },
    Packet {
        native_id: "GE_Player_Nitsa_Melee4_2_Damage",
        ability_id: "GA_Nitsa_Melee",
        damage_type: DamageType::Psyche,
        source_category: SourceCategory::A,
        atk: &[
            756000, 816000, 882000, 952000, 1029000, 1111000, 1200000, 1296000, 1399000, 1511000,
            1632000, 1763000, 1904000,
        ],
        def: &[],
        hp: &[],
        charge: 2568000,
        unbalance: 350000,
        fixed_crit: 0,
    },
    Packet {
        native_id: "GE_Player_Nitsa_Melee4_3_Damage",
        ability_id: "GA_Nitsa_Melee",
        damage_type: DamageType::Psychically,
        source_category: SourceCategory::A,
        atk: &[
            89000, 96000, 104000, 112000, 121000, 131000, 141000, 153000, 165000, 178000, 192000,
            208000, 224000,
        ],
        def: &[],
        hp: &[],
        charge: 805000,
        unbalance: 107000,
        fixed_crit: 0,
    },
    Packet {
        native_id: "GE_Player_Nitsa_Melee4_4_Damage",
        ability_id: "GA_Nitsa_Melee",
        damage_type: DamageType::Psychically,
        source_category: SourceCategory::A,
        atk: &[
            89000, 96000, 104000, 112000, 121000, 131000, 141000, 153000, 165000, 178000, 192000,
            208000, 224000,
        ],
        def: &[],
        hp: &[],
        charge: 805000,
        unbalance: 107000,
        fixed_crit: 0,
    },
    Packet {
        native_id: "GE_Player_Nitsa_Melee5_1_Damage",
        ability_id: "GA_Nitsa_Melee",
        damage_type: DamageType::Psyche,
        source_category: SourceCategory::A,
        atk: &[
            706000, 762000, 823000, 889000, 961000, 1037000, 1120000, 1210000, 1307000, 1411000,
            1524000, 1646000, 1778000,
        ],
        def: &[],
        hp: &[],
        charge: 2398000,
        unbalance: 327000,
        fixed_crit: 0,
    },
    Packet {
        native_id: "GE_Player_Nitsa_Melee5_2_Damage",
        ability_id: "GA_Nitsa_Melee",
        damage_type: DamageType::Psychically,
        source_category: SourceCategory::A,
        atk: &[
            1029000, 1111000, 1200000, 1296000, 1400000, 1512000, 1633000, 1764000, 1905000,
            2057000, 2222000, 2399000, 2591000,
        ],
        def: &[],
        hp: &[],
        charge: 9361000,
        unbalance: 1245000,
        fixed_crit: 0,
    },
    Packet {
        native_id: "GE_Player_Nitsa_AirAttack_Damage",
        ability_id: "GA_Nitsa_Melee",
        damage_type: DamageType::Psyche,
        source_category: SourceCategory::X,
        atk: &[
            290000, 313000, 338000, 365000, 395000, 426000, 460000, 497000, 537000, 580000, 626000,
            676000, 730000,
        ],
        def: &[],
        hp: &[],
        charge: 1500000,
        unbalance: 300000,
        fixed_crit: 0,
    },
    Packet {
        native_id: "GE_Player_Nitsa_QTE_Damage",
        ability_id: "GA_Nitsa_QTE",
        damage_type: DamageType::Psyche,
        source_category: SourceCategory::H,
        atk: &[
            2000000, 2160000, 2333000, 2519000, 2721000, 2939000, 3174000, 3428000, 3702000,
            3998000, 4318000, 4663000, 5036000,
        ],
        def: &[],
        hp: &[],
        charge: 10900000,
        unbalance: 2500000,
        fixed_crit: 0,
    },
    Packet {
        native_id: "GE_Player_Nitsa_Skill1_1_Damage",
        ability_id: "GA_Nitsa_Skill",
        damage_type: DamageType::Psyche,
        source_category: SourceCategory::E,
        atk: &[
            599000, 647000, 699000, 755000, 815000, 880000, 951000, 1027000, 1109000, 1197000,
            1293000, 1397000, 1508000,
        ],
        def: &[],
        hp: &[],
        charge: 1880000,
        unbalance: 260000,
        fixed_crit: 0,
    },
    Packet {
        native_id: "GE_Player_Nitsa_Skill1_2_Damage",
        ability_id: "GA_Nitsa_Skill",
        damage_type: DamageType::Psyche,
        source_category: SourceCategory::E,
        atk: &[
            503000, 543000, 587000, 634000, 684000, 739000, 798000, 862000, 931000, 1005000,
            1086000, 1173000, 1267000,
        ],
        def: &[],
        hp: &[],
        charge: 1579000,
        unbalance: 218000,
        fixed_crit: 0,
    },
    Packet {
        native_id: "GE_Player_Nitsa_Skill1_3_Damage",
        ability_id: "GA_Nitsa_Skill",
        damage_type: DamageType::Psyche,
        source_category: SourceCategory::E,
        atk: &[
            623000, 673000, 727000, 785000, 848000, 915000, 989000, 1068000, 1153000, 1245000,
            1345000, 1453000, 1569000,
        ],
        def: &[],
        hp: &[],
        charge: 1955000,
        unbalance: 270000,
        fixed_crit: 0,
    },
    Packet {
        native_id: "GE_Player_Nitsa_Skill1_4_Damage",
        ability_id: "GA_Nitsa_Skill",
        damage_type: DamageType::Psyche,
        source_category: SourceCategory::E,
        atk: &[
            1271000, 1373000, 1482000, 1601000, 1729000, 1868000, 2017000, 2178000, 2353000,
            2541000, 2744000, 2964000, 3201000,
        ],
        def: &[],
        hp: &[],
        charge: 3986000,
        unbalance: 551000,
        fixed_crit: 0,
    },
    Packet {
        native_id: "GE_Player_Nitsa_Sup_Skill_2_Damage",
        ability_id: "GA_Nitsa_Super_Skill_Into",
        damage_type: DamageType::Psyche,
        source_category: SourceCategory::E,
        atk: &[
            489000, 528000, 570000, 616000, 665000, 719000, 776000, 838000, 905000, 978000,
            1056000, 1140000, 1231000,
        ],
        def: &[],
        hp: &[],
        charge: 2250000,
        unbalance: 300000,
        fixed_crit: 0,
    },
    Packet {
        native_id: "GE_Player_Nitsa_Sup_Skill_3_Damage",
        ability_id: "GA_Nitsa_Super_Skill_Into",
        damage_type: DamageType::Psychically,
        source_category: SourceCategory::E,
        atk: &[
            850000, 918000, 991000, 1071000, 1156000, 1249000, 1349000, 1457000, 1573000, 1699000,
            1835000, 1982000, 2140000,
        ],
        def: &[],
        hp: &[],
        charge: 9900000,
        unbalance: 1300000,
        fixed_crit: 0,
    },
    Packet {
        native_id: "GE_Player_Nitsa_Sup_Skill1_1_Damage",
        ability_id: "GA_Nitsa_Super_Skill",
        damage_type: DamageType::Psyche,
        source_category: SourceCategory::E,
        atk: &[
            475000, 513000, 554000, 598000, 646000, 698000, 754000, 814000, 879000, 950000,
            1025000, 1108000, 1196000,
        ],
        def: &[],
        hp: &[],
        charge: 934000,
        unbalance: 132000,
        fixed_crit: 0,
    },
    Packet {
        native_id: "GE_Player_Nitsa_Sup_Skill1_2_Damage",
        ability_id: "GA_Nitsa_Super_Skill",
        damage_type: DamageType::Psyche,
        source_category: SourceCategory::E,
        atk: &[
            2658000, 2871000, 3100000, 3348000, 3616000, 3905000, 4218000, 4555000, 4920000,
            5313000, 5738000, 6197000, 6693000,
        ],
        def: &[],
        hp: &[],
        charge: 5232000,
        unbalance: 737000,
        fixed_crit: 0,
    },
    Packet {
        native_id: "GE_Player_Nitsa_Sup_Skill2_1_Damage",
        ability_id: "GA_Nitsa_Super_Skill",
        damage_type: DamageType::Psyche,
        source_category: SourceCategory::E,
        atk: &[
            847000, 915000, 988000, 1067000, 1152000, 1245000, 1344000, 1452000, 1568000, 1693000,
            1829000, 1975000, 2133000,
        ],
        def: &[],
        hp: &[],
        charge: 1840000,
        unbalance: 240000,
        fixed_crit: 0,
    },
    Packet {
        native_id: "GE_Player_Nitsa_Sup_Skill3_2_Damage",
        ability_id: "GA_Nitsa_Super_Skill",
        damage_type: DamageType::Psychically,
        source_category: SourceCategory::E,
        atk: &[
            4233000, 4572000, 4937000, 5332000, 5759000, 6220000, 6717000, 7255000, 7835000,
            8462000, 9139000, 9870000, 10659000,
        ],
        def: &[],
        hp: &[],
        charge: 11500000,
        unbalance: 1500000,
        fixed_crit: 0,
    },
    Packet {
        native_id: "GE_Player_Nitsa_SuperSkill_End_1_Damage",
        ability_id: "GA_Nitsa_Skill",
        damage_type: DamageType::Psyche,
        source_category: SourceCategory::E,
        atk: &[
            566000, 611000, 660000, 713000, 770000, 832000, 898000, 970000, 1048000, 1131000,
            1222000, 1320000, 1425000,
        ],
        def: &[],
        hp: &[],
        charge: 1617000,
        unbalance: 674000,
        fixed_crit: 0,
    },
    Packet {
        native_id: "GE_Player_Nitsa_SuperSkill_End_2_Damage",
        ability_id: "GA_Nitsa_Skill",
        damage_type: DamageType::Psyche,
        source_category: SourceCategory::E,
        atk: &[
            274000, 296000, 320000, 345000, 373000, 403000, 435000, 470000, 507000, 548000, 592000,
            639000, 690000,
        ],
        def: &[],
        hp: &[],
        charge: 783000,
        unbalance: 326000,
        fixed_crit: 0,
    },
    Packet {
        native_id: "GE_Player_Nitsa_SuperSkill_End_3_Damage",
        ability_id: "GA_Nitsa_Skill",
        damage_type: DamageType::Psychically,
        source_category: SourceCategory::E,
        atk: &[
            45000, 49000, 52000, 57000, 61000, 66000, 71000, 77000, 83000, 90000, 97000, 105000,
            113000,
        ],
        def: &[],
        hp: &[],
        charge: 282000,
        unbalance: 111000,
        fixed_crit: 0,
    },
    Packet {
        native_id: "GE_Player_Nitsa_SuperSkill_End_4_Damage",
        ability_id: "GA_Nitsa_Skill",
        damage_type: DamageType::Psychically,
        source_category: SourceCategory::E,
        atk: &[
            301000, 325000, 351000, 379000, 410000, 442000, 478000, 516000, 557000, 602000, 650000,
            702000, 758000,
        ],
        def: &[],
        hp: &[],
        charge: 1889000,
        unbalance: 744000,
        fixed_crit: 0,
    },
    Packet {
        native_id: "GE_Player_Nitsa_PerfectEvadeAttack_Damage",
        ability_id: "GA_Nitsa_Evade",
        damage_type: DamageType::Psyche,
        source_category: SourceCategory::Z,
        atk: &[
            1778000, 1920000, 2074000, 2240000, 2419000, 2612000, 2821000, 3047000, 3291000,
            3554000, 3839000, 4146000, 4477000,
        ],
        def: &[],
        hp: &[],
        charge: 4000000,
        unbalance: 2500000,
        fixed_crit: 0,
    },
    Packet {
        native_id: "GE_Player_Nitsa_UltraSkill_Damage",
        ability_id: "GA_Nitsa_UltraSkill",
        damage_type: DamageType::Psyche,
        source_category: SourceCategory::Q,
        atk: &[
            340000, 367000, 397000, 428000, 463000, 500000, 540000, 583000, 629000, 680000, 734000,
            793000, 856000,
        ],
        def: &[],
        hp: &[],
        charge: 0,
        unbalance: 208000,
        fixed_crit: 0,
    },
    Packet {
        native_id: "GE_Player_Nitsa_UltraSkill_Damage1",
        ability_id: "GA_Nitsa_UltraSkill",
        damage_type: DamageType::Psyche,
        source_category: SourceCategory::Q,
        atk: &[
            2043000, 2206000, 2383000, 2574000, 2779000, 3002000, 3242000, 3501000, 3781000,
            4084000, 4411000, 4764000, 5145000,
        ],
        def: &[],
        hp: &[],
        charge: 0,
        unbalance: 1250000,
        fixed_crit: 0,
    },
    Packet {
        native_id: "GE_Player_Nitsa_Blur_1_Damage",
        ability_id: "GA_Nitsa_Skill",
        damage_type: DamageType::Psyche,
        source_category: SourceCategory::E,
        atk: &[
            3142000, 3393000, 3665000, 3958000, 4275000, 4617000, 4986000, 5385000, 5816000,
            6281000, 6783000, 7326000, 7912000,
        ],
        def: &[],
        hp: &[],
        charge: 0,
        unbalance: 0,
        fixed_crit: 0,
    },
    Packet {
        native_id: "GE_Player_Nitsa_Level3_Qiantai_1_Damage",
        ability_id: "GA_Nitsa_Skill",
        damage_type: DamageType::Psychically,
        source_category: SourceCategory::E,
        atk: &[0; 13],
        def: &[],
        hp: &[],
        charge: 0,
        unbalance: 0,
        fixed_crit: 0,
    },
    Packet {
        native_id: "GE_Player_Nitsa_Level3_Houtai_1_Damage",
        ability_id: "GA_Nitsa_Skill",
        damage_type: DamageType::Psyche,
        source_category: SourceCategory::E,
        atk: &[
            1697000, 1833000, 1979000, 2138000, 2309000, 2493000, 2693000, 2908000, 3141000,
            3392000, 3664000, 3957000, 4273000,
        ],
        def: &[],
        hp: &[],
        charge: 0,
        unbalance: 0,
        fixed_crit: 0,
    },
    Packet {
        native_id: "GE_Player_Nitsa_SuperSkill_End_4_Damage_Ex",
        ability_id: "GA_Nitsa_Skill",
        damage_type: DamageType::Psychically,
        source_category: SourceCategory::E,
        atk: &[0; 13],
        def: &[],
        hp: &[],
        charge: 0,
        unbalance: 0,
        fixed_crit: 0,
    },
    Packet {
        native_id: "GE_Player_Nitsa_UltraSkill_PsycheDamage",
        ability_id: "GA_Nitsa_UltraSkill",
        damage_type: DamageType::Psyche,
        source_category: SourceCategory::Q,
        atk: &[0; 13],
        def: &[],
        hp: &[],
        charge: 0,
        unbalance: 833000,
        fixed_crit: 0,
    },
    Packet {
        native_id: "GE_Player_Nitsa_UltraSkill_PsychicallyDamage",
        ability_id: "GA_Nitsa_UltraSkill",
        damage_type: DamageType::Psychically,
        source_category: SourceCategory::Q,
        atk: &[0; 13],
        def: &[],
        hp: &[],
        charge: 0,
        unbalance: 833000,
        fixed_crit: 0,
    },
    Packet {
        native_id: "GE_Player_Nitsa_Passive1_Damage",
        ability_id: "None",
        damage_type: DamageType::Psychically,
        source_category: SourceCategory::E,
        atk: &[6000000; 13],
        def: &[],
        hp: &[],
        charge: 0,
        unbalance: 0,
        fixed_crit: 0,
    },
    Packet {
        native_id: "GE_Player_Nitsa_Passive1_1_Damage",
        ability_id: "None",
        damage_type: DamageType::Psychically,
        source_category: SourceCategory::E,
        atk: &[6000000; 13],
        def: &[],
        hp: &[],
        charge: 0,
        unbalance: 0,
        fixed_crit: 0,
    },
];

#[cfg(test)]
mod tests {
    use super::Curve;
    use crate::{damage_values, native_action_metadata, native_damage};
    use serde_json::json;
    use std::collections::BTreeMap;

    #[test]
    fn modifiers_preserve_individually_rounded_coordinates() {
        // A3 and resonance additions use separate curves, including where
        // scaling a rounded base coefficient would lose one basis point.
        assert_eq!(Curve::Checkmate.basis_points(1), Ok(21445));
        assert_eq!(Curve::A3Checkmate.basis_points(1), Ok(10723));
        assert_eq!(Curve::A3SingleTarget.basis_points(1), Ok(11580));
        assert_eq!(Curve::A3FracturedPsyche.basis_points(10), Ok(31406));
        assert_eq!(Curve::UltimateHun.basis_points(11), Ok(59910));
        assert_eq!(Curve::ResonanceUltimateHun.basis_points(11), Ok(23964));
        assert_eq!(Curve::UltimateXingling.basis_points(11), Ok(43284));
        assert_eq!(Curve::ResonanceUltimateXingling.basis_points(11), Ok(17314));
        assert_eq!(Curve::ResonanceUltimate.basis_points(11), Ok(2936));
        assert_eq!(Curve::ResonanceUltimateFinal.basis_points(11), Ok(17643));
        assert!(Curve::Checkmate.basis_points(0).is_err());
        assert_eq!(Curve::Checkmate.basis_points(13), Ok(54002));
        assert!(Curve::Checkmate.basis_points(14).is_err());
    }

    #[test]
    fn replacement_skills_share_purchase_index_but_keep_their_own_packets() {
        let tables = BTreeMap::new();
        for (ability, packet, rate) in [
            (
                "GA_Nitsa_Super_Skill_Into",
                "GE_Player_Nitsa_Sup_Skill_3_Damage",
                1.699,
            ),
            (
                "GA_Nitsa_Super_Skill",
                "GE_Player_Nitsa_Sup_Skill3_2_Damage",
                8.462,
            ),
        ] {
            let metadata = native_action_metadata::resolve_ability(
                "ntesim-current",
                &tables,
                "character:1078",
                ability,
            )
            .unwrap();
            assert_eq!(metadata.native_ability_index, Some(2));
            assert_eq!(
                metadata.gameplay_tag_names[0].value.as_deref(),
                Some("Ability.Skill")
            );
            let row = native_damage::lookup(&tables, packet).unwrap().1;
            assert_eq!(row["GAName"], ability);
            assert_eq!(row["AtkRateBaseArray"][9], json!(rate));
            assert_eq!(
                row["DamageTypeEX"],
                "EExecutionDamageTypeEX::DAMAGE_TYPE_PSYCHICALLY"
            );
        }
    }

    #[test]
    fn riposte_and_checkmate_keep_native_child_bindings() {
        let tables = BTreeMap::new();
        for (ability, packet, child) in [
            (
                "GA_Nitsa_PerfectEvade",
                "GE_Player_Nitsa_PerfectEvadeAttack_Damage",
                "GA_Nitsa_Evade",
            ),
            (
                "GA_Nitsa_Melee",
                "GE_Player_Nitsa_SuperSkill_End_4_Damage",
                "GA_Nitsa_Skill",
            ),
        ] {
            let request = damage_values::Request {
                schema_version: 1,
                content_id: "ntesim-current".into(),
                character_id: "character:1078".into(),
                ability_id: ability.into(),
                effect_ids: vec![packet.into()],
                array_index: 0,
            };
            assert!(damage_values::compile(&tables, &request).is_err());
            let report = damage_values::compile_owner_packet(&tables, &request, child).unwrap();
            assert_eq!(
                report["configured_action_pointer"],
                "/rows/1078/CharacterAbilityList/0"
            );
            assert_eq!(report["ability_id"], ability);
        }
    }
}
