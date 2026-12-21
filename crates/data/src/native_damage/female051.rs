//! Armed female Zero. Distinct native identities even for shared coefficients.
use super::{DamageType, Packet, SourceCategory, female046};

pub(super) fn cycle_milli(id: &str) -> Option<u64> {
    Some(match id {
        "GE_Player_Female051_Melee1_Damage" => 1604,
        "GE_Player_Female051_Melee2_Damage" => 1868,
        "GE_Player_Female051_Melee3_Damage" => 1401,
        "GE_Player_Female051_Melee4_Damage" => 1192,
        "GE_Player_Female051_Melee5_Damage" => 1470,
        "GE_Player_Female051_Melee6_Damage" => 2714,
        "GE_Player_Female051_Melee7_Damage" => 3298,
        "GE_Player_Female051_Melee8_Damage" => 3265,
        "GE_Player_Female051_Melee9_Damage" => 5787,
        "GE_Player_Female051_AirAttack_Damage" => 5400,
        "GE_Player_Female051_PerfectEvadeAttack_Damage" => 6300,
        _ => return None,
    })
}

pub(super) const PACKETS: &[Packet] = &[
    Packet {
        native_id: "GE_Player_Female051_QTE1_Damage",
        ability_id: "GA_Female051_QTE",
        damage_type: DamageType::Cosmos,
        source_category: SourceCategory::H,
        atk: &[
            837000, 904000, 976000, 1054000, 1139000, 1230000, 1328000, 1434000, 1549000, 1673000,
            1807000, 1952000, 2108000,
        ],
        def: &[],
        hp: &[],
        charge: 2970000,
        unbalance: 1046000,
        fixed_crit: 0,
    },
    Packet {
        native_id: "GE_Player_Female051_QTE2_Damage",
        ability_id: "GA_Female051_QTE",
        damage_type: DamageType::Cosmos,
        source_category: SourceCategory::H,
        atk: &[
            1163000, 1256000, 1357000, 1465000, 1582000, 1709000, 1846000, 1993000, 2153000,
            2325000, 2511000, 2712000, 2929000,
        ],
        def: &[],
        hp: &[],
        charge: 4130000,
        unbalance: 1454000,
        fixed_crit: 0,
    },
    Packet {
        native_id: "GE_Player_Female051_Melee1_Damage",
        ability_id: "GA_Female051_Melee",
        damage_type: DamageType::Cosmos,
        source_category: SourceCategory::A,
        atk: &[
            192000, 207000, 224000, 242000, 261000, 282000, 305000, 329000, 355000, 384000, 415000,
            448000, 483000,
        ],
        def: &[],
        hp: &[],
        charge: 963000,
        unbalance: 194000,
        fixed_crit: 0,
    },
    Packet {
        native_id: "GE_Player_Female051_Melee2_Damage",
        ability_id: "GA_Female051_Melee",
        damage_type: DamageType::Cosmos,
        source_category: SourceCategory::A,
        atk: &[
            224000, 242000, 261000, 282000, 305000, 329000, 355000, 384000, 415000, 448000, 484000,
            522000, 564000,
        ],
        def: &[],
        hp: &[],
        charge: 1121000,
        unbalance: 226000,
        fixed_crit: 0,
    },
    Packet {
        native_id: "GE_Player_Female051_Melee3_Damage",
        ability_id: "GA_Female051_Melee",
        damage_type: DamageType::Cosmos,
        source_category: SourceCategory::A,
        atk: &[
            168000, 181000, 196000, 212000, 229000, 247000, 267000, 288000, 311000, 336000, 363000,
            392000, 423000,
        ],
        def: &[],
        hp: &[],
        charge: 841000,
        unbalance: 169000,
        fixed_crit: 0,
    },
    Packet {
        native_id: "GE_Player_Female051_Melee4_Damage",
        ability_id: "GA_Female051_Melee",
        damage_type: DamageType::Cosmos,
        source_category: SourceCategory::A,
        atk: &[
            143000, 154000, 167000, 180000, 195000, 210000, 227000, 245000, 265000, 286000, 309000,
            333000, 360000,
        ],
        def: &[],
        hp: &[],
        charge: 715000,
        unbalance: 144000,
        fixed_crit: 0,
    },
    Packet {
        native_id: "GE_Player_Female051_Melee5_Damage",
        ability_id: "GA_Female051_Melee",
        damage_type: DamageType::Cosmos,
        source_category: SourceCategory::A,
        atk: &[
            176000, 190000, 205000, 222000, 239000, 259000, 279000, 302000, 326000, 352000, 380000,
            410000, 443000,
        ],
        def: &[],
        hp: &[],
        charge: 882000,
        unbalance: 178000,
        fixed_crit: 0,
    },
    Packet {
        native_id: "GE_Player_Female051_Melee6_Damage",
        ability_id: "GA_Female051_Melee",
        damage_type: DamageType::Cosmos,
        source_category: SourceCategory::A,
        atk: &[
            325000, 351000, 379000, 409000, 442000, 478000, 516000, 557000, 602000, 650000, 702000,
            758000, 818000,
        ],
        def: &[],
        hp: &[],
        charge: 1628000,
        unbalance: 328000,
        fixed_crit: 0,
    },
    Packet {
        native_id: "GE_Player_Female051_Melee7_Damage",
        ability_id: "GA_Female051_Melee",
        damage_type: DamageType::Cosmos,
        source_category: SourceCategory::A,
        atk: &[
            396000, 428000, 462000, 499000, 539000, 582000, 628000, 679000, 733000, 792000, 855000,
            923000, 997000,
        ],
        def: &[],
        hp: &[],
        charge: 1979000,
        unbalance: 399000,
        fixed_crit: 0,
    },
    Packet {
        native_id: "GE_Player_Female051_Melee8_Damage",
        ability_id: "GA_Female051_Melee",
        damage_type: DamageType::Cosmos,
        source_category: SourceCategory::A,
        atk: &[
            391000, 422000, 456000, 493000, 532000, 575000, 620000, 670000, 724000, 782000, 844000,
            912000, 985000,
        ],
        def: &[],
        hp: &[],
        charge: 1959000,
        unbalance: 394000,
        fixed_crit: 0,
    },
    Packet {
        native_id: "GE_Player_Female051_Melee9_Damage",
        ability_id: "GA_Female051_Melee",
        damage_type: DamageType::Cosmos,
        source_category: SourceCategory::A,
        atk: &[
            694000, 750000, 809000, 874000, 944000, 1020000, 1101000, 1189000, 1285000, 1387000,
            1498000, 1618000, 1748000,
        ],
        def: &[],
        hp: &[],
        charge: 3472000,
        unbalance: 699000,
        fixed_crit: 0,
    },
    Packet {
        native_id: "GE_Player_Female051_AirAttack_Damage",
        ability_id: "GA_Female051_Melee",
        ..female046::PLUNGE
    },
    Packet {
        native_id: "GE_Player_Female051_PerfectEvadeAttack_Damage",
        ability_id: "GA_Female051_ExtremEvadeAtk",
        ..female046::RIPOSTE
    },
    Packet {
        native_id: "GE_Player_Female051_Skill1_Damage",
        ability_id: "GA_Female051_Skill",
        ..female046::SKILL1
    },
    Packet {
        native_id: "GE_Player_Female051_Skill2_Damage",
        ability_id: "GA_Female051_Skill",
        ..female046::SKILL2
    },
    Packet {
        native_id: "GE_Player_Female051_Skill3_Damage",
        ability_id: "GA_Female051_Skill",
        ..female046::SKILL3
    },
    Packet {
        native_id: "GE_Player_Female051_Skill4_Damage",
        ability_id: "GA_Female051_Skill",
        ..female046::SKILL4
    },
    Packet {
        native_id: "GE_Player_Female051_Skill_Kill_Damage_lv1",
        ability_id: "GA_Female051_Skill",
        ..female046::SKILL_KILL_LV1
    },
    Packet {
        native_id: "GE_Player_Female051_Skill_Kill_Damage_lv2",
        ability_id: "GA_Female051_Skill",
        ..female046::SKILL_KILL_LV2
    },
    Packet {
        native_id: "GE_Player_Female051_UltraSkill1_Damage",
        ability_id: "GA_Female051_UltraSkill",
        ..female046::BURST1
    },
    Packet {
        native_id: "GE_Player_Female051_UltraSkill2_Damage",
        ability_id: "GA_Female051_UltraSkill",
        ..female046::BURST2
    },
    Packet {
        native_id: "GE_Player_Female051_UltraSkill3_Damage",
        ability_id: "GA_Female051_UltraSkill",
        ..female046::BURST3
    },
    Packet {
        native_id: "GE_Player_Female051_UltraSkill4_Damage",
        ability_id: "GA_Female051_UltraSkill",
        ..female046::BURST4
    },
];
