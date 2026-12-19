use super::*;
use crate::build::studio_projection::{BaseOverrides, Response, project as studio_project};

const fn r(numerator: u64, denominator: u64) -> Ratio {
    Ratio {
        numerator,
        denominator,
    }
}

enum Stat {
    Atk,
    Hp,
    Charge,
    Mental,
}

struct Case {
    set: &'static str,
    title: &'static str,
    pack: &'static str,
    attribute: &'static str,
    raw: f64,
    contribution: (&'static str, &'static str),
    native: [(&'static str, &'static str); 2],
    studio: [Ratio; 2],
    stat: Stat,
    buff: &'static str,
    description: &'static str,
}

// Independent frozen-card expectations. These are not read from the tables or
// recomputed with the production stat projection.
const CASES: &[Case] = &[
    Case {
        set: "set:Suit8",
        title: "Shadow Creed",
        pack: "Attack_2",
        attribute: "AtkUp",
        raw: 0.1,
        contribution: ("1", "10"),
        native: [("0", "1"), ("1", "10")],
        studio: [r(100, 1), r(110, 1)],
        stat: Stat::Atk,
        buff: "Buff_Equipment_Atk_4",
        description: "Increases wearer's ATK by 25% for 20s after casting a Skill",
    },
    Case {
        set: "set:Suit10",
        title: "Tiny Big Adventure",
        pack: "Mag_2",
        attribute: "HPMaxUp",
        raw: 0.1,
        contribution: ("1", "10"),
        native: [("0", "1"), ("1", "10")],
        studio: [r(1000, 1), r(1100, 1)],
        stat: Stat::Hp,
        buff: "Buff_Equipment_HPsuit_4",
        description: "Max HP by 4% when taking damage, up to 10 stacks. Each stack lasts 10s. \
                      Casting Ultimate instantly grants 10 stacks.",
    },
    Case {
        set: "set:Suit11",
        title: "Speedy Hedgehog",
        pack: "GetEfficiency_2",
        attribute: "ChargeGetEfficiencyBase",
        raw: 0.12,
        contribution: ("3", "25"),
        native: [("1", "1"), ("28", "25")],
        studio: [r(1, 1), r(28, 25)],
        stat: Stat::Charge,
        buff: "Buff_Equipment_GetEfficiency2_4",
        description: "Increases all allies' ATK by 15%",
    },
    Case {
        set: "set:Suit12",
        title: "Quiet Manor",
        pack: "Psychically_2",
        attribute: "DamageUpPsychicallyBase",
        raw: 0.1,
        contribution: ("1", "10"),
        native: [("0", "1"), ("1", "10")],
        studio: [r(0, 1), r(1, 10)],
        stat: Stat::Mental,
        buff: "Buff_Equipment_Psychically_4",
        description: "12% Mental DMG Bonus per Basic Attack, up to 3 stacks. Each stack lasts 6s.",
    },
];

impl Case {
    fn request(&self, count: u32) -> studio_projection::Request {
        let mut request = studio_request(self.set, count);
        match self.stat {
            Stat::Hp => {
                request.base_overrides = BaseOverrides {
                    hp: Some(1000),
                    ..Default::default()
                }
            }
            Stat::Charge => request.base_overrides = Default::default(),
            _ => {}
        }
        request
    }

    fn value(&self, report: &Response) -> Ratio {
        match self.stat {
            Stat::Atk => report.static_stats.atk,
            Stat::Hp => r(report.static_stats.hp, 1),
            Stat::Charge => report.charge_efficiency,
            Stat::Mental => report.static_stats.mental_damage_bonus,
        }
    }
}

#[test]
fn frozen_rows_bind_static_two_piece_and_dynamic_four_piece() {
    let sets = ntesim_data::set_definitions::transport();
    let packs = ntesim_data::set_modifiers::transport();
    for case in CASES {
        let row = &sets["rows"][case.set.strip_prefix("set:").unwrap()];
        assert_eq!(row["SuitTitle"]["LocalizedString"], case.title);
        let effects = row["SuitStructList"].as_array().unwrap();
        assert_eq!(effects.len(), 2, "{}", case.set);
        assert_eq!(effects[0]["SuitCondition"], 2);
        assert_eq!(effects[0]["SuitModifyPackID"], case.pack);
        assert!(effects[0]["SuitBuff"].is_null());
        if matches!(case.stat, Stat::Charge) {
            assert!(
                effects[0]["SuitBuffDescription"]["LocalizedString"]
                    .as_str()
                    .unwrap()
                    .contains("Charge Efficiency +12%")
            );
        }
        assert_eq!(effects[1]["SuitCondition"], 4);
        assert_eq!(effects[1]["SuitModifyPackID"], "None");
        assert!(
            effects[1]["SuitBuff"]["ObjectPath"]
                .as_str()
                .unwrap()
                .contains(case.buff)
        );
        assert!(
            effects[1]["SuitBuffDescription"]["LocalizedString"]
                .as_str()
                .unwrap()
                .contains(case.description)
        );
        let pack = &packs["rows"][case.pack];
        assert!(pack["ConditionArray"].as_array().unwrap().is_empty());
        let modifiers = pack["ModifyData"].as_array().unwrap();
        assert_eq!(modifiers.len(), 1);
        assert_eq!(
            modifiers[0]["ModifierOp"],
            "EModifyModOp::MODIFY_MODOP_ADDITIVE"
        );
        assert_eq!(modifiers[0]["PropName"], case.attribute);
        assert_eq!(modifiers[0]["PropValue"], json!(case.raw));
    }
}

#[test]
fn native_two_piece_attributes_observe_every_piece_threshold() {
    let tables = ntesim_data::stat_projection::frozen_tables();
    for case in CASES {
        for count in 0..=4 {
            let report =
                ntesim_data::stat_projection::compile(tables, &native_request(case.set, count))
                    .unwrap();
            let (n, d) = case.native[usize::from(count >= 2)];
            assert_eq!(
                report["attributes"][case.attribute],
                make_receipt(n, d),
                "{} count {count}",
                case.set
            );
        }
    }
}

#[test]
fn studio_two_piece_stats_keep_native_evidence_at_every_threshold() {
    let tables = ntesim_data::stat_projection::frozen_tables();
    for case in CASES {
        for count in 0..=4 {
            let report = studio_project(tables, &case.request(count)).unwrap();
            // ATK 100 -> 110; HP 1000 -> 1100; charge 1 + 3/25;
            // Mental is an additive 1/10 zone, not the Psyche element.
            assert_eq!(
                case.value(&report),
                case.studio[usize::from(count >= 2)],
                "{} count {count}",
                case.set
            );
            assert!(!report.unmodeled_attributes.contains_key(case.attribute));
            let evidence = report.evidence.as_array().unwrap().iter().any(|entry| {
                entry["source_id"] == ntesim_data::set_modifiers::SOURCE_ID
                    && entry["row"] == case.pack
            });
            assert_eq!(evidence, count >= 2, "{} count {count}", case.set);
        }
    }
}

#[test]
fn native_builds_keep_exact_two_piece_contributions() {
    let tables = ntesim_data::skill_levels::frozen::overlay_tables();
    for case in CASES {
        let (n, d) = case.contribution;
        let report = assert_two_piece_pack(
            &tables,
            case.set,
            case.pack,
            case.attribute,
            make_receipt(n, d),
        );
        if matches!(case.stat, Stat::Charge) {
            assert_eq!(
                report["known_attributes"][case.attribute]["receipt"],
                make_receipt("28", "25")
            );
        }
    }
    // The HP four-piece proc consumes these frozen single-coordinate curves.
    let native = ntesim_data::set_passive_values::hp_suit(&tables).unwrap();
    assert_eq!(
        native["parameters"]["Hpsuit_4_HpMaxUp"]["selected"],
        make_receipt("1", "25")
    );
    assert_eq!(
        native["parameters"]["Hpsuit_4_CD"]["selected"],
        make_receipt("10", "1")
    );
}

#[test]
fn native_builds_keep_four_piece_buff_identity_and_description() {
    for case in CASES {
        assert_dynamic_four_piece(case.set, case.buff, case.description);
    }
}

#[test]
fn bonuses_sum_in_one_zone_instead_of_multiplying() {
    let tables = ntesim_data::stat_projection::frozen_tables();
    // Independent oracles: ATK 100*(1+.2+.1)=130, not 132;
    // HP 1000*(1+.25+.1)=1350, not 1375; charge 1+.1+.12=61/50,
    // not 154/125; Mental .25+.1=7/20, not a multiplicative 1.375.
    for (case, stat, added, below, combined, native_added, native_combined) in [
        (
            &CASES[0],
            "atk_percent",
            r(1, 5),
            r(120, 1),
            r(130, 1),
            ("1", "5"),
            ("3", "10"),
        ),
        (
            &CASES[1],
            "hp_percent",
            r(1, 4),
            r(1250, 1),
            r(1350, 1),
            ("1", "5"),
            ("3", "10"),
        ),
        (
            &CASES[2],
            "charge_efficiency",
            r(1, 10),
            r(11, 10),
            r(61, 50),
            ("1", "10"),
            ("61", "50"),
        ),
        (
            &CASES[3],
            "mental_damage_bonus",
            r(1, 4),
            r(1, 4),
            r(7, 20),
            ("1", "4"),
            ("7", "20"),
        ),
    ] {
        let mut request = case.request(2);
        request.additive_stats.insert(stat.into(), added);
        let report = studio_project(tables, &request).unwrap();
        assert_eq!(case.value(&report), combined, "{}", case.set);
        if matches!(case.stat, Stat::Charge) {
            assert_ne!(case.value(&report), r(154, 125));
        }
        request.set_count = 1;
        assert_eq!(
            case.value(&studio_project(tables, &request).unwrap()),
            below,
            "{}",
            case.set
        );
        let native = ntesim_data::stat_projection::compile(
            tables,
            &ntesim_data::stat_projection::Request {
                additive_attributes: BTreeMap::from([(
                    case.attribute.into(),
                    make_receipt(native_added.0, native_added.1),
                )]),
                ..native_request(case.set, 2)
            },
        )
        .unwrap();
        assert_eq!(
            native["attributes"][case.attribute],
            make_receipt(native_combined.0, native_combined.1),
            "{}",
            case.set
        );
    }
}

#[test]
fn mental_and_psyche_zones_stay_isolated() {
    let tables = ntesim_data::stat_projection::frozen_tables();
    let case = &CASES[3];
    for count in [2, 4] {
        let report = studio_project(tables, &case.request(count)).unwrap();
        assert_eq!(report.static_stats.mental_damage_bonus, r(1, 10));
        assert_eq!(
            report.static_stats.elemental_bonuses["PSYCHE"],
            Ratio::zero()
        );
    }
    for count in [1, 2] {
        let mut request = case.request(count);
        request
            .additive_stats
            .insert("psyche_bonus".into(), r(1, 4));
        let report = studio_project(tables, &request).unwrap();
        assert_eq!(report.static_stats.elemental_bonuses["PSYCHE"], r(1, 4));
        assert_eq!(
            report.static_stats.mental_damage_bonus,
            case.studio[usize::from(count >= 2)]
        );
        assert!(
            !report
                .unmodeled_attributes
                .contains_key("DamageUpPsycheBase")
        );
    }
}

#[test]
fn invalid_studio_configurations_reject_for_each_set() {
    for case in CASES {
        assert_invalid_studio_sets(|count| case.request(count));
    }
}
