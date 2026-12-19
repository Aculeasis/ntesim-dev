use super::*;

fn request() -> Request {
    Request {
        slot: 0,
        content_id: "ntesim-current".into(),
        character_id: "character:1003".into(),
        level: 80,
        awakening: ntesim_data::AwakeningSelection::default(),
        max_level: Some(80),
        weapon_id: None,
        weapon_level: None,
        weapon_max_level: None,
        weapon_fons: None,
        refinement: 1,
        set_id: None,
        set_count: 0,
        base_overrides: BaseOverrides {
            atk: Some(100),
            hp: Some(200),
            def: Some(50),
        },
        additive_stats: BTreeMap::from([
            (
                "atk_percent".into(),
                Ratio {
                    numerator: 1,
                    denominator: 3,
                },
            ),
            (
                "atk".into(),
                Ratio {
                    numerator: 1,
                    denominator: 8,
                },
            ),
            (
                "hp".into(),
                Ratio {
                    numerator: 1,
                    denominator: 2,
                },
            ),
            (
                "def".into(),
                Ratio {
                    numerator: 1,
                    denominator: 3,
                },
            ),
        ]),
    }
}

#[test]
fn studio_projection_keeps_exact_atk_and_explicit_rounding_and_provenance() {
    let report = project(ntesim_data::stat_projection::frozen_tables(), &request()).unwrap();
    assert_eq!(
        report.static_stats.atk,
        Ratio {
            numerator: 3203,
            denominator: 24
        }
    );
    assert_eq!(report.static_stats.hp, 201);
    assert_eq!(report.static_stats.def, 50);
    assert_eq!(
        report.decomposition.atk,
        ExactFraction::new(3203, 24).unwrap()
    );
    assert_eq!(report.decomposition.hp, ExactFraction::new(401, 2).unwrap());
    assert_eq!(
        report.decomposition.defense,
        ExactFraction::new(151, 3).unwrap()
    );
    let serialized = serde_json::to_value(&report).unwrap();
    let restored: Response = serde_json::from_value(serialized.clone()).unwrap();
    assert_eq!(serde_json::to_value(restored).unwrap(), serialized);
    // Sakiri's native base pool is 120, independent of demonstration pools.
    assert_eq!(report.energy_capacity, 120);
    let evidence = report.evidence.as_array().unwrap();
    assert_eq!(evidence.len(), 2);
    assert!(
        evidence
            .iter()
            .any(|row| row["kind"] == "typed_character_definition")
    );
    assert!(
        evidence
            .iter()
            .any(|row| row["kind"] == "typed_character_stats")
    );
    assert_eq!(
        report.native_action_metadata["content_id"],
        "ntesim-current"
    );
    assert_eq!(
        report.native_action_metadata["actions"]["GA_Sagiri_Melee"]["ui_primary_slot"],
        "attack"
    );
    assert_eq!(
        report.native_action_metadata["actions"]["GA_Sagiri_Melee"]["ability_metadata"]["gameplay_tag_names"]
            [0]["value"],
        "Ability.Melee"
    );
    assert_eq!(
        report.native_action_metadata["actions"]["GA_Sagiri_Melee"]["ability_metadata"]["evidence"]
            ["table"],
        ntesim_data::ability_tags::EVIDENCE_TABLE
    );
    assert_eq!(
        report.native_action_metadata["actions"]["GA_Sagiri_Melee"]["damage_effects"]["GE_Player_Sagiri_Melee1_Damage"]
            ["damage_type_ex"],
        "EExecutionDamageTypeEX::DAMAGE_TYPE_INCANTATION"
    );
}

#[test]
fn charge_efficiency_addition_projects_into_native_multiplier_and_enforces_final_cap() {
    let mut input = request();
    let baseline = project(ntesim_data::stat_projection::frozen_tables(), &input).unwrap();
    assert_eq!(baseline.charge_efficiency, Ratio::one());
    input.additive_stats.insert(
        "charge_efficiency".into(),
        Ratio {
            numerator: 3,
            denominator: 25,
        },
    );
    let report = project(ntesim_data::stat_projection::frozen_tables(), &input).unwrap();
    assert_eq!(
        report.charge_efficiency,
        Ratio {
            numerator: 28,
            denominator: 25,
        }
    );
    input.additive_stats.insert(
        "charge_efficiency".into(),
        Ratio {
            numerator: 99,
            denominator: 1,
        },
    );
    assert!(project(ntesim_data::stat_projection::frozen_tables(), &input).is_ok());
    input.additive_stats.insert(
        "charge_efficiency".into(),
        Ratio {
            numerator: 100,
            denominator: 1,
        },
    );
    assert!(
        project(ntesim_data::stat_projection::frozen_tables(), &input)
            .unwrap_err()
            .contains("positive multiplier <= 100")
    );
    input
        .additive_stats
        .get_mut("charge_efficiency")
        .unwrap()
        .denominator = 0;
    assert!(
        project(ntesim_data::stat_projection::frozen_tables(), &input)
            .unwrap_err()
            .contains("invalid charge efficiency addition")
    );
}

#[test]
fn edgar_a5_hp_uses_base_percent_and_flat_before_one_settlement() {
    let tables = ntesim_data::stat_projection::frozen_tables();
    let mut input = request();
    input.character_id = "character:1021".into();
    input.awakening = ntesim_data::AwakeningSelection::selected([1, 2, 3, 4, 6]).unwrap();
    input.base_overrides.hp = Some(1_000);
    input.additive_stats = BTreeMap::from([
        (
            "hp_percent".into(),
            Ratio {
                numerator: 1,
                denominator: 10,
            },
        ),
        (
            "hp".into(),
            Ratio {
                numerator: 50,
                denominator: 1,
            },
        ),
    ]);
    let a4 = project(tables, &input).unwrap();
    input.awakening = ntesim_data::AwakeningSelection::selected([5]).unwrap();
    let a5 = project(tables, &input).unwrap();
    let repeated = project(tables, &input).unwrap();
    assert_eq!(a4.static_stats.hp, 1_150);
    assert_eq!(a5.static_stats.hp, 1_350);
    assert_eq!(a5.static_stats.base_hp, Some(1_000));
    assert_eq!(
        a5.static_stats.hp_percent,
        Ratio {
            numerator: 3,
            denominator: 10
        }
    );
    assert_eq!(
        a5.static_stats.hp_flat,
        Ratio {
            numerator: 50,
            denominator: 1
        }
    );
    assert_eq!(repeated.static_stats.hp, a5.static_stats.hp);

    input.base_overrides.hp = Some(1_001);
    input.additive_stats = BTreeMap::from([
        (
            "hp_percent".into(),
            Ratio {
                numerator: 1,
                denominator: 3,
            },
        ),
        (
            "hp".into(),
            Ratio {
                numerator: 1,
                denominator: 3,
            },
        ),
    ]);
    let fractional = project(tables, &input).unwrap();
    assert_eq!(fractional.static_stats.hp, 1_535);
    assert_eq!(
        fractional.static_stats.hp_percent,
        Ratio {
            numerator: 8,
            denominator: 15
        }
    );
    assert_eq!(
        fractional.static_stats.hp_flat,
        Ratio {
            numerator: 1,
            denominator: 3
        }
    );
}

#[test]
fn chaos_primary_slots_and_native_gameplay_tags() {
    let mut request = request();
    request.character_id = "character:1071".into();
    let report = project(ntesim_data::stat_projection::frozen_tables(), &request).unwrap();
    let skill = &report.native_action_metadata["actions"]["GA_Chaos071_Skill"];
    let ultimate = &report.native_action_metadata["actions"]["GA_Chaos071_UltraSkill"];
    assert_eq!(skill["ui_primary_slot"], "skill");
    assert_eq!(ultimate["ui_primary_slot"], "burst");
    assert_eq!(
        skill["ability_metadata"]["gameplay_tag_names"][0]["value"],
        "Ability.Skill"
    );
    assert_eq!(
        ultimate["ability_metadata"]["gameplay_tag_names"][0]["value"],
        "Ability.UltraSkill"
    );
}

#[test]
fn adler_native_build_keeps_base_and_static_def_contributions_separate() {
    let mut input = request();
    input.character_id = "character:1033".into();
    input.base_overrides.def = Some(1000);
    input.additive_stats.clear();
    let base = project(ntesim_data::stat_projection::frozen_tables(), &input).unwrap();
    assert_eq!(base.static_stats.base_def, Some(1000));
    assert_eq!(base.static_stats.def, 1000);

    input.additive_stats.insert(
        "def_percent".into(),
        Ratio {
            numerator: 1,
            denominator: 5,
        },
    );
    input.additive_stats.insert(
        "def".into(),
        Ratio {
            numerator: 40,
            denominator: 1,
        },
    );
    let built = project(ntesim_data::stat_projection::frozen_tables(), &input).unwrap();
    assert_eq!(built.static_stats.base_def, Some(1000));
    assert_eq!(built.static_stats.def, 1240);
    assert_eq!(
        built.static_stats.def_percent,
        Ratio {
            numerator: 1,
            denominator: 5,
        }
    );
    assert_eq!(
        built.static_stats.def_flat,
        Ratio {
            numerator: 40,
            denominator: 1,
        }
    );

    input.base_overrides.def = Some(0);
    let zero_base = project(ntesim_data::stat_projection::frozen_tables(), &input).unwrap();
    assert_eq!(zero_base.static_stats.base_def, Some(0));
    assert_eq!(zero_base.static_stats.def, 40);
}

#[test]
fn general_and_all_six_element_additions_keep_native_identity() {
    let mut input = request();
    for key in [
        "damage_bonus",
        "anima_bonus",
        "chaos_bonus",
        "cosmos_bonus",
        "incantation_bonus",
        "lakshana_bonus",
        "psyche_bonus",
    ] {
        input.additive_stats.insert(
            key.into(),
            Ratio {
                numerator: 1,
                denominator: 10,
            },
        );
    }
    let report = project(ntesim_data::stat_projection::frozen_tables(), &input).unwrap();
    assert_eq!(report.static_stats.elemental_bonus, Ratio::zero());
    assert_eq!(
        report.static_stats.damage_bonus,
        Ratio {
            numerator: 1,
            denominator: 10
        }
    );
    for element in [
        "CHAOS",
        "COSMOS",
        "INCANTATION",
        "LAKSHANA",
        "NATURE",
        "PSYCHE",
    ] {
        assert_eq!(
            report.static_stats.elemental_bonuses[element],
            Ratio {
                numerator: 1,
                denominator: 10
            }
        );
    }
    for (_, property) in super::stats::ELEMENT_ATTRIBUTES {
        assert!(!report.unmodeled_attributes.contains_key(property));
    }
}

#[test]
fn quiet_manor_two_piece_native_mental_bonus_is_consumed_with_evidence() {
    let tables = ntesim_data::stat_projection::frozen_tables();
    for count in 0..=3 {
        let mut input = request();
        input.set_id = Some("set:Suit12".into());
        input.set_count = count;
        let report = project(tables, &input).unwrap();
        assert_eq!(
            report.static_stats.mental_damage_bonus.numerator,
            u64::from(count >= 2)
        );
        assert_eq!(
            report.static_stats.mental_damage_bonus.denominator,
            if count >= 2 { 10 } else { 1 }
        );
        assert!(
            !report
                .unmodeled_attributes
                .contains_key("DamageUpPsychicallyBase")
        );
        if count >= 2 {
            assert!(
                report
                    .evidence
                    .as_array()
                    .unwrap()
                    .iter()
                    .any(
                        |entry| entry["source_id"] == ntesim_data::set_modifiers::SOURCE_ID
                            && entry["row"] == "Psychically_2"
                    )
            );
        }
    }
}

#[test]
fn hp_suit_two_piece_native_hp_bonus_is_consumed_with_evidence() {
    let tables = ntesim_data::stat_projection::frozen_tables();
    for count in 0..=3 {
        let mut input = request();
        input.set_id = Some("set:Suit10".into());
        input.set_count = count;
        let report = project(tables, &input).unwrap();
        // Independent oracle: Mag_2 grants HPMaxUp +0.1 at 2 pieces.
        let expected = if count >= 2 { 1 } else { 0 };
        assert_eq!(report.static_stats.hp_percent.numerator, expected as u64);
        assert_eq!(
            report.static_stats.hp_percent.denominator,
            if count >= 2 { 10 } else { 1 }
        );
        if count >= 2 {
            assert!(
                report
                    .evidence
                    .as_array()
                    .unwrap()
                    .iter()
                    .any(
                        |entry| entry["source_id"] == ntesim_data::set_modifiers::SOURCE_ID
                            && entry["row"] == "Mag_2"
                    )
            );
        }
    }
}

#[test]
fn native_and_manual_healing_bonus_share_the_exact_additive_attribute() {
    let mut input = request();
    input.additive_stats.insert(
        "healing_bonus".into(),
        Ratio {
            numerator: 1,
            denominator: 4,
        },
    );
    let report = project(ntesim_data::stat_projection::frozen_tables(), &input).unwrap();
    assert_eq!(report.static_stats.healing_bonus.numerator, 1);
    assert_eq!(report.static_stats.healing_bonus.denominator, 4);
    assert!(!report.unmodeled_attributes.contains_key("healing_bonus"));
    assert!(!report.unmodeled_attributes.contains_key("HealUp"));
    for count in 0..=4 {
        input.set_id = Some("set:Suit9".into());
        input.set_count = count;
        let report = project(ntesim_data::stat_projection::frozen_tables(), &input).unwrap();
        let expected = if count == 4 { (9, 20) } else { (1, 4) };
        assert_eq!(report.static_stats.healing_bonus.numerator, expected.0);
        assert_eq!(report.static_stats.healing_bonus.denominator, expected.1);
        assert!(!report.unmodeled_attributes.contains_key("HealUp"));
        let evidence = serde_json::to_value(report.evidence).unwrap();
        if count == 4 {
            assert!(evidence.as_array().unwrap().iter().any(|entry| {
                entry["source_id"] == ntesim_data::set_modifiers::SOURCE_ID
                    && entry["row"] == "Heal_4"
            }));
        }
    }
}

#[test]
fn native_break_efficiency_rejects_manual_build_additions() {
    let mut input = request();
    let baseline = project(ntesim_data::stat_projection::frozen_tables(), &input).unwrap();
    assert_eq!(
        baseline.static_stats.break_efficiency_multiplier,
        Ratio::one()
    );
    input.additive_stats.insert(
        "break_efficiency".into(),
        Ratio {
            numerator: 1,
            denominator: 2,
        },
    );
    assert_eq!(
        project(ntesim_data::stat_projection::frozen_tables(), &input).unwrap_err(),
        "unsupported studio additive stat break_efficiency"
    );
}

#[test]
fn manual_mental_and_shield_bonuses_add_to_native_set_attributes() {
    for (stat, property, set_id, threshold, total) in [
        (
            "mental_damage_bonus",
            "DamageUpPsychicallyBase",
            "set:Suit12",
            2,
            (7, 20),
        ),
        ("shield_bonus", "ShieldEfficiency", "set:Suit7", 4, (9, 20)),
    ] {
        for count in 0..=4 {
            let mut input = request();
            input.set_id = Some(set_id.into());
            input.set_count = count;
            input.additive_stats.insert(
                stat.into(),
                Ratio {
                    numerator: 1,
                    denominator: 4,
                },
            );
            let report = project(ntesim_data::stat_projection::frozen_tables(), &input).unwrap();
            let actual = if stat == "mental_damage_bonus" {
                report.static_stats.mental_damage_bonus
            } else {
                report.static_stats.shield_bonus
            };
            let expected = if count >= threshold { total } else { (1, 4) };
            assert_eq!(
                actual,
                Ratio {
                    numerator: expected.0,
                    denominator: expected.1
                }
            );
            assert!(!report.unmodeled_attributes.contains_key(property));
            assert_eq!(
                report.static_stats.elemental_bonuses["PSYCHE"],
                Ratio::zero()
            );
        }
    }
}

#[test]
fn unknown_stats_invalid_units_and_progression_are_rejected() {
    let mut request = request();
    request.additive_stats.insert(
        "damage_replacement".into(),
        Ratio {
            numerator: 1,
            denominator: 1,
        },
    );
    assert!(
        project(ntesim_data::stat_projection::frozen_tables(), &request)
            .unwrap_err()
            .contains("unsupported")
    );
    request.additive_stats.remove("damage_replacement");
    request.additive_stats.get_mut("atk").unwrap().denominator = 0;
    assert!(project(ntesim_data::stat_projection::frozen_tables(), &request).is_err());
    request.additive_stats.remove("atk");
    request.additive_stats.insert(
        "healing_bonus".into(),
        Ratio {
            numerator: 1,
            denominator: 0,
        },
    );
    assert!(project(ntesim_data::stat_projection::frozen_tables(), &request).is_err());
    request.additive_stats.remove("healing_bonus");
    request.max_level = Some(20);
    assert!(project(ntesim_data::stat_projection::frozen_tables(), &request).is_err());
}

#[test]
fn studio_projection_applies_arachne_hp_in_native_max_hp_percent_domain() {
    let tables = ntesim_data::stat_projection::frozen_tables();
    let make_request = |refinement, additive_stats| Request {
        slot: 0,
        content_id: "ntesim-current".into(),
        character_id: "character:1039".into(),
        level: 80,
        awakening: ntesim_data::AwakeningSelection::default(),
        max_level: Some(80),
        weapon_id: Some("weapon:fork_Arachne".into()),
        weapon_level: Some(80),
        weapon_max_level: Some(80),
        weapon_fons: None,
        refinement,
        set_id: None,
        set_count: 0,
        base_overrides: BaseOverrides {
            hp: Some(10_000),
            ..BaseOverrides::default()
        },
        additive_stats,
    };

    let mut projected_by_refinement = BTreeMap::new();
    for refinement in [1, 5] {
        let report = project(tables, &make_request(refinement, BTreeMap::new())).unwrap();
        assert!(report.static_stats.hp > 10_000);
        let weapon_evidence = report
            .evidence
            .as_array()
            .unwrap()
            .iter()
            .find(|item| item["id"] == "eternal_waltz_static_hp_projection")
            .unwrap();
        let parameter = &weapon_evidence["weapon"]["native_parameter_report"]["parameters"][0];
        assert_eq!(
            parameter["reference_evidence"]["source_id"],
            "table:typed_weapon_refinements"
        );
        assert_eq!(
            parameter["selected"]["evidence"]["source_id"],
            "table:typed_weapon_curves"
        );
        let selected_pointer = parameter["selected"]["evidence"]["pointer"]
            .as_str()
            .unwrap();
        assert!(selected_pointer.contains("/Keys/") && selected_pointer.ends_with("/Value"));
        projected_by_refinement.insert(refinement, report.static_stats.hp);
    }
    assert_eq!(
        projected_by_refinement[&5] - projected_by_refinement[&1],
        1_200
    );
    let additional_hp_percent = BTreeMap::from([(
        "hp_percent".into(),
        Ratio {
            numerator: 1,
            denominator: 5,
        },
    )]);
    let report = project(tables, &make_request(1, additional_hp_percent)).unwrap();
    assert_eq!(report.static_stats.hp - projected_by_refinement[&1], 2_000);
}
