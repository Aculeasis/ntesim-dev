use super::*;
use crate::simulation::tests::support::run_completed;

#[test]
fn neutral_authored_modifiers_preserve_damage_for_noncanonical_zero_ratios() {
    let mut req = research_request();
    let baseline = run_completed(&req);
    let zero = Ratio {
        numerator: 0,
        denominator: 7,
    };
    req.actors[0].static_stats.combat_modifiers = CombatModifiers {
        attack_damage_bonus: zero,
        skill_damage_bonus: zero,
        burst_damage_bonus: zero,
        summon_damage_bonus: zero,
        resistance_penetration: zero,
        channel_penetration: BTreeMap::new(),
    };
    assert_eq!(run_completed(&req), baseline);
}

#[test]
fn authored_packet_bonuses_add_to_the_matching_damage_zone_only() {
    let mut req = research_request();
    req.stochastic_crit = None;
    req.targets[0].defense = 0;
    req.targets[0].resistance = Ratio::zero();
    let stats = &mut req.actors[0].static_stats;
    stats.damage_bonus = Ratio {
        numerator: 1,
        denominator: 10,
    };
    stats.elemental_bonuses.insert(
        "NATURE".into(),
        Ratio {
            numerator: 3,
            denominator: 10,
        },
    );
    stats.combat_modifiers = CombatModifiers {
        attack_damage_bonus: Ratio {
            numerator: 1,
            denominator: 5,
        },
        skill_damage_bonus: Ratio {
            numerator: 3,
            denominator: 10,
        },
        burst_damage_bonus: Ratio {
            numerator: 2,
            denominator: 5,
        },
        summon_damage_bonus: Ratio::one(),
        ..Default::default()
    };
    for (index, category) in ["A", "E", "Q"].into_iter().enumerate() {
        req.action_metadata
            .get_mut(&index)
            .unwrap()
            .damage_source_category = Some(format!(
            "EExecutionDamageSourceCategory::DAMAGE_SOURCE_CATEGORY_{category}"
        ));
    }
    req.action_metadata.get_mut(&5).unwrap().damage_type_ex =
        Some("EExecutionDamageTypeEX::DAMAGE_TYPE_TRUE".into());
    let report = run_completed(&req);
    let expected = [1600, 1700, 1800, 1400, 1400, 1000];
    for (hit, expected) in report["hit_receipts"]
        .as_array()
        .unwrap()
        .iter()
        .zip(expected)
    {
        assert_eq!(
            hit["non_crit_damage"],
            serde_json::json!(format!("{expected}/1"))
        );
    }
}

#[test]
fn authored_penetration_selects_the_delivered_channel_off_field() {
    let mut req = research_request();
    req.stochastic_crit = None;
    req.targets[0].defense = 0;
    req.actors[0].static_stats.combat_modifiers = CombatModifiers {
        resistance_penetration: Ratio {
            numerator: 1,
            denominator: 4,
        },
        channel_penetration: BTreeMap::from([
            (
                "CHAOS".into(),
                Ratio {
                    numerator: 1,
                    denominator: 10,
                },
            ),
            ("MENTAL".into(), Ratio::zero()),
        ]),
        ..Default::default()
    };
    for (index, kind) in ["CHAOS", "COSMOS", "PSYCHICALLY", "PSYCHE", "NORMAL", "TRUE"]
        .into_iter()
        .enumerate()
    {
        req.action_metadata.get_mut(&index).unwrap().damage_type_ex =
            Some(format!("EExecutionDamageTypeEX::DAMAGE_TYPE_{kind}"));
        if let GameActionCommand::InvokeAbility { hit_delay_us, .. } = &mut req.actions[index] {
            *hit_delay_us = 100;
        }
    }
    let mut ally = req.actors[0].clone();
    ally.slot = 1;
    ally.character_id = "character:1003".into();
    ally.static_stats.combat_modifiers = Default::default();
    req.actors.push(ally);
    req.actions.push(GameActionCommand::SwitchActor {
        timestamp_us: 60,
        target_actor_index: 1,
        cooldown_us: 0,
    });
    let report = run_completed(&req);
    for (hit, expected) in report["hit_receipts"].as_array().unwrap().iter().zip([
        "900/1", "22000/21", "800/1", "22000/21", "22000/21", "1000/1",
    ]) {
        assert_eq!(hit["non_crit_damage"], expected);
    }
    assert_eq!(
        req.targets[0].resistance,
        Ratio {
            numerator: 1,
            denominator: 5
        }
    );
    req.actors[0]
        .static_stats
        .combat_modifiers
        .channel_penetration
        .remove("MENTAL");
    let inherited = run_completed(&req);
    assert_eq!(inherited["hit_receipts"][2]["non_crit_damage"], "22000/21");
}

#[test]
fn authored_summon_bonus_uses_existing_native_tags_and_inspects_separately() {
    let source = "options stop=victory crit=fixed;
        nanally char lvl=80/80 awakening=0 talent=8;
        nanally add stats summon_dmg%=0.15;
        target hp=100000000 def=1080 resist%=0.2;
        active nanally; nanally burst; nanally attack:5; wait(8);";
    let prepared =
        PreparedSourceScenario::new(source, Default::default(), &ExecutionLimits::default())
            .unwrap();
    let sample = prepared.run_sample(42).unwrap().report;
    let inspected = prepared.inspect_damage(42).unwrap();
    let mut summons = 0;
    for (hit, inspected) in sample.hit_receipts.iter().zip(&inspected.hits) {
        let tagged = sample.metadata_catalog[hit.metadata_id]
            .packet
            .semantic_tags
            .contains("State.Damage.Summon");
        let Some(calculation) = &inspected.calculation else {
            continue;
        };
        assert_eq!(
            calculation.bonus.as_ref().unwrap().authored,
            if tagged {
                ExactFraction::new(3, 20).unwrap()
            } else {
                ExactFraction::default()
            },
        );
        if tagged {
            summons += 1;
        }
    }
    assert!(summons > 0);
}

#[test]
fn mixed_packets_use_general_and_only_their_own_element_bonus() {
    let mut req = research_request();
    req.stochastic_crit = None;
    req.targets[0].defense = 0;
    req.targets[0].resistance = Ratio::zero();
    req.actors[0].static_stats.damage_bonus = Ratio {
        numerator: 1,
        denominator: 10,
    };
    req.actors[0].static_stats.mental_damage_bonus = Ratio::one();
    let elements = [
        "CHAOS",
        "COSMOS",
        "INCANTATION",
        "LAKSHANA",
        "NATURE",
        "PSYCHE",
    ];
    req.actors[0].static_stats.elemental_bonuses = elements
        .iter()
        .enumerate()
        .map(|(i, name)| {
            (
                (*name).into(),
                Ratio {
                    numerator: i as u64 + 1,
                    denominator: 100,
                },
            )
        })
        .collect();
    for (index, element) in elements.iter().enumerate() {
        req.action_metadata.get_mut(&index).unwrap().damage_type_ex =
            Some(format!("EExecutionDamageTypeEX::DAMAGE_TYPE_{element}"));
        // All six packets were initiated before any landed; delivery is off-field
        // after the switch, so bonus identity must not depend on field ownership.
        if let GameActionCommand::InvokeAbility { hit_delay_us, .. } = &mut req.actions[index] {
            *hit_delay_us = 100;
        }
    }
    let mut other = req.actors[0].clone();
    other.slot = 1;
    other.character_id = "character:1019".into();
    req.actors.push(other);
    req.actions.push(GameActionCommand::SwitchActor {
        timestamp_us: 60,
        target_actor_index: 1,
        cooldown_us: 0,
    });
    let report = run_completed(&req);
    for (index, hit) in report["hit_receipts"]
        .as_array()
        .unwrap()
        .iter()
        .enumerate()
    {
        // Independent arithmetic: 1000 * (1 + 10% + (index+1)%).
        assert_eq!(
            hit["non_crit_damage"],
            serde_json::json!(format!("{}/{}", 1110 + index * 10, 1))
        );
        assert_eq!(
            hit["static_general_damage_bonus"],
            serde_json::json!("1/10")
        );
        assert_eq!(
            hit["static_element_damage_bonus"],
            serde_json::to_value(ExactFraction::new(index as u128 + 1, 100).unwrap()).unwrap()
        );
        assert_eq!(hit["static_mental_damage_bonus"], serde_json::json!("0/1"));
    }
    assert_eq!(
        report,
        run_game_scenario(&req, &ExecutionLimits::default()).unwrap()
    );
}

#[test]
fn only_mental_uses_its_static_bonus_while_true_damage_bypasses_general_bonus() {
    for (kind, expected, mental) in [
        ("NORMAL", 1100, 0),
        ("PSYCHICALLY", 1350, 1),
        ("TRUE", 1000, 0),
    ] {
        let mut req = research_request();
        req.stochastic_crit = None;
        req.actions.truncate(1);
        req.action_metadata.retain(|index, _| *index == 0);
        req.action_metadata.get_mut(&0).unwrap().damage_type_ex =
            Some(format!("EExecutionDamageTypeEX::DAMAGE_TYPE_{kind}"));
        req.actors[0].static_stats.damage_bonus = Ratio {
            numerator: 1,
            denominator: 10,
        };
        req.actors[0].static_stats.mental_damage_bonus = Ratio {
            numerator: 1,
            denominator: 4,
        };
        req.actors[0]
            .static_stats
            .elemental_bonuses
            .insert("NATURE".into(), Ratio::one());
        req.targets[0].defense = 0;
        req.targets[0].resistance = Ratio::zero();
        let mut other = req.actors[0].clone();
        other.slot = 1;
        other.character_id = "character:1003".into();
        other.static_stats.mental_damage_bonus = Ratio::one();
        req.actors.push(other);
        if let GameActionCommand::InvokeAbility { hit_delay_us, .. } = &mut req.actions[0] {
            *hit_delay_us = 100;
        }
        req.actions.push(GameActionCommand::SwitchActor {
            timestamp_us: 60,
            target_actor_index: 1,
            cooldown_us: 0,
        });
        let report = run_game_scenario(&req, &ExecutionLimits::default()).unwrap();
        assert_eq!(
            report["hit_receipts"][0]["non_crit_damage"],
            serde_json::json!(format!("{}/{}", expected, 1)),
            "{kind}"
        );
        assert_eq!(
            report["hit_receipts"][0]["static_mental_damage_bonus"],
            serde_json::json!(format!("{}/{}", mental, if mental == 1 { 4 } else { 1 }))
        );
    }
}

#[test]
fn target_resistance_overrides_follow_delivered_element_and_common_fallback_off_field() {
    let mut req = research_request();
    req.stochastic_crit = None;
    req.targets[0].defense = 0;
    req.targets[0].resistance = Ratio {
        numerator: 1,
        denominator: 5,
    };
    req.targets[0].elemental_resistances = BTreeMap::from([
        (
            "NATURE".into(),
            Ratio {
                numerator: 1,
                denominator: 10,
            },
        ),
        (
            "CHAOS".into(),
            Ratio {
                numerator: 7,
                denominator: 10,
            },
        ),
    ]);
    for (index, element) in ["NATURE", "CHAOS", "COSMOS"].iter().enumerate() {
        req.action_metadata.get_mut(&index).unwrap().damage_type_ex =
            Some(format!("EExecutionDamageTypeEX::DAMAGE_TYPE_{element}"));
        if let GameActionCommand::InvokeAbility { hit_delay_us, .. } = &mut req.actions[index] {
            *hit_delay_us = 100;
        }
    }
    req.actions.truncate(3);
    req.action_metadata.retain(|index, _| *index < 3);
    let mut other = req.actors[0].clone();
    other.slot = 1;
    other.character_id = "character:1019".into();
    req.actors.push(other);
    req.actions.push(GameActionCommand::SwitchActor {
        timestamp_us: 60,
        target_actor_index: 1,
        cooldown_us: 0,
    });

    let report = run_completed(&req);
    assert_eq!(
        report["hit_receipts"]
            .as_array()
            .unwrap()
            .iter()
            .map(|hit| hit["non_crit_damage"].clone())
            .collect::<Vec<_>>(),
        [
            serde_json::json!("900/1"),
            serde_json::json!("300/1"),
            serde_json::json!("800/1"),
        ]
    );
}

#[test]
fn unused_invalid_element_keys_and_ratios_fail_before_combat() {
    let mut invalid_modifiers = research_request();
    invalid_modifiers.actors[0]
        .static_stats
        .combat_modifiers
        .channel_penetration
        .insert("NATUER".into(), Ratio::zero());
    assert!(run_game_scenario(&invalid_modifiers, &ExecutionLimits::default()).is_err());
    invalid_modifiers.actors[0]
        .static_stats
        .combat_modifiers
        .channel_penetration
        .clear();
    invalid_modifiers.actors[0]
        .static_stats
        .combat_modifiers
        .attack_damage_bonus = Ratio {
        numerator: 0,
        denominator: 0,
    };
    assert!(run_game_scenario(&invalid_modifiers, &ExecutionLimits::default()).is_err());
    for (element, bonus) in [
        ("NATUER", Ratio::one()),
        (
            "PSYCHE",
            Ratio {
                numerator: 1,
                denominator: 0,
            },
        ),
    ] {
        let mut req = research_request();
        req.actors[0]
            .static_stats
            .elemental_bonuses
            .insert(element.into(), bonus);
        assert!(run_game_scenario(&req, &ExecutionLimits::default()).is_err());
    }
    let mut req = research_request();
    req.actors[0].static_stats.damage_bonus = Ratio {
        numerator: 0,
        denominator: 0,
    };
    assert!(run_game_scenario(&req, &ExecutionLimits::default()).is_err());
    let mut req = research_request();
    req.actors[0].static_stats.mental_damage_bonus = Ratio {
        numerator: 0,
        denominator: 0,
    };
    assert!(run_game_scenario(&req, &ExecutionLimits::default()).is_err());
}
