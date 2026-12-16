use super::*;

#[test]
fn current_normal_chains_preserve_independent_totals_and_causal_resources() {
    for (rotation, prefix, count, total, energy, remainder) in [
        (
            "zankou attack; zankou attack; zankou attack; zankou attack; zankou attack;",
            "GE_Player_Zankou_Melee",
            17,
            6259,
            0,
            "",
        ),
        (
            "zankou skill; zankou attack; zankou attack; zankou attack; zankou attack;",
            "GE_Player_Zankou_MagicMelee",
            11,
            4990,
            20,
            "399/1000",
        ),
    ] {
        let baseline = request(1, 1, 35, rotation);
        let mut resources = None;
        for targets in [1, 2] {
            let mut req = baseline.clone();
            req.targets.truncate(targets);
            let report = run(&req);
            assert_eq!(
                report["execution_completed"], true,
                "{}",
                report["halt_diagnostic"]
            );
            let hits: Vec<_> = report["hit_receipts"]
                .as_array()
                .unwrap()
                .iter()
                .filter(|h| {
                    h["target_index"] == 0
                            && crate::simulation::tests::support::hit_metadata(&report, h)["packet"]
                                ["damage_effect_id"]
                                .as_str()
                                .unwrap()
                                .starts_with(prefix)
                })
                .collect();
            assert_eq!(hits.len(), count);
            let sum = hits
                .iter()
                .fold(ExactFraction::new(0, 1).unwrap(), |sum, h| {
                    sum.add(serde_json::from_value(h["non_crit_damage"].clone()).unwrap())
                        .unwrap()
                });
            assert_eq!(
                sum,
                if prefix == "GE_Player_Zankou_Melee" {
                    ExactFraction::new(31295, 4).unwrap()
                } else {
                    ExactFraction::new(total, 1).unwrap()
                }
            );
            for hit in hits {
                let packet = &super::support::hit_metadata(&report, hit)["packet"];
                assert_eq!(
                    packet["native_damage_source_category"],
                    "EExecutionDamageSourceCategory::DAMAGE_SOURCE_CATEGORY_A"
                );
                if prefix.contains("Magic") {
                    let tags = packet["semantic_tags"].as_array().unwrap();
                    assert!(tags.iter().any(|t| t == "State.Damage.Followup"));
                    assert!(
                        tags.iter()
                            .any(|t| t == "Ability.Player.Nanally.XieTongDamage")
                    );
                }
            }
            let state = &report["final_actor_states"][0];
            let ledger = (
                state["granted_energy"].clone(),
                state["charge_remainder"].clone(),
                state["cycle"].clone(),
            );
            if let Some(expected) = &resources {
                assert_eq!(&ledger, expected);
            } else {
                resources = Some(ledger);
            }
            if energy > 0 {
                assert_eq!(state["granted_energy"], energy);
                assert_eq!(state["charge_remainder"], remainder);
                // Four Illusion stages:1.018+5.544+5.486+15.653, plus6.3 entry.
                assert_eq!(state["cycle"]["granted"], 34);
                assert_eq!(state["cycle"]["carry"], "1/1000");
            }
        }
    }
}

#[test]
fn form_specific_held_attacks_use_current_normal_prerequisites_and_native_a_talent() {
    for (rotation, effect, total, enhanced) in [
        (
            "zankou attack[hold=0.2]; zankou skill;",
            "GE_Player_Zankou_Branch",
            2178,
            true,
        ),
        (
            "zankou skill; zankou attack[hold=0.2];",
            "GE_Player_Zankou_MagicBranch",
            2138,
            false,
        ),
    ] {
        let report = run(&request(1, 1, 35, rotation));
        assert_eq!(
            report["execution_completed"], true,
            "{} {}",
            report["halt_diagnostic"], report["rejected_action"]
        );
        let sum = report["hit_receipts"]
            .as_array()
            .unwrap()
            .iter()
            .filter(|h| {
                h["target_index"] == 0
                    && crate::simulation::tests::support::hit_metadata(&report, h)["packet"]["damage_effect_id"].as_str().unwrap().starts_with(effect)
            })
            .fold(ExactFraction::new(0, 1).unwrap(), |sum, h| {
                sum.add(serde_json::from_value(h["non_crit_damage"].clone()).unwrap())
                    .unwrap()
            });
        assert_eq!(
            sum,
            if enhanced {
                ExactFraction::new(5445, 2).unwrap()
            } else {
                ExactFraction::new(total, 1).unwrap()
            }
        );
        assert_eq!(
            packets(&report, "GE_Player_Zankou_Skill1_Damage").len(),
            if enhanced { 4 } else { 0 }
        );
    }
}

#[test]
fn one_held_input_starts_the_next_normal_in_both_forms() {
    let run_source = |rotation: &str| {
        crate::simulation::run_source(
            &crate::dsl::compiler::SourceRequest {
                source: format!("options stop=victory crit=fixed; zankou char lvl=80/80 awakening=0 talent=1,1,1 qte=1; target hp=100000000 def=0 resist%=0; active zankou; {rotation}"),
                limits: Default::default(),
            },
            &Default::default(),
        )
        .unwrap()
        .execution
        .unwrap()
    };
    for (prefix, opener, branch, branch_us) in [
        ("", "Melee1", "Branch1", 1_084_427),
        ("zankou attack;", "Melee2", "Branch1", 1_532_921),
        ("zankou skill;", "MagicMelee1", "MagicBranch1", 2_110_377),
        (
            "zankou skill; zankou attack;",
            "MagicMelee2",
            "MagicBranch1",
            2_645_116,
        ),
    ] {
        let held = run_source(&format!("{prefix} zankou attack[hold=200ms];"));
        assert!(held.report.execution_completed, "{:?}", held.diagnostic);
        let [normal, hold] = held.occurrences.last().unwrap().command_indices[..] else {
            panic!("a hold must contain the opener and branch in one source occurrence");
        };
        assert_eq!(normal, prefix.matches(';').count());
        assert_eq!(held.request.actions[hold].timestamp_us(), branch_us);
        assert_eq!(
            held.request.hold_inputs.keys().copied().collect::<Vec<_>>(),
            [hold]
        );
        let report = serde_json::to_value(held.report).unwrap();
        for (command, effect) in [(normal, opener), (hold, branch)] {
            assert!(
                packets(&report, &format!("GE_Player_Zankou_{effect}_Damage"))
                    .iter()
                    .any(|hit| hit["command_index"] == command)
            );
        }
    }
    for (rotation, diagnostic, commands) in [
        ("zankou attack[hold=199999us];", "at least 200ms", 0),
        (
            "zankou attack:2; zankou attack[hold=200ms];",
            "Normal1 or Normal2",
            2,
        ),
    ] {
        let failed = run_source(rotation);
        assert!(!failed.report.execution_completed);
        assert!(failed.report.halt_diagnostic.unwrap().contains(diagnostic));
        assert_eq!(failed.request.actions.len(), commands);
    }
}

#[test]
fn secondary_inputs_earn_riposte_plunge_and_support_through_shared_admission() {
    let source="options stop=victory crit=fixed stamina_capacity=200 initial_stamina=200 stamina_use_efficiency%=1 stamina_recovery_rate=0;
        zankou char lvl=80/80 awakening=0 talent=1,1,1 qte=1;
        target hp=100000000 def=0 resist%=0; target hp=100000000 def=0 resist%=0;
        active zankou; zankou dash[critical=true]; zankou attack; wait(0);
        zankou jump; zankou plunge[airtime=500ms,height_bonus%=1/2]; zankou attack;";
    let result = crate::simulation::PreparedSourceScenario::new(
        source,
        Default::default(),
        &Default::default(),
    )
    .unwrap()
    .run(42)
    .unwrap();
    assert!(
        result.report.execution_completed,
        "{:?}",
        result.report.halt_diagnostic
    );
    super::assert_native_replay(&result);
    let report = serde_json::to_value(&result.report).unwrap();
    assert_eq!(
        all_packets(&report, "GE_Player_Zankou_PerfectEvadeAttack_Damage").len(),
        2
    );
    assert_eq!(
        packets(&report, "GE_Player_Zankou_PerfectEvadeAttack_Damage")[0]["time_us"],
        1_180_713
    );
    assert_eq!(
        packets(&report, "GE_Player_Zankou_AirAttack_Damage")[0]["time_us"],
        2_283_462
    );
    assert_eq!(report["combat_stamina"]["total_spent"], "15/1");
    let support = "options stop=victory crit=fixed;
        mint char lvl=80/80 awakening=0 talent=1,1,1 qte=1 start_cycle=100;
        zankou char lvl=80/80 awakening=0 talent=1,1,1 qte=1;
        target hp=100000000 def=0 resist%=0; active mint; zankou swap;";
    let result = crate::simulation::PreparedSourceScenario::new(
        support,
        Default::default(),
        &Default::default(),
    )
    .unwrap()
    .run(42)
    .unwrap();
    assert!(
        result.report.execution_completed,
        "{:?}",
        result.report.halt_diagnostic
    );
    super::assert_native_replay(&result);
    let report = serde_json::to_value(&result.report).unwrap();
    assert_eq!(
        packets(&report, "GE_Player_Zankou_QTE_Damage")[0]["time_us"],
        791_367
    );
    let unearned = source.replace(
        "zankou dash[critical=true]; zankou attack; wait(0);\n        zankou jump;",
        "",
    );
    let failed = crate::simulation::PreparedSourceScenario::new(
        &unearned,
        Default::default(),
        &Default::default(),
    )
    .unwrap()
    .run(42)
    .unwrap();
    assert!(!failed.report.execution_completed);
    assert!(failed.report.hit_receipts.is_empty());
}

#[test]
fn ordinary_dodge_and_critical_dodge_use_their_own_input_gates() {
    let prefix = "options stop=victory crit=fixed stamina_capacity=100 initial_stamina=100 stamina_use_efficiency%=1 stamina_recovery_rate=0;
        zankou char lvl=80/80 awakening=0 talent=1,1,1 qte=1;
        target hp=100000000 def=0 resist%=0; active zankou;";
    for (rotation, gate, packet) in [
        ("dash; zankou attack;", 383_193, Some("Melee1")),
        ("dash[back=true]; zankou attack;", 382_595, Some("Melee1")),
        ("dash[back=true]; zankou jump;", 164_091, None),
        ("dash[back=true,critical=true]; zankou jump;", 0, None),
        ("dash; zankou skill;", 0, Some("Skill2")),
        (
            "dash[critical=true]; zankou skill; zankou attack;",
            333_754,
            Some("Skill2"),
        ),
    ] {
        let source = format!("{prefix} zankou {rotation}");
        let result = crate::simulation::PreparedSourceScenario::new(
            &source,
            Default::default(),
            &Default::default(),
        )
        .unwrap()
        .run(42)
        .unwrap();
        assert!(result.report.execution_completed, "{:?}", result.diagnostic);
        assert_eq!(result.request.actions[1].timestamp_us(), gate, "{rotation}");
        if let Some(packet) = packet {
            let first = &result.report.hit_receipts[0];
            assert_eq!(
                result
                    .report
                    .hit_metadata(first)
                    .unwrap()
                    .packet
                    .damage_effect_id,
                format!("GE_Player_Zankou_{packet}_Damage")
            );
        }
        assert!(
            result.report.hit_receipts.iter().all(|hit| {
                result
                    .report
                    .hit_metadata(hit)
                    .unwrap()
                    .packet
                    .damage_effect_id
                    != "GE_Player_Zankou_PerfectEvadeAttack_Damage"
            }),
            "{rotation}"
        );
        super::assert_native_replay(&result);
    }
}

#[test]
fn held_attacks_continue_the_chain_until_the_two_second_idle_boundary() {
    for (entry, next_packet, first_packet, next_at) in [
        (
            "",
            "GE_Player_Zankou_Melee5_Damage",
            "GE_Player_Zankou_Melee1_Damage",
            2_145_781,
        ),
        (
            "zankou skill;",
            "GE_Player_Zankou_MagicMelee3_Damage",
            "GE_Player_Zankou_MagicMelee1_Damage",
            3_502_656,
        ),
    ] {
        for (pause, expected) in [
            ("", next_packet),
            ("wait(2);", next_packet),
            ("wait(2.000001);", first_packet),
        ] {
            let rotation = format!("{entry} zankou attack[hold=0.2]; {pause} zankou attack;");
            let req = request(1, 1, 20, &rotation);
            let report = run(&req);
            assert_eq!(report["execution_completed"], true, "{rotation}");
            let last_command = req.actions.len() - 1;
            if pause.is_empty() {
                assert_eq!(req.actions[last_command].timestamp_us(), next_at);
            }
            let first_hit = report["hit_receipts"]
                .as_array()
                .unwrap()
                .iter()
                .find(|hit| hit["command_index"] == last_command && hit["target_index"] == 0)
                .unwrap();
            assert_eq!(
                crate::simulation::tests::support::hit_metadata(&report, first_hit)["packet"]["damage_effect_id"],
                expected,
                "{rotation}"
            );
        }
    }
}
