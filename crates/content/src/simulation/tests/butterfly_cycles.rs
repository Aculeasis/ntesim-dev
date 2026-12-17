use super::*;

const SOURCE: &str = include_str!("../../../../../examples/reality-refuge-cycles.nte");

use crate::simulation::tests::support::exact as fraction;

#[test]
fn butterfly_native_refinements_replace_attachment_bonus_across_two_continuing_bursts() {
    // Independent frozen card ratios, in units of 1/800. Summed damage zone:
    // T1 .15/.10/.20; T2 .175/.1125/.225; ...; T5 .25/.15/.30.
    for (tier, anima, idle, ultimate) in [
        (1, 120, 80, 160),
        (2, 140, 90, 180),
        (3, 160, 100, 200),
        (4, 180, 110, 220),
        (5, 200, 120, 240),
    ] {
        for empowered in [false, true] {
            let mut source = SOURCE.replace("refine=1", &format!("refine={tier}"));
            if empowered {
                source = source.replace("awakening=0 talent=1,1,1", "awakening=[2] talent=8,1,1");
            }
            let mut req = super::support::live_source_request(&source);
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
            let report = run_game_scenario(&req, &ExecutionLimits::default()).unwrap();
            assert_eq!(
                report["execution_completed"], true,
                "{}",
                report["rejected_action"]
            );
            // Only Anima applies across all of Jiuyuan's own-element packets.
            let inspection = &report["state_timeline"][0]["inspection"][0];
            assert_eq!(
                fraction(&inspection["weapon_element_bonus"]),
                ExactFraction::new(anima, 800).unwrap()
            );
            let mut control = req.clone();
            control.actors[0].gear_procs.clear();
            let plain = run_game_scenario(&control, &ExecutionLimits::default()).unwrap();
            let hits = report["hit_receipts"].as_array().unwrap();
            let bare = plain["hit_receipts"].as_array().unwrap();
            assert_eq!(hits.len(), bare.len());
            let mut active_settlements = 0;
            let mut off_field_boosted = 0;
            for (hit, base) in hits.iter().zip(bare) {
                for key in [
                    "time_us",
                    "actor_index",
                    "target_index",
                    "command_index",
                    "damage_effect_id",
                ] {
                    assert_eq!(hit[key], base[key]);
                }
                if hit["actor_index"] != 0 {
                    assert_eq!(hit["non_crit_damage"], base["non_crit_damage"]);
                    continue;
                }
                let attachment = crate::characters::jiuyuan::pact::is_packet(
                    crate::simulation::tests::support::hit_metadata(&plain, hit)["packet"]["damage_effect_id"].as_str().unwrap(),
                );
                let time = hit["time_us"].as_u64().unwrap();
                let active = (2_000_000..13_599_441).contains(&time)
                    || (40_000_000..51_599_441).contains(&time);
                let bonus = anima
                    + if attachment {
                        if active { ultimate } else { idle }
                    } else {
                        0
                    };
                let factor = ExactFraction::new(800 + bonus, 800).unwrap();
                assert_eq!(
                    fraction(&hit["non_crit_damage"]),
                    fraction(&base["non_crit_damage"]).mul(factor).unwrap(),
                    "T{tier}, {time}, {}",
                    crate::simulation::tests::support::hit_metadata(&plain, hit)["packet"]["damage_effect_id"]
                );
                if attachment {
                    let independent_base = match crate::simulation::tests::support::hit_metadata(
                        &plain, hit,
                    )["packet"]["damage_effect_id"]
                        .as_str()
                        .unwrap()
                    {
                        "GE_Player_Kuhara_Seed_Damage" => {
                            if empowered {
                                514
                            } else {
                                150
                            }
                        }
                        "GE_Player_Kuhara_BudBoom_Damage" => {
                            active_settlements += 1;
                            if empowered { 6856 } else { 4000 }
                        }
                        "GE_Player_Kuhara_BudEnd_Damage" => {
                            if empowered {
                                1714
                            } else {
                                1000
                            }
                        }
                        effect => panic!("unexpected Attachment packet {effect}"),
                    };
                    assert_eq!(
                        fraction(&base["non_crit_damage"]),
                        ExactFraction::new(independent_base, 1).unwrap()
                    );
                    if active && hit["active_actor_index"] == 1 {
                        off_field_boosted += 1;
                    }
                }
            }
            assert_eq!(active_settlements, 4);
            assert!(off_field_boosted > 0);
            assert_eq!(report["final_actor_states"][0]["spent_energy"], 200);
            assert_eq!(report["final_actor_states"][0]["energy_conserved"], true);
            assert!(
                report["final_actor_states"][0]["overflow_energy"]
                    .as_u64()
                    .unwrap()
                    > 0
            );
            let replay: GameScenarioRequest =
                serde_json::from_value(serde_json::to_value(&req).unwrap()).unwrap();
            assert_eq!(
                report,
                run_game_scenario(&replay, &ExecutionLimits::default()).unwrap()
            );
        }
    }
}

#[test]
fn butterfly_rejected_and_foreign_ultimates_cannot_open_the_attachment_window() {
    let rejected = SOURCE.replace("start_energy=100", "start_energy=0");
    let req = crate::dsl::compiler::compile_scenario(&rejected, Default::default())
        .unwrap()
        .request;
    let report = run_game_scenario(&req, &ExecutionLimits::default()).unwrap();
    assert_eq!(report["execution_completed"], false);
    assert_eq!(report["final_actor_states"][0]["spent_energy"], 0);
    assert!(
        crate::simulation::tests::support::final_buffs(&report)
            .iter()
            .all(|buff| buff["id"] != "butterfly.ult_attachment")
    );

    let foreign = SOURCE
        .replace(
            "mint char lvl=80/80 awakening=0 talent=1,1,1 qte=1;",
            "mint char lvl=80/80 awakening=0 talent=1,1,1 qte=1 start_energy=100;",
        )
        .replacen(
            "wait_until(2); jiuyuan burst;",
            "wait_until(2); mint burst;",
            1,
        );
    let req = super::support::live_source_request(&foreign);
    let report = run_game_scenario(&req, &ExecutionLimits::default()).unwrap();
    assert_eq!(
        report["execution_completed"], true,
        "{}",
        report["rejected_action"]
    );
    let mut plain = req.clone();
    plain.actors[0].gear_procs.clear();
    let control = run_game_scenario(&plain, &ExecutionLimits::default()).unwrap();
    let mut observed = 0;
    for (hit, base) in report["hit_receipts"]
        .as_array()
        .unwrap()
        .iter()
        .zip(control["hit_receipts"].as_array().unwrap())
    {
        let time = hit["time_us"].as_u64().unwrap();
        if hit["actor_index"] == 0
            && (2_000_000..10_000_000).contains(&time)
            && crate::characters::jiuyuan::pact::is_packet(
                crate::simulation::tests::support::hit_metadata(&control, hit)["packet"]["damage_effect_id"].as_str().unwrap(),
            )
        {
            observed += 1;
            // T1 idle: 1 + .15 Anima + .10 Attachment, despite ally Ultimate.
            assert_eq!(
                fraction(&hit["non_crit_damage"]),
                fraction(&base["non_crit_damage"])
                    .mul(ExactFraction::new(5, 4).unwrap())
                    .unwrap()
            );
        }
    }
    assert_eq!(observed, 8);
}
