use super::*;
use crate::simulation::tests::support::run_completed;
use serde_json::Value;

const SOURCE: &str = include_str!("../../../../../examples/jiuyuan-natural-pact-cycles.nte");

fn request() -> GameScenarioRequest {
    let mut req = crate::dsl::compiler::compile_scenario(SOURCE, Default::default())
        .unwrap()
        .request;
    let actor = &mut req.actors[0];
    actor.static_stats.base_atk = 1000;
    actor.static_stats.atk = Ratio {
        numerator: 1000,
        denominator: 1,
    };
    actor.static_stats.crit_rate = Ratio::zero();
    actor.static_stats.damage_bonus = Ratio::zero();
    actor.static_stats.elemental_bonus = Ratio::zero();
    actor.static_stats.elemental_bonuses.clear();
    actor.gear_procs.clear();
    req
}

fn attachments(report: &Value) -> Vec<&Value> {
    report["hit_receipts"]
        .as_array()
        .unwrap()
        .iter()
        .filter(|hit| {
            crate::characters::jiuyuan::pact::is_packet(crate::simulation::tests::support::hit_metadata(report, hit)["packet"]["damage_effect_id"].as_str().unwrap())
        })
        .collect()
}

#[test]
fn jiuyuan_natural_pact_two_off_field_cycles_keep_endpoints_ownership_and_live_normal_talent() {
    for (normal, awakening, periodic) in [(1, vec![], 150), (8, vec![], 257), (8, vec![2], 514)] {
        let mut req = request();
        req.actors[0].talent_levels = Some([normal, 1, 1]);
        req.actors[0].awakening = ntesim_data::AwakeningSelection::selected(awakening).unwrap();
        let report = run_game_scenario(&req, &ExecutionLimits::default()).unwrap();
        assert_eq!(
            report["execution_completed"], true,
            "{}",
            report["rejected_action"]
        );
        let hits = attachments(&report);
        assert_eq!(hits.len(), 124); // (30 periodic + 1 natural) * 2 targets * 2 generations.
        let origins: Vec<_> = report["hit_receipts"]
            .as_array()
            .unwrap()
            .iter()
            .filter(|h| {
                crate::simulation::tests::support::hit_metadata(&report, h)["packet"]["damage_effect_id"] == "GE_Player_Kuhara_Skill1_Damage" && h["target_index"] == 0
            })
            .map(|h| h["time_us"].as_u64().unwrap())
            .collect();
        assert_eq!(origins.len(), 2);
        for origin in &origins {
            // Check actual source-time grid rather than a reset rotation clock.
            let ticks: Vec<_> = hits
                .iter()
                .filter(|h| {
                    h["target_index"] == 0
                        && h["time_us"].as_u64().unwrap() > *origin
                        && h["time_us"].as_u64().unwrap() <= origin + 30_000_000
                })
                .collect();
            assert_eq!(ticks.len(), 31);
            for (index, hit) in ticks.iter().take(30).enumerate() {
                assert_eq!(hit["time_us"], origin + (index as u64 + 1) * 1_000_000);
                assert_eq!(
                    hit["non_crit_damage"],
                    serde_json::json!(format!("{}/{}", periodic, 1))
                );
                assert_eq!(hit["actor_index"], 0);
                let tags = super::support::hit_metadata(&report, hit)["packet"]["semantic_tags"]
                    .as_array()
                    .unwrap();
                assert!(tags.iter().any(|tag| tag == "ntesim.damage.attachment"));
                assert!(!tags.iter().any(|tag| tag == "State.Damage.Dot"));
            }
            assert_eq!(
                crate::simulation::tests::support::hit_metadata(&report, ticks[30])["packet"]["damage_effect_id"],
                "GE_Player_Kuhara_BudEnd_Damage"
            );
            assert_eq!(
                ticks[30]["non_crit_damage"],
                serde_json::json!(format!("{}/{}", if normal == 1 { 1000 } else { 1714 }, 1))
            );
        }
        let replay: GameScenarioRequest =
            serde_json::from_value(serde_json::to_value(&req).unwrap()).unwrap();
        assert_eq!(
            report,
            run_game_scenario(&replay, &ExecutionLimits::default()).unwrap()
        );
    }
}

#[test]
fn jiuyuan_pistil_owner_selects_only_the_new_pacts_periodic_level() {
    // The outgoing actor owns the Pistils even though the other actor is on field at impact.
    for (owner, awakening, rotation, tick) in [
        ("jiuyuan", "[2]", "zero swap;", 556),
        ("zero", "[2]", "jiuyuan swap; jiuyuan skill[after=5s];", 300),
        ("zero", "0", "jiuyuan swap;", 150),
    ] {
        let source = format!(
            "options stop=victory crit=fixed;
             zero char lvl=80/80 start_cycle=100 awakening=0 talent=1,1,1 qte=1;
             jiuyuan char lvl=80/80 start_cycle=100 talent=9,1,1 qte=1 awakening={awakening};
             {owner} add stats ci=120;
             target hp=100000000 def=0 resist%=0 boss=false;
             active {owner}; {rotation} wait_until(36);"
        );
        let result = PreparedSourceScenario::new(&source, Default::default(), &Default::default())
            .unwrap()
            .run(42)
            .unwrap();
        let report = &result.report;
        assert!(report.execution_completed, "{:?}", result.diagnostic);
        let first = super::support::blossom_pistils(report)[0];
        assert_eq!(first.actor_index, usize::from(owner == "jiuyuan"));
        assert_ne!(first.actor_index, first.active_actor_index);
        let mut ticks = 0;
        let mut ends = 0;
        for hit in &report.hit_receipts {
            let packet = &report.hit_metadata(hit).unwrap().packet;
            let rate = match packet.damage_effect_id.as_str() {
                "GE_Player_Kuhara_Seed_Damage" => {
                    ticks += 1;
                    tick
                }
                "GE_Player_Kuhara_BudEnd_Damage" => {
                    ends += 1;
                    assert_eq!(hit.time_us, first.time_us + 30_000_000);
                    1851
                }
                "GE_Player_Kuhara_SeedReaction_Damage" => 150,
                _ => continue,
            };
            assert_eq!(hit.actor_index, 1);
            assert_eq!(
                ExactFraction::from_ratio(hit.scaling_rate).unwrap(),
                ExactFraction::new(rate, 1000).unwrap()
            );
        }
        assert_eq!((ticks, ends), (30, 1));
    }
}

#[test]
fn jiuyuan_pact_keeps_its_tick_phase_and_maturity_during_an_ally_cinematic() {
    let source = "options stop=victory crit=fixed;
        jiuyuan char lvl=80/80 awakening=0 talent=1,1,1 qte=1;
        haniel char lvl=80/80 awakening=0 talent=1,1,1 qte=1 start_energy=120;
        target hp=100000000 def=0 resist%=0 boss=false;
        active jiuyuan; jiuyuan skill; wait_until(4); haniel swap; haniel burst; wait_until(39);";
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

    let report = serde_json::to_value(result.report).unwrap();
    let hits = attachments(&report);
    assert_eq!(hits.len(), 31);
    assert_eq!(hits[2]["time_us"], 3_166_614);
    // The 4,237,614us pause began 166,614us before the next tick.
    assert_eq!(hits[3]["time_us"], 8_404_228);
    assert_eq!(hits[30]["time_us"], 34_404_228);
    assert_eq!(
        crate::simulation::tests::support::hit_metadata(&report, hits[30])["packet"]["damage_effect_id"],
        "GE_Player_Kuhara_BudEnd_Damage"
    );
}

#[test]
fn jiuyuan_pact_reapplication_is_inert_and_a_dead_target_stops_its_train() {
    let source = SOURCE.replace("wait_until(31)", "wait_until(17)");
    let req = crate::dsl::compiler::compile_scenario(&source, Default::default())
        .unwrap()
        .request;
    let report = run_completed(&req);
    assert_eq!(attachments(&report).len(), 62);
    let mut req = request();
    req.targets[0].hp_current = 1;
    let report = run_game_scenario(&req, &ExecutionLimits::default()).unwrap();
    assert!(attachments(&report).iter().all(|h| h["target_index"] == 1));
}

#[test]
fn jiuyuan_only_the_skill_opener_can_plant_a_new_pact() {
    let run = |recast| {
        let result = super::support::run_completed_source(&format!(
            "options duration=35 crit=fixed;
             jiuyuan char lvl=80/80 awakening=6 talent=1,1,1 qte=1;
             target hp=1000000000 def=0 resist%=0.2;
             active jiuyuan; jiuyuan skill; wait_until({recast}us); jiuyuan skill;
             wait_until(33); jiuyuan attack; wait_until(35);"
        ));
        super::assert_native_replay(&result);
        let report = result.report;
        let effect = |hit| &report.hit_metadata(hit).unwrap().packet.damage_effect_id;
        let normal = report
            .hit_receipts
            .iter()
            .find(|hit| effect(hit) == "GE_Player_Kuhara_Melee1_Damage")
            .unwrap();
        let ticks = report
            .hit_receipts
            .iter()
            .filter(|hit| effect(hit) == "GE_Player_Kuhara_Seed_Damage")
            .count();
        let bound = report.final_target_states[0]
            .statuses
            .iter()
            .any(|status| status.id == crate::characters::jiuyuan::pact::STATUS);
        (ticks, bound, normal.rounded_damage)
    };
    // At 30s the opener lands exactly on the first Pact's last tick.
    let control = run(28_000_000);
    assert_eq!((control.0, control.1), (30, false));
    assert_eq!(run(29_999_999), control);
    for recast in [30_000_000, 30_000_001] {
        let (ticks, bound, damage) = run(recast);
        assert_eq!((ticks, bound), (34, true));
        assert!(damage > control.2);
    }
}

#[test]
fn jiuyuan_defeat_drops_only_the_dead_targets_pact_even_on_the_opener() {
    for hp in [1, 1500, 3000] {
        let result = super::support::run_completed_source(&format!(
            "options duration=4 crit=fixed;
             jiuyuan char lvl=80/80 awakening=6 talent=1,1,1 qte=1;
             target hp={hp} def=0 resist%=0; target hp=1000000000 def=0 resist%=0;
             active jiuyuan; jiuyuan skill; wait_until(4);"
        ));
        super::assert_native_replay(&result);
        let report = result.report;
        assert_eq!(report.final_target_states[0].hp_current, 0);
        for (index, target) in report.final_target_states.iter().enumerate() {
            let bound = target
                .statuses
                .iter()
                .any(|status| status.id == crate::characters::jiuyuan::pact::STATUS);
            assert_eq!(bound, index == 1, "initial HP {hp}, target {index}");
        }
        assert_eq!(
            report
                .hit_receipts
                .iter()
                .filter(|hit| hit.target_index == 1
                    && report.hit_metadata(hit).unwrap().packet.damage_effect_id
                        == "GE_Player_Kuhara_Seed_Damage")
                .count(),
            3
        );
    }
}

#[test]
fn jiuyuan_pact_immune_contacts_keep_the_train_and_source_death_removes_it() {
    let mut req = request();
    for target in &mut req.targets {
        target.resistance = Ratio::one();
    }
    let report = run_completed(&req);
    assert_eq!(attachments(&report).len(), 124);
    assert!(
        attachments(&report)
            .iter()
            .all(|hit| hit["rounded_damage"] == 0)
    );

    let first_cycle = SOURCE.split("wait_until(31)").next().unwrap();
    let mut req = crate::dsl::compiler::compile_scenario(first_cycle, Default::default())
        .unwrap()
        .request;
    req.incoming_damage_events = vec![crate::simulation::GameActorDamageEvent {
        timestamp_us: 5_500_000,
        actor_index: 0,
        delivered_damage: req.actors[0].initial_hp,
    }];
    let report = run_completed(&req);
    assert!(
        attachments(&report)
            .iter()
            .all(|hit| hit["time_us"].as_u64().unwrap() < 5_500_000)
    );
    assert_eq!(attachments(&report).len(), 10);
    assert!(
        crate::simulation::tests::support::final_buffs(&report)
            .iter()
            .all(|buff| buff["id"] != "jiuyuan.rose_pact")
    );
}

#[test]
fn jiuyuan_burst_settlements_share_final_timing_and_apply_a3_a4_per_recipient() {
    let source = SOURCE
        .split("# Existing")
        .next()
        .unwrap()
        .replace("awakening=0", "awakening=[2,3,4]")
        .replace("qte=1;", "qte=1 start_energy=100;")
        .replace(
            "resist%=0;",
            "resist%=0 break_gauge=100 max_break_gauge=100 broken_duration=3;",
        )
        + "jiuyuan add stats ce%=0.25; jiuyuan skill; wait_until(6); jiuyuan burst; wait(.duration);";
    let result = crate::simulation::PreparedSourceScenario::new(
        &source,
        Default::default(),
        &ExecutionLimits::default(),
    )
    .unwrap()
    .run(42)
    .unwrap();
    assert!(result.report.execution_completed, "{:?}", result.diagnostic);
    let report = serde_json::to_value(&result.report).unwrap();
    let hits = report["hit_receipts"].as_array().unwrap();
    let slam: Vec<_> = hits
        .iter()
        .filter(|h| crate::simulation::tests::support::hit_metadata(&report, h)["packet"]["damage_effect_id"] == "GE_Player_Kuhara_UltraSkill4_Damage")
        .collect();
    assert_eq!(slam.len(), 2);
    assert_eq!(slam[0]["time_us"], 11_283_316);
    assert_eq!(slam[1]["time_us"], slam[0]["time_us"]);
    let booms: Vec<_> = attachments(&report)
        .into_iter()
        .filter(|h| crate::simulation::tests::support::hit_metadata(&report, h)["packet"]["damage_effect_id"] == "GE_Player_Kuhara_BudBoom_Damage")
        .collect();
    assert_eq!(booms.len(), 4);
    for (hit, target) in booms.into_iter().zip([0, 1, 1, 0]) {
        assert_eq!(hit["target_index"], target);
        assert_eq!(
            crate::simulation::tests::support::hit_metadata(&report, hit)["action"]["ability_id"],
            "GA_Kuhara_UltraSkill"
        );
        assert_eq!(hit["time_us"], 11_383_316);
    }
    let trace = report["trace"].as_array().unwrap();
    let refund: Vec<_> = trace
        .iter()
        .filter(|event| event["event_kind"] == "jiuyuan_bud_boom_energy")
        .collect();
    assert_eq!(refund.len(), 2);
    for event in refund {
        assert_eq!(event["energy_change"]["gross"], 50);
    }
    let expected_heals: Vec<_> = (0..2)
        .map(|target| {
            let pact_damage: u64 =
                    hits.iter()
                        .filter(|hit| {
                            crate::simulation::tests::support::hit_metadata(&report, hit)["packet"]
                                ["damage_effect_id"]
                                == "GE_Player_Kuhara_Seed_Damage"
                                && hit["target_index"] == target
                        })
                        .map(|hit| hit["applied_hp_loss"].as_u64().unwrap())
                        .sum();
            (pact_damage + 10) / 20
        })
        .collect();
    let actual_heals: Vec<_> = report["healing_receipts"]
        .as_array()
        .unwrap()
        .iter()
        .map(|heal| heal["gross"].as_u64().unwrap())
        .collect();
    assert_eq!(
        actual_heals,
        [
            expected_heals[0],
            expected_heals[0],
            expected_heals[1],
            expected_heals[1],
        ]
    );
    assert_eq!(
        trace
            .iter()
            .filter(|event| {
                event["event_kind"] == "target_break_gauge_reduced"
                    && event["time_us"] == 11_383_316
                    && event["data"]["exact_delta"] == "4/1"
            })
            .count(),
        4
    );
}

#[test]
fn jiuyuan_qualified_support_grants_native_charge_break_and_ammunition() {
    let source = "
        options stop=victory crit=fixed;
        zero char lvl=80/80 awakening=0 talent=1,1,1 qte=1 start_cycle=100 start_energy=0;
        jiuyuan char lvl=80/80 awakening=0 talent=1,1,1 qte=1 start_bullets=5 start_energy=0;
        target hp=100000000 def=0 resist%=0 break_gauge=100 max_break_gauge=100 broken_duration=3;
        active zero; jiuyuan swap; wait_until(2);
        if .jiuyuan.res.bullets!=6 {let assertion_failure=1/0;}";
    let result = crate::simulation::PreparedSourceScenario::new(
        source,
        Default::default(),
        &ExecutionLimits::default(),
    )
    .unwrap()
    .run(42)
    .unwrap();
    assert!(result.report.execution_completed, "{:?}", result.diagnostic);
    let report = serde_json::to_value(&result.report).unwrap();
    assert_eq!(report["final_actor_states"][1]["energy"], 4);
    assert_eq!(report["final_actor_states"][1]["charge_remainder"], "9/10");
    assert_eq!(report["final_actor_states"][0]["energy"], 2);
    assert!(report["trace"].as_array().unwrap().iter().any(|event| {
        event["event_kind"] == "target_break_gauge_reduced" && event["data"]["exact_delta"] == "5/2"
    }));
}
