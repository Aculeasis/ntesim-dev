use super::*;
use crate::simulation::tests::support::run_completed;
use serde_json::json;

fn gift_source(technique: &str, rotation: &str) -> String {
    format!(
        "options stop=victory crit=fixed;
        lacrimosa char lvl=80/80 awakening=0 talent=1,8,1,1
            +params=[start_energy=0, technique={technique}];
        mint char lvl=80/80 awakening=0 talent=1 start_energy=0;
        target hp=100000000 def=0 resist%=0 break_gauge=100 max_break_gauge=100 broken_duration=5s;
        target hp=100000000 def=0 resist%=0 break_gauge=100 max_break_gauge=100 broken_duration=5s;
        {rotation}"
    )
}

fn run_gift(technique: &str, rotation: &str) -> SourceScenarioReport {
    let result = PreparedSourceScenario::new(
        &gift_source(technique, rotation),
        Default::default(),
        &Default::default(),
    )
    .unwrap()
    .run(42)
    .unwrap();
    assert!(
        result.report.success && result.report.execution_completed,
        "{technique}: {:?}; {:?}",
        result.diagnostic,
        result.report.halt_diagnostic
    );
    super::assert_native_replay(&result);
    result
}

#[test]
fn lacrimosa_gift_uses_native_skill_packets_and_causal_resource_totals() {
    for (name, effect, rate, times, area, energy) in [
        (
            "tomato",
            "GE_boss_018_act019_Steal_Dmg_BP",
            "107/250",
            &[
                (1_379_437, 6),
                (1_561_366, 6),
                (1_702_479, 4),
                (2_131_980, 6),
                (2_362_177, 6),
                (2_543_490, 4),
            ][..],
            false,
            6,
        ),
        (
            "tome",
            "GE_Boss_09_act08_Steal_Dmg_BP",
            "3119/500",
            &[(1_383_920, 1), (2_262_068, 1)],
            true,
            6,
        ),
        (
            "swallow",
            "GE_boss_08_act11_Steal_Dmg01_BP",
            "5107/1000",
            &[(1_198_178, 1), (2_409_996, 1)],
            true,
            6,
        ),
        (
            "arachne",
            "GE_boss_10_act03_Dmg02_Steal_BP",
            "8741/1000",
            &[(1_553_168, 1)],
            true,
            6,
        ),
        (
            "rider",
            "GE_boss_13_act01_Dmg01_Steal_BP",
            "2331/500",
            &[(453_643, 1)],
            true,
            3,
        ),
    ] {
        let result = run_gift(
            "morning",
            &format!("set lacrimosa.params.technique = {name}; active lacrimosa; lacrimosa skill;"),
        );
        let hits = &result.report.hit_receipts;
        let hit_times = times
            .iter()
            .flat_map(|&(time, count)| std::iter::repeat_n(time, count))
            .collect::<Vec<_>>();
        assert_eq!(
            hits.len(),
            hit_times.len() * if area { 2 } else { 1 },
            "{name}"
        );
        for target in 0..if area { 2 } else { 1 } {
            assert_eq!(
                hits.iter()
                    .filter(|hit| hit.target_index == target)
                    .map(|hit| hit.time_us)
                    .collect::<Vec<_>>(),
                hit_times,
                "{name}"
            );
        }
        for hit in hits {
            assert_eq!(
                result
                    .report
                    .hit_metadata(hit)
                    .unwrap()
                    .packet
                    .damage_effect_id,
                effect
            );
            assert_eq!(serde_json::to_value(hit).unwrap()["scaling_rate"], rate);
        }
        let switched = run_gift(
            name,
            "active lacrimosa; lacrimosa skill; mint swap; wait(6s);",
        );
        assert_eq!(switched.request.actions[1].timestamp_us(), 0, "{name}");
        assert_eq!(switched.report.hit_receipts.len(), hits.len(), "{name}");
        for (off_field, on_field) in switched.report.hit_receipts.iter().zip(hits) {
            assert_eq!(off_field.time_us, on_field.time_us, "{name}");
            assert_eq!(off_field.target_index, on_field.target_index, "{name}");
            assert_eq!(
                switched
                    .report
                    .hit_metadata(off_field)
                    .unwrap()
                    .packet
                    .damage_effect_id,
                result
                    .report
                    .hit_metadata(on_field)
                    .unwrap()
                    .packet
                    .damage_effect_id,
                "{name}"
            );
            assert_eq!(
                (off_field.actor_index, off_field.command_index),
                (0, Some(0)),
                "{name}"
            );
        }
        let owner = &result.report.final_actor_states[0];
        assert_eq!(owner.granted_energy, energy, "{name}");
        assert_eq!(
            owner.cycle.as_ref().unwrap().granted,
            if energy == 6 { 8 } else { 4 },
            "{name}"
        );
        for (index, target) in result.report.final_target_states.iter().enumerate() {
            let gauge = match (index, area, energy) {
                (1, false, _) => "100/1",
                (_, _, 3) => "497/5",
                _ => "494/5",
            };
            assert_eq!(
                serde_json::to_value(target).unwrap()["break_state"]["gauge"],
                gauge
            );
        }
        assert!(
            serde_json::to_value(&result.report).unwrap()["buff_catalog"]
                .as_array()
                .unwrap()
                .iter()
                .any(|entry| {
                    entry["id"] == "lacrimosa.devilish_gift_atk"
                        && entry["stat_modifiers"]["atk_add"] == "200/1"
                })
        );
    }
}

#[test]
fn lacrimosa_morning_tomato_can_swap_early_on_both_casts() {
    let result = run_gift(
        "morning",
        "active lacrimosa; lacrimosa skill; mint swap; wait(2s); lacrimosa swap;
        lacrimosa attack:5;
        if !.lacrimosa.skill.ready || .lacrimosa.skill.cd!=0 {let assertion_failure=1/0;}
        lacrimosa skill; mint swap; wait(2s);
        if .lacrimosa.skill.ready || .lacrimosa.skill.cd+.time!=16 {let assertion_failure=1/0;}",
    );
    let skills: Vec<_> = result.request.actions.iter().enumerate().filter(|(_, action)| {
        matches!(action, GameActionCommand::InvokeAbility {ability_id, ..} if ability_id == "GA_Lacrimosa_Skill")
    }).collect();
    assert_eq!(skills.len(), 2);
    for (command, cast) in skills {
        assert_eq!(
            result.request.actions[command + 1].timestamp_us() - cast.timestamp_us(),
            0
        );
        assert!(
            result
                .report
                .hit_receipts
                .iter()
                .any(|hit| hit.command_index == Some(command) && hit.actor_index == 0)
        );
    }
}

#[test]
fn copied_tome_can_be_interrupted_after_departure_between_volleys() {
    let result = run_gift(
        "tome",
        "interrupt lacrimosa at=1.5s; active lacrimosa; lacrimosa skill; mint swap; wait(4);",
    );
    assert_eq!(result.report.hit_receipts.len(), 2);
    assert!(
        result
            .report
            .hit_receipts
            .iter()
            .all(|hit| hit.time_us == 1_383_920)
    );
    assert_eq!(
        result.report.interrupt_receipts[0].cancelled_hit_deliveries,
        2
    );
}

#[test]
fn copied_forms_reject_early_returns_at_the_press_and_allow_the_boundary() {
    for (name, until_us) in [
        ("tomato", 3_350_000u64),
        ("tome", 3_893_333),
        ("swallow", 3_230_000),
        ("arachne", 2_796_467),
        ("rider", 1_300_000),
    ] {
        for input in ["swap", "attack"] {
            let script = |at| {
                gift_source(
                    name,
                    &format!(
                        "active lacrimosa; lacrimosa skill; mint swap; delay({at}us); lacrimosa {input}; wait(2s);"
                    ),
                )
            };
            let early = super::support::run_exported_source(&script(until_us - 1));
            let rejected = early.report.rejected_action.as_ref().unwrap();
            assert!(!early.report.execution_completed);
            assert_eq!(rejected.time_us, until_us - 1);
            assert!(
                matches!(rejected.reason, GameAdmissionReason::Cooldown { until_us: deadline } if deadline == until_us)
            );
            assert_eq!(
                early
                    .report
                    .trace
                    .iter()
                    .filter(|e| e.event_kind == "switch_actor")
                    .count(),
                1
            );
            super::assert_native_replay(&early);

            let ready = super::support::run_exported_source(&script(until_us));
            super::support::assert_completed_source(&ready);
            assert_eq!(ready.request.actions[2].timestamp_us(), until_us);
        }
    }
}

#[test]
fn copied_form_reentry_respects_a_late_exit_and_a_queued_rider_slam() {
    for (name, cast, until_us) in [
        ("tomato", "skill; delay(3s);", 3_900_000),
        ("rider", "skill, attack;", 2_966_667),
    ] {
        let source = gift_source(
            name,
            &format!(
                "active lacrimosa; lacrimosa {cast} mint swap; wait_until({}us); lacrimosa swap;",
                until_us - 1
            ),
        );
        let result = super::support::run_exported_source(&source);
        let failure = result.report.rejected_action.as_ref().unwrap();
        assert_eq!(failure.time_us, until_us - 1);
        assert!(
            matches!(failure.reason, GameAdmissionReason::Cooldown { until_us: end } if end == until_us)
        );
        super::assert_native_replay(&result);
    }
}

#[test]
fn tomato_missiles_continue_through_hotoris_cinematic_and_active_stop() {
    let source = gift_source(
        "tomato",
        "active lacrimosa; wait_until(26); lacrimosa skill; hotori burst; wait(2s);",
    )
    .replace("mint char", "hotori char");
    let run = super::support::run_exported_source(&source);
    super::support::assert_completed_source(&run);
    let pauses = run.report.timer_pauses.as_ref().unwrap();
    assert_eq!(pauses.len(), 2);
    let hits: Vec<_> = run
        .report
        .hit_receipts
        .iter()
        .filter(|h| h.actor_index == 0)
        .map(|h| h.time_us - 26_000_000)
        .collect();
    assert_eq!(hits.len(), 32);
    assert_eq!(hits[0], 1_379_437);
    assert_eq!(hits[31], 2_543_490);
    assert!(pauses[1].start_absolute_us < 26_000_000 + hits[31]);
    assert!(pauses[1].end_absolute_us > 26_000_000 + hits[31]);
    super::assert_native_replay(&run);
}

#[test]
fn lacrimosa_tomato_gift_survives_the_swap_and_ally_skill() {
    let result = run_gift(
        "tomato",
        "active lacrimosa; lacrimosa skill; mint swap, skill; wait(10);",
    );
    assert_eq!(result.occurrences[0].completed_us, Some(0));
    assert_eq!(result.request.actions[1].timestamp_us(), 0);
    let ally_skill = result.request.actions[2].timestamp_us();
    let missiles: Vec<_> = result
        .report
        .hit_receipts
        .iter()
        .filter(|hit| {
            result
                .report
                .hit_metadata(hit)
                .unwrap()
                .packet
                .damage_effect_id
                == "GE_boss_018_act019_Steal_Dmg_BP"
        })
        .collect();
    assert_eq!(missiles.len(), 32);
    assert!(
        missiles
            .iter()
            .all(|hit| hit.actor_index == 0 && hit.time_us > ally_skill)
    );
}

#[test]
fn lacrimosa_rider_requires_normal_input_and_sleep_in_returns_to_morning_tomato() {
    let result = run_gift(
        "rider",
        "active lacrimosa; lacrimosa skill, attack; lacrimosa attack:5, skill;
        wait_until(16.230524); lacrimosa skill;",
    );
    assert_eq!(result.occurrences[0].completed_us, Some(498_921));
    let slam: Vec<_> = result
        .report
        .hit_receipts
        .iter()
        .filter(|hit| {
            result
                .report
                .hit_metadata(hit)
                .unwrap()
                .packet
                .damage_effect_id
                == "GE_boss_13_act01_Dmg02_Steal_BP"
        })
        .collect();
    assert_eq!(slam.len(), 2);
    assert!(slam.iter().all(|hit| hit.time_us == 2_053_178
        && serde_json::to_value(hit).unwrap()["scaling_rate"] == "2331/500"));
    let skills: Vec<_> = result
        .request
        .actions
        .iter()
        .filter_map(|command| match command {
            GameActionCommand::InvokeAbility {
                ability_id,
                damage_effect_id,
                timestamp_us,
                ..
            } if ability_id == "GA_Lacrimosa_Skill" => {
                Some((*timestamp_us, damage_effect_id.as_str()))
            }
            _ => None,
        })
        .collect();
    assert_eq!(skills.len(), 4);
    assert_eq!(skills[2].1, "GE_Player_Lacrimosa_Skill1_Damage");
    assert!(skills[2].0 < 16_000_000);
    assert_eq!(skills[3], (16_230_524, "GE_boss_13_act01_Dmg01_Steal_BP"));
}

#[test]
fn lacrimosa_rider_slam_does_not_count_as_another_skill_for_allies() {
    let result = super::support::run_completed_source(
        "options duration=24 crit=fixed;
        zero char lvl=80/80 awakening=[] talent=8 start_energy=100;
        zero add weapon=fork_time refine=1;
        lacrimosa char lvl=80/80 awakening=[] talent=8
            +params=[start_energy=0, technique=rider];
        iroi char lvl=80/80 awakening=[2] talent=8;
        target hp=1000000000 def=0 resist%=0;
        active zero; zero skill; wait_until(4.501079); lacrimosa swap;
        lacrimosa skill, attack; wait_until(10); zero swap;
        zero burst; wait(26);",
    );
    // Spin grants one stack. The optional Normal is admitted at 5s, just as
    // Iroi A2 becomes ready again. Only the two Zero casts trigger assists.
    let bonus = result
        .report
        .buff_catalog
        .iter()
        .find(|buff| buff.id == "marching_beyond_time.ultimate_crit")
        .unwrap();
    assert_eq!(
        bonus.stat_modifiers["ultimate_crit_damage_bonus"],
        Ratio {
            numerator: 8,
            denominator: 25
        }
    );
    let assists: Vec<_> = result
        .report
        .trace
        .iter()
        .filter(|event| event.event_kind == "iroi_a2_assist")
        .map(|event| event.time_us)
        .collect();
    assert!(
        matches!(assists.as_slice(), [first, second] if *first < 5_000_000 && *second > 10_000_000)
    );
    super::assert_native_replay(&result);
}

#[test]
fn lacrimosa_rider_stops_accepting_slam_before_spin_recovery() {
    let press = |delay| {
        gift_source(
            "rider",
            &format!("active lacrimosa; lacrimosa skill; delay({delay}); lacrimosa attack;"),
        )
    };
    for (delay, accepted) in [("0.604367", true), ("0.604368", false)] {
        let result =
            PreparedSourceScenario::new(&press(delay), Default::default(), &Default::default())
                .unwrap()
                .run(42)
                .unwrap();
        assert_eq!(result.report.execution_completed, accepted);
        assert_eq!(
            result.report.hit_receipts.iter().any(|hit| {
                result
                    .report
                    .hit_metadata(hit)
                    .unwrap()
                    .packet
                    .damage_effect_id
                    == "GE_boss_13_act01_Dmg02_Steal_BP"
                    && hit.time_us == 2_053_178
            }),
            accepted
        );
        super::assert_native_replay(&result);
    }
}

#[test]
fn lacrimosa_technique_configuration_rejects_live_and_unknown_values() {
    for (technique, rotation, message) in [
        ("bogus", "active lacrimosa;", "Unknown Lacrimosa technique"),
        (
            "tome",
            "active lacrimosa; wait(0); set lacrimosa.params.technique = rider;",
            "before rotation",
        ),
        (
            "tome",
            "active lacrimosa; if false { set lacrimosa.params.technique = rider; }",
            "before rotation",
        ),
    ] {
        let outcome = PreparedSourceScenario::new(
            &gift_source(technique, rotation),
            Default::default(),
            &Default::default(),
        );
        assert!(
            outcome
                .err()
                .is_some_and(|errors| format!("{errors:?}").contains(message)),
            "{rotation}"
        );
    }
}

#[test]
fn source_lacrimosa_sleep_in_preserves_two_ordinary_deadlines_and_continuing_state() {
    let source = include_str!("../../../../../examples/lacrimosa-sleep-in.nte");
    let prepared =
        PreparedSourceScenario::new(source, Default::default(), &Default::default()).unwrap();
    let prepared = PreparedSourceScenario::from_export(
        &serde_json::from_slice(&serde_json::to_vec(&prepared.export()).unwrap()).unwrap(),
        &Default::default(),
    )
    .unwrap();
    let result = prepared.run(42).unwrap();
    assert!(
        result.report.success && result.report.execution_completed,
        "success={} completed={} {:?}; {:?}",
        result.report.success,
        result.report.execution_completed,
        result.diagnostic,
        result.report.halt_diagnostic
    );
    super::assert_native_replay(&result);
    let skills: Vec<_> = result
        .request
        .actions
        .iter()
        .filter_map(|command| {
            if let GameActionCommand::InvokeAbility {
                timestamp_us,
                ability_id,
                ..
            } = command
                && ability_id == "GA_Lacrimosa_Skill"
            {
                Some(*timestamp_us)
            } else {
                None
            }
        })
        .collect();
    assert_eq!(skills, [0, 4_502_333, 16_000_000, 20_502_333]);
    assert!(result.report.final_actor_states[0].granted_energy > 0);
}

#[test]
fn source_lacrimosa_sleep_in_counts_sections_once_and_expires_unused_permission() {
    // The Skill follow-up selects N5, whose AnySkill gate is at 1,482,908 us.
    // A counted loop starts its first Normal at the 586,500 us gate.
    // Only a wait before the loop requests the full 1,200,000 us recovery.
    for (level, actions, ready_at, rejected_at) in [
        (
            "80/80",
            "lacrimosa skill; repeat 4 {lacrimosa attack; wait(0);} lacrimosa skill;",
            16_000_000,
            4_469_408,
        ),
        (
            "80/80",
            "lacrimosa skill; wait(0); repeat 4 {lacrimosa attack; wait(0);} lacrimosa skill;",
            16_000_000,
            5_082_908,
        ),
        (
            "80/80",
            "lacrimosa skill; repeat 5 {lacrimosa attack; wait(0);} lacrimosa skill;
            repeat 5 {lacrimosa attack; wait(0);} lacrimosa skill;",
            16_000_000,
            11_107_752,
        ),
        (
            "80/80",
            "lacrimosa skill; lacrimosa attack:5; wait_until(16); lacrimosa skill, skill;",
            32_000_000,
            17_200_000,
        ),
        (
            "80/80",
            "lacrimosa skill; repeat 4 {lacrimosa attack; wait(0);}
            mint swap; wait(2); lacrimosa swap, attack, skill;",
            16_000_000,
            7_269_408,
        ),
        (
            "50/50",
            "lacrimosa skill; repeat 5 {lacrimosa attack; wait(0);} lacrimosa skill;",
            16_000_000,
            5_553_876,
        ),
    ] {
        let source = format!(
            "options duration=50 crit=random;
            lacrimosa char lvl={level} awakening=0 talent=1;
            mint char lvl=80/80 awakening=0 talent=1;
            target hp=100000000 def=1080 resist%=0;
            target hp=100000000 def=1080 resist%=0;
            active lacrimosa; {actions}"
        );
        let result = PreparedSourceScenario::new(&source, Default::default(), &Default::default())
            .unwrap()
            .run(42)
            .unwrap();
        assert!(
            !result.report.success && !result.report.execution_completed,
            "{actions}"
        );
        let rejected = result.report.rejected_action.as_ref().unwrap();
        assert_eq!(rejected.time_us, rejected_at, "{actions}");
        assert!(
            matches!(rejected.reason, GameAdmissionReason::Cooldown { until_us } if until_us==ready_at)
        );
        super::assert_native_replay(&result);
    }
}

#[test]
fn lacrimosa_broken_nightmare_without_discord_does_not_trigger_passive() {
    let source = include_str!("../../../../../examples/bohemian-rose-break-cycles.nte");
    let request = crate::dsl::compiler::compile_scenario(source, Default::default())
        .unwrap()
        .request;
    let report = run_completed(&request);
    let hits = report["hit_receipts"].as_array().unwrap();
    assert!(
        hits.iter()
            .any(|hit| crate::simulation::tests::support::hit_metadata(&report, hit)["packet"]["damage_effect_id"] == "GE_Player_Lacrimosa_Blood_Damage"),
        "Nightmare DoT must still tick on Broken targets"
    );
    assert_eq!(
        hits.iter()
            .filter(|hit| crate::simulation::tests::support::hit_metadata(&report, hit)["packet"]["damage_effect_id"] == "GE_Player_Lacrimosa_AnHunZhouTwo_Damage")
            .count(),
        0,
        "Broken targets without Discord must not trigger Tomato Banquet passive"
    );
}

#[test]
fn lacrimosa_passive_triggers_only_on_discord_against_an_already_broken_target() {
    let mut req = super::reactions::request(&[
        (0, "character:1003", 100, 0), // Sakiri (Incantation)
        (1, "character:1004", 100, 0), // Lacrimosa (Chaos)
        (2, "character:1020", 100, 0), // Haniel (Psyche)
    ]);
    req.relative_duration_us = 10_000_000;
    req.targets[0].hp_max = 1_000_000_000;
    req.targets[0].hp_current = 1_000_000_000;
    req.targets[0].break_profile = Some(crate::simulation::GameTargetBreakProfileConfig {
        capacity: Ratio {
            numerator: 100,
            denominator: 1,
        },
        current_gauge: Ratio {
            numerator: 100,
            denominator: 1,
        },
        broken_duration_us: 2_000_000,
        discord_fraction: Some(Ratio {
            numerator: 1,
            denominator: 5,
        }),
    });
    req.actions = vec![
        super::support::switch(0, 1),
        super::support::switch(1_000_000, 2),
    ];

    let intact = run_game_scenario(&req, &ExecutionLimits::default()).unwrap();
    assert_eq!(intact["execution_completed"], true);
    let passive_effect = "GE_Player_Lacrimosa_AnHunZhouTwo_Damage";
    assert!(
        !intact["hit_receipts"]
            .as_array()
            .unwrap()
            .iter()
            .any(|hit| { crate::simulation::tests::support::hit_metadata(&intact, hit)["packet"]["damage_effect_id"] == passive_effect })
    );
    assert!(
        intact["trace"]
            .as_array()
            .unwrap()
            .iter()
            .any(|event| { event["event_kind"] == "reaction_discord_triggered" })
    );

    req.targets[0]
        .break_profile
        .as_mut()
        .unwrap()
        .discord_fraction = Some(Ratio::one());
    let newly_broken = run_game_scenario(&req, &ExecutionLimits::default()).unwrap();
    assert_eq!(newly_broken["execution_completed"], true);
    assert!(
        newly_broken["trace"]
            .as_array()
            .unwrap()
            .iter()
            .any(|event| {
                event["event_kind"] == "target_broken" && event["time_us"] == 1_708_202
            })
    );
    assert!(
        !newly_broken["hit_receipts"]
            .as_array()
            .unwrap()
            .iter()
            .any(|hit| { crate::simulation::tests::support::hit_metadata(&newly_broken, hit)["packet"]["damage_effect_id"] == passive_effect })
    );

    req.actions.insert(
        1,
        GameActionCommand::TargetGauge {
            timestamp_us: 500_000,
            target_index: 0,
            gauge: Ratio::zero(),
        },
    );
    let report = run_completed(&req);
    let passive_hits = report["hit_receipts"]
        .as_array()
        .unwrap()
        .iter()
        .filter(|hit| crate::simulation::tests::support::hit_metadata(&report, hit)["packet"]["damage_effect_id"] == passive_effect)
        .collect::<Vec<_>>();
    assert_eq!(
        passive_hits.len(),
        1,
        "Tomato Banquet must trigger exactly once on Discord reaction"
    );
    let hit = passive_hits[0];
    assert_eq!(
        hit["actor_index"], 1,
        "Lacrimosa is the owner of Tomato Banquet damage"
    );
    assert_eq!(
        hit["scaling_rate"],
        json!("4/1"),
        "Tomato Banquet scales at 400% ATK"
    );
    let origin =
        &report["autonomous_events"][hit["autonomous_event_index"].as_u64().unwrap() as usize];
    assert_eq!(origin["ability_id"], "GA_lacrimosa_Passive_1");
}

#[test]
fn public_lacrimosa_skill_activates_all_target_nightmare_without_equipped_or_test_injection() {
    let source = "options duration=20 crit=fixed;
        lacrimosa char lvl=80/80 awakening=0 talent=8,1,1,1;
        target hp=10000000 def=0 resist%=0; target hp=10000000 def=0 resist%=0;
        active lacrimosa; lacrimosa skill;";
    let mut req = crate::dsl::compiler::compile_scenario(source, Default::default())
        .unwrap()
        .request;
    // Isolate the public activation/recipient binding with an independent
    // fixed-ATK oracle. No model declarations or synthetic statuses are added.
    let stats = &mut req.actors[0].static_stats;
    stats.atk = Ratio {
        numerator: 1000,
        denominator: 1,
    };
    stats.base_atk = 1000;
    stats.crit_damage_bonus = Ratio::zero();
    stats.damage_bonus = Ratio::zero();
    stats.elemental_bonus = Ratio::zero();
    let report = run_completed(&req);
    let hits = report["hit_receipts"].as_array().unwrap();
    let blood: Vec<_> = hits
        .iter()
        .filter(|hit| crate::simulation::tests::support::hit_metadata(&report, hit)["packet"]["damage_effect_id"] == "GE_Player_Lacrimosa_Blood_Damage")
        .collect();
    assert_eq!(blood.len(), 28);
    for target in [0, 1] {
        let first = blood
            .iter()
            .find(|hit| hit["target_index"] == target)
            .unwrap();
        // Normal8 .103 * five stacks * ATK1000 = 515. Skill1's talent
        // coordinate must not substitute Normal1's .060 (which gives 300).
        assert_eq!(first["non_crit_damage"], json!("515/1"));
        assert_eq!(first["time_us"], 1_000_000);
        assert!(hits.iter().any(|hit| crate::simulation::tests::support::hit_metadata(&report, hit)["packet"]["damage_effect_id"]
            == "GE_Player_Lacrimosa_Skill1_Damage"
            && hit["target_index"] == target));
    }
}

#[test]
fn public_lacrimosa_projectiles_apply_one_nightmare_stack_each() {
    let source = "options duration=20 crit=fixed; lacrimosa char lvl=80/80 awakening=0 talent=1; target hp=10000000 def=0 resist%=0; target hp=10000000 def=0 resist%=0; active lacrimosa; lacrimosa attack; wait_until(1.2); lacrimosa attack;";
    let mut request = crate::dsl::compiler::compile_scenario(source, Default::default())
        .unwrap()
        .request;
    request.actors[0].static_stats.atk = Ratio {
        numerator: 1000,
        denominator: 1,
    };
    let report = run_game_scenario(&request, &ExecutionLimits::default()).unwrap();
    let ticks = report["hit_receipts"]
        .as_array()
        .unwrap()
        .iter()
        .filter(|hit| crate::simulation::tests::support::hit_metadata(&report, hit)["packet"]["damage_effect_id"] == "GE_Player_Lacrimosa_Blood_Damage")
        .collect::<Vec<_>>();
    // Each explosion reaches both dummies. One stack from Normal 1
    // and three from Normal 2 produce the same two ticks on each.
    for target in [0, 1] {
        let mut train = ticks.iter().filter(|hit| hit["target_index"] == target);
        assert_eq!(train.next().unwrap()["non_crit_damage"], "60/1");
        assert_eq!(train.next().unwrap()["non_crit_damage"], "240/1");
    }
}

#[test]
fn lacrimosa_normal_guard_sees_the_earned_morning_tomato_finisher() {
    for (technique, wait, presses) in [
        ("morning", "", 1),
        ("morning", "wait(1200ms);", 5),
        ("tomato", "", 5),
    ] {
        let result = support::run_completed_source(&format!(
            "options strict=false duration=15;
             lacrimosa char lvl=80/80 awakening=[] talent=8 +params=[technique={technique}];
             target lvl=80 hp=1000000000 resist%=0.2 boss=true;
             active lacrimosa; lacrimosa burst; lacrimosa skill; {wait}
             if .lacrimosa.normal == 5 {{ lacrimosa attack; }} else {{ lacrimosa attack:5; }}
             if .lacrimosa.normal != 1 {{ lacrimosa attack; }}
             wait(.duration);"
        ));
        let normals = result.request.actions.iter().filter(|action| {
            matches!(action, GameActionCommand::InvokeAbility { ability_id, .. } if ability_id == "GA_Lacrimosa_Melee")
        });
        assert_eq!(normals.count(), presses, "{technique} {wait}");
        assert_native_replay(&result);
    }
}

#[test]
fn lacrimosa_morning_tomato_followup_uses_the_fifth_section_before_expiry() {
    for (wait, world_time, attack) in [
        ("", 586_500, "Melee5"),
        ("wait_until(1.471369);", 1_471_369, "Melee5"),
        ("wait_until(1.471370);", 1_471_370, "Melee1"),
        ("elyms burst;", 0, "Melee5"),
        ("elyms burst; delay(999999us);", 999_999, "Melee5"),
        ("elyms burst; delay(1s);", 1_000_000, "Melee1"),
        (
            "delay(200ms); elyms burst; delay(999999us);",
            1_199_999,
            "Melee5",
        ),
        ("delay(200ms); elyms burst; delay(1s);", 1_200_000, "Melee1"),
        (
            "delay(500ms); elyms burst; delay(971370us);",
            1_471_370,
            "Melee1",
        ),
    ] {
        let source = format!(
            "options stop=victory crit=fixed;
            lacrimosa char lvl=80/80 awakening=[] talent=1;
            elyms char lvl=80/80 awakening=[] talent=8 start_energy=100;
            target hp=100000000 def=0 resist%=0; active lacrimosa;
            lacrimosa skill; {wait} lacrimosa attack;"
        );
        let result = PreparedSourceScenario::new(&source, Default::default(), &Default::default())
            .unwrap()
            .run(42)
            .unwrap();
        assert!(result.report.execution_completed, "{:?}", result.diagnostic);
        let normal = result.request.actions.iter().find(|action| {
            matches!(action, GameActionCommand::InvokeAbility { ability_id, .. } if ability_id == "GA_Lacrimosa_Melee")
        });
        let paused: u64 = result
            .report
            .timer_pauses
            .iter()
            .flatten()
            .map(|pause| pause.end_absolute_us - pause.start_absolute_us)
            .sum();
        assert_eq!(
            normal.map(GameActionCommand::timestamp_us),
            Some(world_time + paused),
            "{wait}"
        );
        assert!(result.report.hit_receipts.iter().any(|hit| {
            result
                .report
                .hit_metadata(hit)
                .unwrap()
                .packet
                .damage_effect_id
                == format!("GE_Player_Lacrimosa_{attack}_Damage")
        }));
        super::assert_native_replay(&result);
    }
}

#[test]
fn lacrimosa_source_inputs_use_the_normal_chain_and_ordinary_evade_gates() {
    let result = run_gift(
        "morning",
        "active lacrimosa; lacrimosa attack:5, dash, skill;",
    );
    let ranged = |command: usize| {
        let start = result.request.actions[command].timestamp_us();
        result
            .report
            .hit_receipts
            .iter()
            .filter(|hit| {
                hit.command_index == Some(command)
                    && hit.target_index == 0
                    && result
                        .report
                        .hit_metadata(hit)
                        .unwrap()
                        .packet
                        .damage_effect_id
                        .starts_with("GE_Player_Lacrimosa_Melee")
            })
            .map(|hit| hit.time_us - start)
            .collect::<Vec<_>>()
    };
    assert_eq!(ranged(1), [141_302; 3]);
    assert_eq!(ranged(3), [400_000, 450_000, 500_000, 950_000]);
    assert_eq!(ranged(4), [1_141_319]);
    let actions = &result.request.actions;
    assert_eq!(
        actions[4].timestamp_us() - actions[3].timestamp_us(),
        1_084_468
    );
    assert_eq!(actions[6].timestamp_us(), actions[5].timestamp_us());

    let result = run_gift("morning", "active lacrimosa; lacrimosa attack:4, dash;");
    let actions = &result.request.actions;
    assert_eq!(
        actions[4].timestamp_us() - actions[3].timestamp_us(),
        800_000
    );
}

#[test]
fn lacrimosa_source_burst_separates_cinematic_release_from_direct_swap() {
    for (setup, release, swap) in [
        ("", 3_983_503, 3_983_503),
        ("lacrimosa special;", 4_218_461, 4_678_198),
    ] {
        let source = format!(
            "options stop=victory crit=fixed;
            lacrimosa char lvl=80/80 awakening=[] talent=1 start_energy=120;
            mint char lvl=80/80 awakening=[] talent=1;
            target hp=100000000 def=0 resist%=0; active lacrimosa;
            {setup} lacrimosa burst; mint swap;"
        );
        let result = PreparedSourceScenario::new(&source, Default::default(), &Default::default())
            .unwrap()
            .run(42)
            .unwrap();
        assert!(result.report.execution_completed, "{:?}", result.diagnostic);
        let [.., burst, switched] = result.request.actions.as_slice() else {
            panic!("expected a Burst followed by a switch");
        };
        let contacts: Vec<_> = result
            .report
            .hit_receipts
            .iter()
            .filter(|hit| {
                result
                    .report
                    .hit_metadata(hit)
                    .unwrap()
                    .packet
                    .damage_effect_id
                    .starts_with("GE_Player_Lacrimosa_UltraSkill")
            })
            .map(|hit| hit.time_us - burst.timestamp_us())
            .collect();
        assert_eq!(contacts.len(), if setup.is_empty() { 5 } else { 10 });
        assert!(contacts.windows(2).all(|pair| pair[0] < pair[1]));
        assert!(contacts.last().unwrap() < &release);
        assert_eq!(switched.timestamp_us() - burst.timestamp_us(), swap);
        assert_eq!(
            result.report.absolute_elapsed_us - result.report.relative_elapsed_us,
            release
        );
        super::assert_native_replay(&result);

        let mut too_early = result.request.clone();
        too_early.input_time_contexts.clear();
        too_early
            .actions
            .last_mut()
            .unwrap()
            .set_timestamp_us(switched.timestamp_us() - 1);
        let report =
            crate::simulation::run_game_scenario_report(&too_early, &Default::default()).unwrap();
        assert!(report.rejected_action.is_some());
    }
}

#[test]
fn lacrimosa_support_delays_each_followup_once_across_connected_targets() {
    for (followup, time) in [
        ("adler swap;", 1_728_210),
        ("let completed = .time; adler swap;", 1_728_210),
        ("lacrimosa attack;", 1_660_612),
    ] {
        let source = format!(
            "options stop=victory crit=fixed;
            adler char lvl=80/80 awakening=[] talent=1 start_cycle=100;
            lacrimosa char lvl=80/80 awakening=[] talent=1;
            target hp=100000000 def=0 resist%=0; target hp=100000000 def=0 resist%=0;
            active adler; lacrimosa swap; {followup}"
        );
        let result = PreparedSourceScenario::new(&source, Default::default(), &Default::default())
            .unwrap()
            .run(42)
            .unwrap();
        assert!(result.report.execution_completed, "{:?}", result.diagnostic);
        let support: Vec<_> = result
            .report
            .hit_receipts
            .iter()
            .filter(|hit| {
                result
                    .report
                    .hit_metadata(hit)
                    .unwrap()
                    .packet
                    .damage_effect_id
                    == "GE_Player_Lacrimosa_QTE1_Damage"
            })
            .collect();
        assert_eq!(support.len(), 2);
        assert!(support.iter().all(|hit| hit.time_us == 930_483));
        assert_eq!(result.request.actions[1].timestamp_us(), time);
        super::assert_native_replay(&result);
    }
}

#[test]
fn lacrimosa_a5_recovers_off_field_and_replays_proportional_loss() {
    let result = support::run_completed_source(
        "options duration=6 crit=fixed;
        lacrimosa char lvl=80/80 awakening=[5] talent=1 start_hp%=0.1;
        elyms char lvl=80/80 awakening=0 talent=8 start_energy=100;
        target hp=100000000 def=0 resist%=0; active lacrimosa;
        lacrimosa skill; wait_until(2); elyms burst; wait(6);",
    );
    assert_eq!(result.report.healing_receipts.len(), 2);
    for heal in &result.report.healing_receipts {
        assert_eq!(
            (heal.source_actor_index, heal.recipient_actor_index),
            (0, 0)
        );
        assert!(heal.applied > 0);
    }
    let pauses = result.report.timer_pauses.as_ref().unwrap();
    assert_eq!(pauses.len(), 1);
    let paused = pauses[0].end_absolute_us - pauses[0].start_absolute_us;
    assert!(paused > 0);
    assert_eq!(
        result.report.healing_receipts[0].time_us,
        3_000_000 + paused
    );
    result.report.damage_analysis().unwrap();
    super::assert_native_replay(&result);

    let mut invalid = result.report;
    invalid.structural_hp_changes[0].source_actor_index = 1;
    assert!(
        invalid
            .damage_analysis()
            .unwrap_err()
            .contains("matching Blood hit")
    );
}

#[test]
fn lacrimosa_defeat_ends_nightmare_but_preserves_a5_max_hp_loss() {
    for awakening in ["5", "1,5"] {
        let result = support::run_completed_source(&format!(
            "options duration=6 crit=fixed;
            lacrimosa char lvl=80/80 awakening=[{awakening}] talent=1 start_hp%=0.1;
            mint char lvl=80/80 awakening=0 talent=1;
            target hp=100000000 def=0 resist%=0;
            incoming lacrimosa at=2 damage=999999;
            active lacrimosa; lacrimosa skill; mint swap; wait(6);"
        ));
        let report = &result.report;
        assert!(report.healing_receipts.is_empty());
        let [loss] = report.structural_hp_changes.as_slice() else {
            panic!("expected only the first Nightmare tick to reduce MaxHP");
        };
        let target = &report.final_target_states[0];
        assert_eq!(target.hp_max, loss.max_hp_after);
        assert_eq!(target.hp_current, loss.hp_after);
        report.damage_analysis().unwrap();
        super::assert_native_replay(&result);
    }
}

#[test]
fn lacrimosa_a3_ranged_finisher_consumes_the_new_stack_and_restarts_the_grid() {
    let result = support::run_completed_source(
        "options duration=12 crit=random;
        lacrimosa char lvl=80/80 awakening=[3] talent=8;
        target hp=100000000 def=0 resist%=0; active lacrimosa;
        lacrimosa skill, attack; wait_until(4); lacrimosa attack; wait(8);",
    );
    let report = &result.report;
    let ticks: Vec<_> = report
        .hit_receipts
        .iter()
        .filter(|hit| {
            report.hit_metadata(hit).unwrap().packet.damage_effect_id
                == "GE_Player_Lacrimosa_Blood_Damage"
        })
        .collect();
    // Five Skill stacks tick once before the finisher. The next Normal starts
    // a fresh one-stack grid with two ticks before expiry at three seconds.
    assert_eq!(ticks.len(), 6);
    let atk = ExactFraction::from_ratio(result.request.actors[0].static_stats.atk).unwrap();
    let unit = atk.mul(ExactFraction::new(103, 1000).unwrap()).unwrap();
    for (tick, (time, stacks)) in ticks.iter().zip([
        (1_000_000, 5),
        (1_727_819, 6),
        (1_727_819, 6),
        (1_727_819, 6),
        (5_143_153, 1),
        (6_143_153, 1),
    ]) {
        assert_eq!(tick.time_us, time);
        assert_eq!(
            tick.non_crit_damage,
            unit.mul(ExactFraction::new(stacks, 1).unwrap()).unwrap()
        );
        assert_eq!(
            tick.crit_rate,
            Ratio {
                numerator: 1,
                denominator: 2
            }
        );
        assert!(tick.crit_sample.is_some());
    }
    assert!(
        ticks[1..4]
            .windows(2)
            .all(|pair| pair[0].crit_sample != pair[1].crit_sample)
    );
    super::assert_native_replay(&result);
}

#[test]
fn lacrimosa_a5_includes_a3_at_the_window_deadline_before_rounding() {
    // The ranged finisher lands 1,727,819 us after Skill. One ordinary tick
    // deals 207 and A3 adds 3 * 248. Together they heal 15, separately 4 + 12.
    for (start, expected) in [
        (1_272_180, vec![(3_000_000, 15)]),
        (1_272_181, vec![(3_000_000, 15)]),
        (1_272_182, vec![(3_000_000, 4), (6_000_000, 12)]),
    ] {
        let result = support::run_completed_source(&format!(
            "options duration=7 crit=fixed;
            lacrimosa char lvl=80/80 awakening=[3,5] talent=2 start_hp%=0.1;
            target hp=100000000 def=0 resist%=0; active lacrimosa;
            wait_until({start}us); lacrimosa skill, attack; wait(4);"
        ));
        let heals: Vec<_> = result
            .report
            .healing_receipts
            .iter()
            .map(|heal| (heal.time_us, heal.gross))
            .collect();
        assert_eq!(heals, expected, "Skill at {start} us");
        super::assert_native_replay(&result);
    }
}

#[test]
fn lacrimosa_a3_melee_finisher_settles_six_enhanced_ticks_per_target_with_a5() {
    let result = support::run_completed_source(
        "options duration=12 crit=fixed;
        lacrimosa char lvl=80/80 awakening=[1,3,4,5] talent=7 start_hp%=0.1;
        target hp=100000000 def=0 resist%=0; target hp=100000000 def=0 resist%=0;
        active lacrimosa; lacrimosa special, attack:5; wait(8);",
    );
    let report = &result.report;
    let finisher = report
        .hit_receipts
        .iter()
        .find(|hit| {
            report.hit_metadata(hit).unwrap().packet.damage_effect_id
                == "GE_Player_Lacrimosa_B_Melee8_Damage"
        })
        .unwrap()
        .time_us;
    let ticks: Vec<_> = report
        .hit_receipts
        .iter()
        .filter(|hit| {
            report.hit_metadata(hit).unwrap().packet.damage_effect_id
                == "GE_Player_Lacrimosa_Blood_Damage_LV6"
        })
        .collect();
    assert!(ticks.iter().all(|hit| hit.time_us <= finisher));
    let atk = ExactFraction::from_ratio(result.request.actors[0].static_stats.atk).unwrap();
    // Resonance raises Normal 7 to 8. Ten A1 stacks give 137% ATK per tick.
    let capped = atk.mul(ExactFraction::new(137, 100).unwrap()).unwrap();
    for target in 0..2 {
        let hits: Vec<_> = ticks
            .iter()
            .filter(|hit| hit.time_us == finisher && hit.target_index == target)
            .collect();
        assert_eq!(hits.len(), 6);
        assert!(hits.iter().all(|hit| hit.non_crit_damage == capped));
    }
    assert_eq!(report.structural_hp_changes.len(), ticks.len());
    for (change, tick) in report.structural_hp_changes.iter().zip(&ticks) {
        assert_eq!(change.time_us, tick.time_us);
        assert_eq!(
            change.max_hp_before - change.max_hp_after,
            tick.rounded_damage * 2
        );
    }
    let end = finisher.div_ceil(3_000_000) * 3_000_000;
    let damage: u64 = ticks
        .iter()
        .filter(|hit| hit.time_us > end - 3_000_000)
        .map(|hit| hit.rounded_damage)
        .sum();
    let heal = report.healing_receipts.last().unwrap();
    assert_eq!(heal.time_us, end);
    assert_eq!(heal.gross, (damage * 3).div_ceil(200));
    report.damage_analysis().unwrap();
    super::assert_native_replay(&result);
}
