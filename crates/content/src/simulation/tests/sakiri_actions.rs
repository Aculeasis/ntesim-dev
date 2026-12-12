mod carriers;
mod live;
mod secondary;

use super::*;
use crate::simulation::tests::support::formula_damage_total;
use crate::simulation::tests::support::run_completed;
use serde_json::json;

use crate::simulation::tests::support::make_action;

pub(super) fn request() -> GameScenarioRequest {
    let mut req = sample_s1_request();
    req.actors[0].character_id = "character:1003".into();
    req.actors[0].weapon_id.clear();
    req.actors[0].gear_procs.clear();
    req.actors[0].set_id = None;
    req.actors[0].talent_levels = Some([1; 3]);
    req.actors[0].character_max_level = Some(80);
    req.actors[0].static_stats.base_atk = 1000;
    req.actors[0].static_stats.atk = Ratio {
        numerator: 1000,
        denominator: 1,
    };
    req.actors[0].static_stats.elemental_bonus = Ratio::zero();
    req.targets[0].resistance = Ratio::zero();
    req.actions = vec![make_action(
        0,
        0,
        "GA_Sagiri_Melee",
        "GE_Player_Sagiri_Melee1_Damage",
        0,
        0,
    )];
    req
}

#[test]
fn sakiri_typed_defeat_and_debuff_parameters_preserve_caps_and_expiry() {
    use crate::characters::sakiri::awakenings::{damage_bonus, on_team_defeat};
    use crate::runtime_api::{DamageContext, HitModifiers};
    use crate::simulation::state::GameSimulatorState;

    let mut req = request();
    req.actors[0].awakening = ntesim_data::AwakeningSelection::prefix(6);
    let mut state = GameSimulatorState::new(&req);
    for _ in 0..11 {
        on_team_defeat(&req.actors[0], &mut state.actors[0], 0).unwrap();
    }
    let score = |state: &GameSimulatorState, time_us, debuff_count| {
        let mut buffs = state.buffs.clone();
        for index in 0..debuff_count {
            crate::simulation::state::apply_target_status(
                &mut buffs,
                crate::simulation::state::TargetStatusDeclaration {
                    source_actor: 0,
                    source: req.actors[0].character_id.clone(),
                    target_index: 0,
                    id: format!("test.debuff.{index}"),
                    now_us: time_us,
                    duration_us: 1,
                    reductions: Default::default(),
                },
            )
            .unwrap();
        }
        let action_metadata = super::support::declared_test_action(
            "GA_Sagiri_Skill",
            crate::simulation::metadata::ActionCategory::Skill,
        );
        let ctx = DamageContext {
            foreign_dot_stacks: 0,
            packet_group_id: None,
            command_index: 0,
            config: &req.actors[0],
            ability_id: "GA_Sagiri_Skill",
            action_metadata: &action_metadata,
            target: &state.targets[0],
            actor: &state.actors[0],
            world_time_us: time_us,
            time_us,
            damage_effect_id: "GE_Player_Sagiri_Skill1_Damage",
            actor_index: 0,
            active_actor_index: 0,
            target_count: 1,
            target_index: 0,
            buffs: &buffs,
            buff_stats: Default::default(),
            owned_status_counts: &Default::default(),
            team_has_three_elements: false,
        };
        damage_bonus(
            &ctx,
            HitModifiers::new(ExactFraction::new(1, 5).unwrap()).unwrap(),
        )
        .unwrap()
        .damage_bonus
    };
    // Twenty percent existing DMG plus ten capped six-percent defeat stacks;
    // debuffs add three points each, up to twelve, in the same additive zone.
    for (debuffs, numerator) in [(0, 80), (1, 83), (4, 92), (5, 92)] {
        assert_eq!(
            score(&state, 14_999_999, debuffs),
            ExactFraction::new(numerator, 100).unwrap()
        );
    }
    assert_eq!(
        score(&state, 15_000_000, 5),
        ExactFraction::new(8, 25).unwrap()
    );
    // The next cycle removes expired stacks and starts one new 15s lifetime.
    on_team_defeat(&req.actors[0], &mut state.actors[0], 15_000_000).unwrap();
    assert_eq!(
        score(&state, 29_999_999, 0),
        ExactFraction::new(13, 50).unwrap()
    );
    assert_eq!(
        score(&state, 30_000_000, 0),
        ExactFraction::new(1, 5).unwrap()
    );
}

#[test]
fn sakiri_normal_chain_native_packet_order_damage_loop_and_resonance() {
    for (level, awakening, coefficients, total_numerator) in [
        (
            1,
            0,
            [403, 138, 757, 16, 716, 331, 331, 331, 35, 1062, 403],
            4523,
        ),
        (
            8,
            0,
            [691, 237, 1297, 27, 1227, 567, 567, 567, 60, 1820, 691],
            7751,
        ),
        (
            8,
            3,
            [746, 255, 1401, 30, 1325, 613, 613, 613, 65, 1966, 746],
            8373,
        ),
    ] {
        let mut req = request();
        req.actors[0].talent_levels = Some([level, 1, 1]);
        req.actors[0].awakening = ntesim_data::AwakeningSelection::prefix(awakening);
        req.actions = (0..6)
            .map(|index| {
                make_action(
                    index * 300_000,
                    0,
                    "GA_Sagiri_Melee",
                    "GE_Player_Sagiri_Melee1_Damage",
                    0,
                    0,
                )
            })
            .collect();
        let report = run_completed(&req);
        assert_eq!(report["hits_settled"], 11);
        let expected_packets = [1, 2, 3, 8, 4, 5, 5, 5, 6, 7, 1];
        for ((hit, coefficient), packet) in report["hit_receipts"]
            .as_array()
            .unwrap()
            .iter()
            .zip(coefficients)
            .zip(expected_packets)
        {
            let divisor = if coefficient % 2 == 0 { 1 } else { 2 };
            assert_eq!(
                hit["non_crit_damage"],
                json!(format!("{}/{}", coefficient / (2 / divisor), divisor))
            );
            assert_eq!(
                crate::simulation::tests::support::hit_metadata(&report, hit)["packet"]["damage_effect_id"],
                format!("GE_Player_Sagiri_Melee{packet}_Damage")
            );
        }
        assert_eq!(
            serde_json::json!(formula_damage_total(&report)),
            json!(format!("{}/{}", total_numerator, 2))
        );
    }
}

#[test]
fn sakiri_normal_chain_reset_boundaries_and_noop_switch() {
    for boundary in 0..5 {
        let mut req = request();
        req.relative_duration_us = 4_000_000;
        match boundary {
            2 => req.actions.push(make_action(
                1000,
                0,
                "GA_Sagiri_Skill",
                "GE_Player_Sagiri_Skill1_Damage",
                0,
                0,
            )),
            3 => {
                let mut ally = req.actors[0].clone();
                ally.character_id = "character:1019".into();
                req.actors.push(ally);
                req.actions.push(GameActionCommand::SwitchActor {
                    timestamp_us: 1000,
                    target_actor_index: 1,
                    cooldown_us: 0,
                });
                req.actions.push(GameActionCommand::SwitchActor {
                    timestamp_us: 700_000,
                    target_actor_index: 0,
                    cooldown_us: 0,
                });
            }
            4 => req.actions.push(GameActionCommand::SwitchActor {
                timestamp_us: 1000,
                target_actor_index: 0,
                cooldown_us: 0,
            }),
            _ => {}
        }
        let timestamp = match boundary {
            0 => 2_000_001,
            1 => 2_000_000,
            3 => 1_300_000,
            _ => 3000,
        };
        req.actions.push(make_action(
            timestamp,
            0,
            "GA_Sagiri_Melee",
            "GE_Player_Sagiri_Melee1_Damage",
            0,
            0,
        ));
        let report = run_completed(&req);
        let expected = if boundary == 1 || boundary == 4 {
            "GE_Player_Sagiri_Melee3_Damage"
        } else {
            "GE_Player_Sagiri_Melee1_Damage"
        };
        assert_eq!(
            crate::simulation::tests::support::hit_metadata(
                &report,
                report["hit_receipts"].as_array().unwrap().last().unwrap()
            )["packet"]["damage_effect_id"],
            expected
        );
    }
}

#[test]
fn sakiri_normal_chain_strict_and_pending_final_stage() {
    let mut req = request();
    req.actors[0].talent_levels = None;
    req.actors[0].purchased_skill_level = 1;
    req.actors.push(req.actors[0].clone());
    req.actions = (0..5)
        .map(|index| {
            make_action(
                index * 1000,
                0,
                "GA_Sagiri_Melee",
                "GE_Player_Sagiri_Melee1_Damage",
                0,
                0,
            )
        })
        .collect();
    req.actions.push(GameActionCommand::SwitchActor {
        timestamp_us: 4050,
        target_actor_index: 1,
        cooldown_us: 0,
    });
    req.relative_duration_us = 4099;
    let pending = run_game_scenario(&req, &ExecutionLimits::default()).unwrap();
    assert_eq!(pending["hits_settled"], 8);
    req.relative_duration_us = 4100;
    let delivered = run_game_scenario(&req, &ExecutionLimits::default()).unwrap();
    assert_eq!(delivered["hits_settled"], 10);
    for hit in &delivered["hit_receipts"].as_array().unwrap()[8..] {
        assert_eq!(hit["actor_index"], 0);
    }
}

#[test]
fn sakiri_normal_skill_and_burst_use_native_talent_coefficients_and_resonance_bonus() {
    // Test Normal Attack (GA_Sagiri_Melee / GE_Player_Sagiri_Melee1_Damage)
    // Coeffs: Lv1 = 0.403, Lv8 = 0.691, Lv9 (A3 resonance) = 0.746
    // At 1000 ATK, 0 RES, 0.5 DEF:
    // Lv1: 1000 * 0.403 * 0.5 = 403 / 2
    // Lv8: 1000 * 0.691 * 0.5 = 691 / 2
    // Lv9: 1000 * 0.746 * 0.5 = 373 / 1
    for (level, awakening, expected_num, expected_den) in [
        (1, 0, 403, 2),
        (8, 0, 691, 2),
        (8, 1, 691, 2),
        (8, 3, 373, 1),
        (8, 4, 373, 1),
    ] {
        let mut req = request();
        req.actors[0].talent_levels = Some([level, 1, 1]);
        req.actors[0].awakening = ntesim_data::AwakeningSelection::prefix(awakening);
        let report = run_completed(&req);
        super::support::assert_single_basic_hit(&report, expected_num, expected_den);
    }

    // Test Skill (GA_Sagiri_Skill) delivers 2 hits:
    // Hit 0: GE_Player_Sagiri_Skill1_Damage (Lv1: 1.678, Lv8: 2.876, Lv9: 3.106)
    // Hit 1: GE_Player_Sagiri_Skill2_Damage (Lv1: 2.322, Lv8: 3.979, Lv9: 4.298)
    // At 1000 ATK, 0 RES, 0.5 DEF:
    // Lv1: 839/1 and 1161/1
    // Lv8: 1438/1 and 3979/2
    // Lv9 (A3 resonance): 1553/1 and 2149/1
    for (level, awakening, exp1_num, exp1_den, exp2_num, exp2_den) in [
        (1, 0, 839, 1, 1161, 1),
        (8, 0, 1438, 1, 3979, 2),
        (8, 1, 1438, 1, 3979, 2),
        (8, 3, 1553, 1, 2149, 1),
    ] {
        let mut req = request();
        req.actors[0].talent_levels = Some([1, level, 1]);
        req.actors[0].awakening = ntesim_data::AwakeningSelection::prefix(awakening);
        req.actions = vec![make_action(
            0,
            0,
            "GA_Sagiri_Skill",
            "GE_Player_Sagiri_Skill1_Damage",
            0,
            6_000_000,
        )];
        let report = run_completed(&req);
        assert_eq!(report["hits_settled"], 2);
        assert_eq!(
            crate::simulation::tests::support::json_hit_at(&report, 0)["packet"]["damage_effect_id"],
            "GE_Player_Sagiri_Skill1_Damage"
        );
        assert_eq!(
            report["hit_receipts"][0]["non_crit_damage"],
            json!(format!("{}/{}", exp1_num, exp1_den))
        );
        assert_eq!(
            super::support::hit_metadata(&report, &report["hit_receipts"][0])["packet"]["native_damage_source_category"],
            "EExecutionDamageSourceCategory::DAMAGE_SOURCE_CATEGORY_E"
        );
        assert_eq!(
            crate::simulation::tests::support::json_hit_at(&report, 1)["packet"]["damage_effect_id"],
            "GE_Player_Sagiri_Skill2_Damage"
        );
        assert_eq!(
            report["hit_receipts"][1]["non_crit_damage"],
            json!(format!("{}/{}", exp2_num, exp2_den))
        );
        assert_eq!(
            super::support::hit_metadata(&report, &report["hit_receipts"][1])["packet"]["native_damage_source_category"],
            "EExecutionDamageSourceCategory::DAMAGE_SOURCE_CATEGORY_E"
        );
    }

    // Test Ultimate/Burst (GA_Sagiri_UltraSkill) delivers 6 hits:
    // Hits 0..4 (5 hits): GE_Player_Sagiri_UltraSkill1_Damage (Lv1: 1.2, Lv8: 2.057, Lv9: 2.221)
    // Hit 5 (1 hit): GE_Player_Sagiri_UltraSkill2_Damage (Lv1: 3.0, Lv8: 5.141, Lv9: 5.553)
    // At 1000 ATK, 0 RES, 0.5 DEF:
    // Lv1: 600/1 each (5x), 1500/1 (1x)
    // Lv8: 2057/2 each (5x), 5141/2 (1x)
    // Lv9 (A3 resonance): 2221/2 each (5x), 5553/2 (1x)
    for (level, awakening, exp1_num, exp1_den, exp2_num, exp2_den) in [
        (1, 0, 600, 1, 1500, 1),
        (8, 0, 2057, 2, 5141, 2),
        (8, 1, 2057, 2, 5141, 2),
        (8, 3, 2221, 2, 5553, 2),
    ] {
        let mut req = request();
        req.actors[0].talent_levels = Some([1, 1, level]);
        req.actors[0].awakening = ntesim_data::AwakeningSelection::prefix(awakening);
        req.actions = vec![make_action(
            0,
            0,
            "GA_Sagiri_UltraSkill",
            "GE_Player_Sagiri_UltraSkill1_Damage",
            100,
            20_000_000,
        )];
        let report = run_completed(&req);
        assert_eq!(report["hits_settled"], 6);
        for i in 0..5 {
            assert_eq!(
                crate::simulation::tests::support::json_hit_at(&report, i)["packet"]["damage_effect_id"],
                "GE_Player_Sagiri_UltraSkill1_Damage"
            );
            assert_eq!(
                report["hit_receipts"][i]["non_crit_damage"],
                json!(format!("{}/{}", exp1_num, exp1_den))
            );
            assert_eq!(
                super::support::hit_metadata(&report, &report["hit_receipts"][i])["packet"]["native_damage_source_category"],
                "EExecutionDamageSourceCategory::DAMAGE_SOURCE_CATEGORY_Q"
            );
        }
        assert_eq!(
            crate::simulation::tests::support::json_hit_at(&report, 5)["packet"]["damage_effect_id"],
            "GE_Player_Sagiri_UltraSkill2_Damage"
        );
        assert_eq!(
            report["hit_receipts"][5]["non_crit_damage"],
            json!(format!("{}/{}", exp2_num, exp2_den))
        );
        assert_eq!(
            super::support::hit_metadata(&report, &report["hit_receipts"][5])["packet"]["native_damage_source_category"],
            "EExecutionDamageSourceCategory::DAMAGE_SOURCE_CATEGORY_Q"
        );
    }
}

#[test]
fn sakiri_off_field_delivery_and_dead_target_boundary() {
    let mut req = request();
    req.actors[0].awakening = ntesim_data::AwakeningSelection::prefix(0);
    req.actors[0].talent_levels = Some([1, 1, 1]);

    let mut ally = req.actors[0].clone();
    ally.slot = 1;
    ally.character_id = "character:1019".into();
    req.actors.push(ally);
    req.actions = vec![
        make_action(
            0,
            0,
            "GA_Sagiri_Melee",
            "GE_Player_Sagiri_Melee1_Damage",
            0,
            0,
        ),
        GameActionCommand::SwitchActor {
            timestamp_us: 50,
            target_actor_index: 1,
            cooldown_us: 0,
        },
    ];
    req.relative_duration_us = 200;

    let off_field = run_game_scenario(&req, &ExecutionLimits::default()).unwrap();
    assert_eq!(off_field["hits_settled"], 1);
    assert_eq!(off_field["hit_receipts"][0]["actor_index"], 0);
    assert_eq!(
        off_field["hit_receipts"][0]["non_crit_damage"],
        json!("403/2")
    );

    let mut req_dead = request();
    req_dead.targets[0].hp_current = 0;
    let dead = run_game_scenario(&req_dead, &ExecutionLimits::default()).unwrap();
    assert_eq!(dead["hits_settled"], 0);

    let mut req_pending = request();
    req_pending.relative_duration_us = 99;
    let pending = run_game_scenario(&req_pending, &ExecutionLimits::default()).unwrap();
    assert_eq!(pending["execution_completed"], true);
    assert_eq!(pending["hits_settled"], 0);
    assert_eq!(pending["pending_events"], 1);
}

#[test]
fn sakiri_skill_burst_timing_requires_explicit_strict_acceptance() {
    let mut req = request();
    req.actors[0].talent_levels = None;
    req.actions = vec![make_action(
        0,
        0,
        "GA_Sagiri_Skill",
        "GE_Player_Sagiri_Skill1_Damage",
        0,
        6_000_000,
    )];
    assert_eq!(
        run_game_scenario(&req, &ExecutionLimits::default()).unwrap()["hits_settled"],
        2
    );
}

#[test]
fn sakiri_continuing_rotation_delivers_packet_trains_without_invented_regeneration() {
    let mut req = request();
    req.actors[0].initial_energy = 0;
    req.actors[0].awakening = ntesim_data::AwakeningSelection::prefix(0);
    req.actors[0].talent_levels = Some([8, 8, 8]);
    req.actions = vec![
        make_action(
            0,
            0,
            "GA_Sagiri_Skill",
            "GE_Player_Sagiri_Skill1_Damage",
            0,
            6_000_000,
        ),
        make_action(
            6_500_000,
            0,
            "GA_Sagiri_Skill",
            "GE_Player_Sagiri_Skill1_Damage",
            0,
            6_000_000,
        ),
    ];
    req.relative_duration_us = 10_000_000;
    let report = run_completed(&req);
    assert_eq!(report["hits_settled"], 4);
    assert_eq!(report["final_actor_states"][0]["spent_energy"], 0);
    // Two Skill casts grant ordinary hit energy: per cast Skill1 (1951/500 -> 3) and
    // Skill2 (2699/500 + 451/500 carry -> 6), then Skill1 (1951/500 + 150/500 carry -> 4)
    // and Skill2 (2699/500 + 101/500 carry -> 5): 9 + 9 = 18 modeled sakiri_hit units.
    assert_eq!(report["final_actor_states"][0]["energy"], 18);
    for event in report["trace"].as_array().unwrap() {
        if let Some(change) = event.get("energy_change")
            && change["source"] != "ability_cost"
        {
            assert_eq!(change["source"], "sakiri_hit");
        }
    }
    // Total damage: 2 casts * (1438 + 3979/2) = 2 * (6855/2) = 6855.
    assert_eq!(
        serde_json::json!(formula_damage_total(&report)),
        json!("6855/1")
    );
}

#[test]
fn sakiri_skill_and_burst_all_in_range_dummy_multi_target() {
    let mut req = request();
    let mut target2 = req.targets[0].clone();
    target2.target_index = 1;
    req.targets.push(target2);

    req.actions = vec![
        make_action(
            0,
            0,
            "GA_Sagiri_Skill",
            "GE_Player_Sagiri_Skill1_Damage",
            0,
            6_000_000,
        ),
        make_action(
            2_000_000,
            0,
            "GA_Sagiri_UltraSkill",
            "GE_Player_Sagiri_UltraSkill1_Damage",
            0,
            20_000_000,
        ),
    ];
    req.relative_duration_us = 3_000_000;

    let report = run_completed(&req);

    // Skill: 2 hits * 2 targets = 4 hits
    // Burst: 6 hits * 2 targets = 12 hits
    // Total = 16 hits settled
    assert_eq!(report["hits_settled"], 16);

    let hits = report["hit_receipts"].as_array().unwrap();
    let skill_hits = hits
        .iter()
        .filter(|h| {
            crate::simulation::tests::support::hit_metadata(&report, h)["action"]["ability_id"]
                == "GA_Sagiri_Skill"
        })
        .collect::<Vec<_>>();
    assert_eq!(skill_hits.len(), 4);
    assert_eq!(
        skill_hits.iter().filter(|h| h["target_index"] == 0).count(),
        2
    );
    assert_eq!(
        skill_hits.iter().filter(|h| h["target_index"] == 1).count(),
        2
    );

    let burst_hits = hits
        .iter()
        .filter(|h| {
            crate::simulation::tests::support::hit_metadata(&report, h)["action"]["ability_id"]
                == "GA_Sagiri_UltraSkill"
        })
        .collect::<Vec<_>>();
    assert_eq!(burst_hits.len(), 12);
    assert_eq!(
        burst_hits.iter().filter(|h| h["target_index"] == 0).count(),
        6
    );
    assert_eq!(
        burst_hits.iter().filter(|h| h["target_index"] == 1).count(),
        6
    );
}
