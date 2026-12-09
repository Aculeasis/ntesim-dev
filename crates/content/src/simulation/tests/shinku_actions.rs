use super::*;
use serde_json::json;

fn make_action(
    timestamp_us: u64,
    actor_index: usize,
    ability_id: &str,
    damage_effect_id: &str,
    energy_cost: u64,
    cooldown_us: u64,
) -> GameActionCommand {
    GameActionCommand::InvokeAbility {
        timestamp_us,
        actor_index,
        ability_id: ability_id.into(),
        damage_effect_id: damage_effect_id.into(),
        array_index: 0,
        atk_rate: Ratio::one(),
        scaling_stat: crate::simulation::NativeScalingStat::Atk,
        energy_cost,
        recovery_us: 0,
        cooldown_us,
        hit_delay_us: 100,
    }
}

pub(super) fn request() -> GameScenarioRequest {
    let mut req = sample_s1_request();
    req.actors[0].character_id = "character:1076".into();
    req.actors[0].weapon_id.clear();
    req.actors[0].gear_procs.clear();
    req.actors[0].set_id = None;
    req.actors[0].talent_levels = Some([1; 3]);
    req.actors[0].character_max_level = Some(80);
    req.actors[0].character_level = 80;
    req.actors[0].energy_capacity = 60;
    req.actors[0].initial_energy = 60;
    req.actors[0].static_stats.base_atk = 1000;
    req.actors[0].static_stats.atk = Ratio {
        numerator: 1000,
        denominator: 1,
    };
    req.actors[0].static_stats.elemental_bonus = Ratio::zero();
    req.targets[0].resistance = Ratio::zero();
    req.targets[0].level = 80;
    req.actions = vec![make_action(
        0,
        0,
        "GA_Shinku_Melee",
        "GE_Player_Shinku_Melee1_1_Damage",
        0,
        0,
    )];
    req
}

fn fraction_json(numerator: u128, denominator: u128) -> serde_json::Value {
    let fraction = ExactFraction::new(numerator, denominator).unwrap();
    serde_json::to_value(fraction).unwrap()
}

fn shinku_base_packet_damage(rate_milli: u128, awakening: u32) -> serde_json::Value {
    let (def_num, def_den) = if awakening >= 1 { (25, 47) } else { (1, 2) };
    fraction_json(rate_milli * def_num, def_den)
}

fn shinku_rage_packet_damage(rate_milli: u128, awakening: u32) -> serde_json::Value {
    let (bonus_num, bonus_den, def_num, def_den) = if awakening >= 3 {
        (8, 5, 25, 47)
    } else if awakening >= 1 {
        (13, 10, 25, 47)
    } else {
        (13, 10, 1, 2)
    };
    fraction_json(rate_milli * bonus_num * def_num, bonus_den * def_den)
}

fn shinku_ultra_rage_packet_damage(rate_milli: u128, awakening: u32) -> serde_json::Value {
    // At lvl 80/80 (Breakthrough >= 4), Passive 2 Wrathscale adds +50% UltraSkill DMG vs non-boss:
    // +30% Surging Crimson + +50% Wrathscale = +80% (9/5), or +60% + +50% = +110% (21/10) at A3+.
    let (bonus_num, bonus_den, def_num, def_den) = if awakening >= 3 {
        (21, 10, 25, 47)
    } else if awakening >= 1 {
        (9, 5, 25, 47)
    } else {
        (9, 5, 1, 2)
    };
    fraction_json(rate_milli * bonus_num * def_num, bonus_den * def_den)
}

#[test]
fn shinku_normal_skill_and_burst_use_native_talent_coefficients_and_resonance_bonus() {
    // Normal attack (GA_Shinku_Melee / GE_Player_Shinku_Melee1_1_Damage)
    // Coeffs: Lv1 = 0.182, Lv8 = 0.312, Lv9 (A3 resonance) = 0.337
    // Normal attack does not activate Surging Crimson; damage bonus remains 0.
    // DEF factor at A0 (0% ignore) = 1080 / (1080 + 1080) = 1/2.
    // DEF factor at A1/A3 (12% ignore) = 1080 / (1080 + 1080 * 22/25) = 25/47.
    // Lv1, A0: 1000 * 0.182 * (1/2) = 91 / 1
    // Lv8, A0: 1000 * 0.312 * (1/2) = 156 / 1
    // Lv8, A1: 1000 * 0.312 * (25/47) = 312 * 25 / 47 = 7800 / 47
    // Lv8, A3 (Lv9 = 0.337): 1000 * 0.337 * (25/47) = 337 * 25 / 47 = 8425 / 47
    // Lv8, A4 (Lv9 = 0.337): 1000 * 0.337 * (25/47) = 8425 / 47
    for (level, awakening, expected_num, expected_den) in [
        (1, 0, 91, 1),
        (8, 0, 156, 1),
        (8, 1, 7800, 47),
        (8, 3, 8425, 47),
        (8, 4, 8425, 47),
    ] {
        let mut req = request();
        req.actors[0].talent_levels = Some([level, 1, 1]);
        req.actors[0].awakening = ntesim_data::AwakeningSelection::prefix(awakening);
        let report = run_game_scenario(&req, &ExecutionLimits::default()).unwrap();
        assert_eq!(
            report["execution_completed"], true,
            "{} {}",
            report["halt_diagnostic"], report["rejected_action"]
        );
        assert_eq!(report["hits_settled"], 1);
        assert_eq!(
            report["hit_receipts"][0]["non_crit_damage"],
            json!(format!("{}/{}", expected_num, expected_den))
        );
        assert_eq!(
            super::support::hit_metadata(&report, &report["hit_receipts"][0])["packet"]["native_damage_source_category"],
            "EExecutionDamageSourceCategory::DAMAGE_SOURCE_CATEGORY_A"
        );
    }

    // Skill (GA_Shinku_Skill / GE_Player_Shinku_Skill1_1_Damage)
    // Coeffs: Lv1 = 0.173, Lv8 = 0.296, Lv9 (A3 resonance) = 0.320
    // Ordinary Skill does not activate Surging Crimson; damage bonus remains 0.
    // Lv1, A0: 1000 * 0.173 * (1/2) = 173 / 2
    // Lv8, A0: 1000 * 0.296 * (1/2) = 148 / 1
    // Lv8, A3: 1000 * 0.320 * (25/47) = 8000 / 47
    for (level, awakening, expected_num, expected_den) in
        [(1, 0, 173, 2), (8, 0, 148, 1), (8, 3, 8000, 47)]
    {
        let mut req = request();
        req.actors[0].talent_levels = Some([1, level, 1]);
        req.actors[0].awakening = ntesim_data::AwakeningSelection::prefix(awakening);
        req.actions = vec![make_action(
            0,
            0,
            "GA_Shinku_Skill",
            "GE_Player_Shinku_Skill1_1_Damage",
            0,
            6_000_000,
        )];
        let report = run_game_scenario(&req, &ExecutionLimits::default()).unwrap();
        assert_eq!(
            report["execution_completed"], true,
            "{} {}",
            report["halt_diagnostic"], report["rejected_action"]
        );
        assert_eq!(report["hits_settled"], 3);
        let receipts = report["hit_receipts"].as_array().unwrap();
        let skill_packets = [
            ("GE_Player_Shinku_Skill1_1_Damage", 1),
            ("GE_Player_Shinku_Skill1_2_Damage", 1),
            ("GE_Player_Shinku_Skill1_3_Damage", 1),
        ];
        let skill_rates = if awakening >= 3 {
            [320, 428, 1473]
        } else if level == 1 {
            [173, 231, 796]
        } else {
            [296, 396, 1364]
        };
        for ((receipt, (packet_id, _)), rate) in receipts.iter().zip(skill_packets).zip(skill_rates)
        {
            assert_eq!(
                crate::simulation::tests::support::hit_metadata(&report, receipt)["packet"]["damage_effect_id"],
                packet_id
            );
            assert_eq!(receipt["actor_index"], 0);
            assert_eq!(
                receipt["non_crit_damage"],
                shinku_base_packet_damage(rate, awakening)
            );
        }
        assert_eq!(
            report["hit_receipts"][0]["non_crit_damage"],
            json!(format!("{}/{}", expected_num, expected_den))
        );
        assert_eq!(
            super::support::hit_metadata(&report, &report["hit_receipts"][0])["packet"]["native_damage_source_category"],
            "EExecutionDamageSourceCategory::DAMAGE_SOURCE_CATEGORY_E"
        );
    }

    // Burst (GA_Shinku_UltraSkill / GE_Player_Shinku_UltraSkill1_Damage)
    // Coeffs: Lv1 = 0.185, Lv8 = 0.317, Lv9 (A3 resonance) = 0.342
    // on_cast consumes 60 Defiant Spirit and activates Surging Crimson (13s):
    //   Base + Passive 2 (BT >= 4 non-boss): +30% + +50% = +80% DMG bonus (9/5)
    //   At A3 + Passive 2: +60% + +50% = +110% DMG bonus (21/10)
    // Lv1, A0: 1000 * 0.185 * (9/5) * (1/2) = 333 / 2
    // Lv8, A0: 1000 * 0.317 * (9/5) * (1/2) = 2853 / 10
    // Lv8, A3: 1000 * 0.342 * (21/10) * (25/47) = 17955 / 47
    for (level, awakening, expected_num, expected_den) in
        [(1, 0, 333, 2), (8, 0, 2853, 10), (8, 3, 17955, 47)]
    {
        let mut req = request();
        req.actors[0].talent_levels = Some([1, 1, level]);
        req.actors[0].awakening = ntesim_data::AwakeningSelection::prefix(awakening);
        req.actions = vec![make_action(
            0,
            0,
            "GA_Shinku_UltraSkill",
            "GE_Player_Shinku_UltraSkill1_Damage",
            60,
            20_000_000,
        )];
        let report = run_game_scenario(&req, &ExecutionLimits::default()).unwrap();
        assert_eq!(
            report["execution_completed"], true,
            "{} {}",
            report["halt_diagnostic"], report["rejected_action"]
        );
        assert_eq!(report["hits_settled"], 9);
        let receipts = report["hit_receipts"].as_array().unwrap();
        let burst_packets = [
            ("GE_Player_Shinku_UltraSkill1_Damage", 1),
            ("GE_Player_Shinku_UltraSkill2_Damage", 1),
            ("GE_Player_Shinku_UltraSkill3_Damage", 5),
            ("GE_Player_Shinku_UltraSkill4_Damage", 1),
            ("GE_Player_Shinku_UltraSkill5_Damage", 1),
        ];
        let burst_rates = if awakening >= 3 {
            [342, 2221, 1018, 2665, 787]
        } else if level == 1 {
            [185, 1200, 550, 1440, 425]
        } else {
            [317, 2057, 943, 2468, 728]
        };
        let mut receipt_index = 0;
        for ((packet_id, multiplicity), rate) in burst_packets.into_iter().zip(burst_rates) {
            for _ in 0..multiplicity {
                let receipt = &receipts[receipt_index];
                receipt_index += 1;
                assert_eq!(
                    crate::simulation::tests::support::hit_metadata(&report, receipt)["packet"]["damage_effect_id"],
                    packet_id
                );
                assert_eq!(receipt["actor_index"], 0);
                let base_damage = shinku_ultra_rage_packet_damage(rate, awakening);
                let expected_damage = if awakening >= 2 && receipt_index > 1 {
                    let base: ExactFraction = serde_json::from_value(base_damage).unwrap();
                    fraction_json(base.numerator * 12, base.denominator * 11)
                } else {
                    base_damage
                };
                assert_eq!(receipt["non_crit_damage"], expected_damage);
            }
        }
        assert_eq!(
            report["hit_receipts"][0]["non_crit_damage"],
            json!(format!("{}/{}", expected_num, expected_den))
        );
        assert_eq!(
            super::support::hit_metadata(&report, &report["hit_receipts"][0])["packet"]["native_damage_source_category"],
            "EExecutionDamageSourceCategory::DAMAGE_SOURCE_CATEGORY_Q"
        );
    }
}

#[test]
fn shinku_a6_applies_defense_ignore_and_rage_skill_ratio_bonus() {
    // At A6 with resonance_6:
    // DEF ignore: 12% (A1) + 15% (resonance 6) = 27% (27/100).
    // DEF factor = 1080 / (1080 + 1080 * 73/100) = 100 / 173.
    // Ordinary Skill does not enter rage mode, so ratio is unmodified Lv9: 0.320 = 16/50.
    // Non-crit damage = 1000 * (16/50) * (100/173) = 320 * (100/173) = 32000 / 173.
    let mut req = request();
    req.actors[0].talent_levels = Some([1, 8, 1]);
    req.actors[0].awakening = ntesim_data::AwakeningSelection::prefix(6);
    req.actions = vec![make_action(
        0,
        0,
        "GA_Shinku_Skill",
        "GE_Player_Shinku_Skill1_1_Damage",
        0,
        6_000_000,
    )];
    let report = run_game_scenario(&req, &ExecutionLimits::default()).unwrap();
    assert_eq!(
        report["execution_completed"], true,
        "{} {}",
        report["halt_diagnostic"], report["rejected_action"]
    );
    assert_eq!(report["hits_settled"], 3);
    let receipts = report["hit_receipts"].as_array().unwrap();
    for (receipt, (packet_id, rate_milli)) in receipts.iter().zip([
        ("GE_Player_Shinku_Skill1_1_Damage", 320),
        ("GE_Player_Shinku_Skill1_2_Damage", 428),
        ("GE_Player_Shinku_Skill1_3_Damage", 1473),
    ]) {
        assert_eq!(
            crate::simulation::tests::support::hit_metadata(&report, receipt)["packet"]["damage_effect_id"],
            packet_id
        );
        assert_eq!(
            receipt["non_crit_damage"],
            fraction_json(rate_milli * 100, 173)
        );
    }
    assert_eq!(receipts[0]["non_crit_damage"], json!("32000/173"));
}

#[test]
fn shinku_burst_applies_a2_resistance_reduction_after_its_first_same_time_hit() {
    let mut req = request();
    req.actors[0].awakening = ntesim_data::AwakeningSelection::prefix(2);
    req.actors[0].talent_levels = Some([1, 1, 1]);
    req.actions = vec![make_action(
        0,
        0,
        "GA_Shinku_UltraSkill",
        "GE_Player_Shinku_UltraSkill1_Damage",
        60,
        20_000_000,
    )];
    let report = run_game_scenario(&req, &ExecutionLimits::default()).unwrap();
    assert_eq!(
        report["execution_completed"], true,
        "{} {}",
        report["halt_diagnostic"], report["rejected_action"]
    );
    assert_eq!(report["hits_settled"], 9);
    let receipts = report["hit_receipts"].as_array().unwrap();
    let packet_schedule = [
        ("GE_Player_Shinku_UltraSkill1_Damage", 185, 1),
        ("GE_Player_Shinku_UltraSkill2_Damage", 1200, 1),
        ("GE_Player_Shinku_UltraSkill3_Damage", 550, 5),
        ("GE_Player_Shinku_UltraSkill4_Damage", 1440, 1),
        ("GE_Player_Shinku_UltraSkill5_Damage", 425, 1),
    ];
    let mut index = 0;
    for (packet_id, rate_milli, multiplicity) in packet_schedule {
        for _ in 0..multiplicity {
            let receipt = &receipts[index];
            let base_damage = shinku_ultra_rage_packet_damage(rate_milli, 2);
            let expected = if index == 0 {
                base_damage
            } else {
                let base: ExactFraction = serde_json::from_value(base_damage).unwrap();
                fraction_json(base.numerator * 12, base.denominator * 11)
            };
            assert_eq!(receipt["time_us"], 100);
            assert_eq!(
                crate::simulation::tests::support::hit_metadata(&report, receipt)["packet"]["damage_effect_id"],
                packet_id
            );
            assert_eq!(receipt["non_crit_damage"], expected);
            index += 1;
        }
    }
}

#[test]
fn shinku_off_field_delivery_and_target_boundary_checks() {
    let mut req = request();
    let mut ally = req.actors[0].clone();
    ally.character_id = "character:1019".into();
    ally.slot = 1;
    req.actors.push(ally);
    req.active_actor_index = 0;
    req.actions = vec![
        make_action(
            0,
            0,
            "GA_Shinku_Skill",
            "GE_Player_Shinku_Skill1_1_Damage",
            0,
            6_000_000,
        ),
        GameActionCommand::SwitchActor {
            timestamp_us: 50,
            target_actor_index: 1,
            cooldown_us: 0,
        },
    ];
    let report = run_game_scenario(&req, &ExecutionLimits::default()).unwrap();
    assert_eq!(
        report["execution_completed"], true,
        "{} {}",
        report["halt_diagnostic"], report["rejected_action"]
    );
    assert_eq!(report["hits_settled"], 3);
    for (receipt, packet_id) in report["hit_receipts"].as_array().unwrap().iter().zip([
        "GE_Player_Shinku_Skill1_1_Damage",
        "GE_Player_Shinku_Skill1_2_Damage",
        "GE_Player_Shinku_Skill1_3_Damage",
    ]) {
        assert_eq!(receipt["actor_index"], 0);
        assert_eq!(
            crate::simulation::tests::support::hit_metadata(&report, receipt)["packet"]["damage_effect_id"],
            packet_id
        );
    }

    let mut dead_target_req = request();
    dead_target_req.actions = vec![make_action(
        0,
        0,
        "GA_Shinku_UltraSkill",
        "GE_Player_Shinku_UltraSkill1_Damage",
        0,
        20_000_000,
    )];
    dead_target_req.relative_duration_us = 100;
    dead_target_req.targets[0].hp_current = 0;
    let dead_report = run_game_scenario(&dead_target_req, &ExecutionLimits::default()).unwrap();
    assert_eq!(dead_report["execution_completed"], true);
    assert_eq!(dead_report["hits_settled"], 0);
    assert!(dead_report["hit_receipts"].as_array().unwrap().is_empty());

    let mut pending_req = request();
    pending_req.actions = vec![make_action(
        0,
        0,
        "GA_Shinku_Skill",
        "GE_Player_Shinku_Skill1_1_Damage",
        0,
        6_000_000,
    )];
    pending_req.relative_duration_us = 99;
    let pending = run_game_scenario(&pending_req, &ExecutionLimits::default()).unwrap();
    assert_eq!(pending["execution_completed"], true);
    assert_eq!(pending["hits_settled"], 0);
    assert!(pending["pending_events"].as_u64().unwrap() >= 3);
    pending_req.relative_duration_us = 100;
    let settled = run_game_scenario(&pending_req, &ExecutionLimits::default()).unwrap();
    assert_eq!(settled["execution_completed"], true);
    assert_eq!(settled["hits_settled"], 3);
    assert_eq!(
        pending["pending_events"].as_u64().unwrap() - settled["pending_events"].as_u64().unwrap(),
        3
    );
}

#[test]
fn shinku_normal_chain_damage_multiplicity_loop_and_resonance() {
    for (level, awakening, expected_hits, total_num, total_den) in [
        (
            1,
            0,
            vec![
                ("GE_Player_Shinku_Melee1_1_Damage", 91, 1),
                ("GE_Player_Shinku_Melee1_2_Damage", 154, 1),
                ("GE_Player_Shinku_Melee1_2_1_Damage", 205, 2),
                ("GE_Player_Shinku_Melee1_3_Damage", 147, 1),
                ("GE_Player_Shinku_Melee1_3_1_Damage", 87, 1),
                ("GE_Player_Shinku_Melee1_3_2_Damage", 197, 2),
                ("GE_Player_Shinku_Melee1_3_3_Damage", 421, 2),
                ("GE_Player_Shinku_Melee1_4_Damage", 815, 2),
                ("GE_Player_Shinku_Melee1_4_1_Damage", 249, 1),
                ("GE_Player_Shinku_Melee1_5_Damage", 1129, 2),
                ("GE_Player_Shinku_Melee1_1_Damage", 91, 1),
            ],
            4405,
            2,
        ),
        (
            8,
            0,
            vec![
                ("GE_Player_Shinku_Melee1_1_Damage", 156, 1),
                ("GE_Player_Shinku_Melee1_2_Damage", 264, 1),
                ("GE_Player_Shinku_Melee1_2_1_Damage", 351, 2),
                ("GE_Player_Shinku_Melee1_3_Damage", 252, 1),
                ("GE_Player_Shinku_Melee1_3_1_Damage", 149, 1),
                ("GE_Player_Shinku_Melee1_3_2_Damage", 169, 1),
                ("GE_Player_Shinku_Melee1_3_3_Damage", 361, 1),
                ("GE_Player_Shinku_Melee1_4_Damage", 1397, 2),
                ("GE_Player_Shinku_Melee1_4_1_Damage", 853, 2),
                ("GE_Player_Shinku_Melee1_5_Damage", 1935, 2),
                ("GE_Player_Shinku_Melee1_1_Damage", 156, 1),
            ],
            3775,
            1,
        ),
        (
            8,
            3,
            vec![
                ("GE_Player_Shinku_Melee1_1_Damage", 8425, 47),
                ("GE_Player_Shinku_Melee1_2_Damage", 14250, 47),
                ("GE_Player_Shinku_Melee1_2_1_Damage", 9475, 47),
                ("GE_Player_Shinku_Melee1_3_Damage", 13600, 47),
                ("GE_Player_Shinku_Melee1_3_1_Damage", 8050, 47),
                ("GE_Player_Shinku_Melee1_3_2_Damage", 9125, 47),
                ("GE_Player_Shinku_Melee1_3_3_Damage", 19475, 47),
                ("GE_Player_Shinku_Melee1_4_Damage", 37725, 47),
                ("GE_Player_Shinku_Melee1_4_1_Damage", 23050, 47),
                ("GE_Player_Shinku_Melee1_5_Damage", 52250, 47),
                ("GE_Player_Shinku_Melee1_1_Damage", 8425, 47),
            ],
            203850,
            47,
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
                    "GA_Shinku_Melee",
                    "GE_Player_Shinku_Melee1_1_Damage",
                    0,
                    0,
                )
            })
            .collect();
        let report = run_game_scenario(&req, &ExecutionLimits::default()).unwrap();
        assert_eq!(
            report["execution_completed"], true,
            "{} {}",
            report["halt_diagnostic"], report["rejected_action"]
        );
        assert_eq!(report["hits_settled"], 11);
        let receipts = report["hit_receipts"].as_array().unwrap();
        assert_eq!(receipts.len(), 11);
        for (i, (expected_packet, exp_num, exp_den)) in expected_hits.iter().enumerate() {
            assert_eq!(
                crate::simulation::tests::support::hit_metadata(&report, &receipts[i])["packet"]["damage_effect_id"],
                *expected_packet,
                "hit {i}"
            );
            assert_eq!(
                receipts[i]["non_crit_damage"],
                json!(format!("{}/{}", exp_num, exp_den)),
                "hit {i}"
            );
            assert_eq!(
                super::support::hit_metadata(&report, &receipts[i])["packet"]["native_damage_source_category"],
                "EExecutionDamageSourceCategory::DAMAGE_SOURCE_CATEGORY_A"
            );
        }
        let sum: ExactFraction = receipts
            .iter()
            .try_fold(ExactFraction::new(0, 1).unwrap(), |acc, r| {
                acc.add(
                    serde_json::from_value::<ExactFraction>(r["non_crit_damage"].clone())
                        .map_err(|err| err.to_string())?,
                )
            })
            .unwrap();
        assert_eq!(
            sum,
            ExactFraction::new(total_num as u128, total_den as u128).unwrap()
        );
    }
}

#[test]
fn shinku_normal_chain_reset_boundaries_and_noop_switch() {
    let mut req = request();
    req.actions = vec![
        make_action(
            0,
            0,
            "GA_Shinku_Melee",
            "GE_Player_Shinku_Melee1_1_Damage",
            0,
            0,
        ),
        make_action(
            2_000_001,
            0,
            "GA_Shinku_Melee",
            "GE_Player_Shinku_Melee1_1_Damage",
            0,
            0,
        ),
    ];
    let report = run_game_scenario(&req, &ExecutionLimits::default()).unwrap();
    assert_eq!(report["hits_settled"], 2);
    let receipts = report["hit_receipts"].as_array().unwrap();
    assert_eq!(
        crate::simulation::tests::support::hit_metadata(&report, &receipts[0])["packet"]["damage_effect_id"],
        "GE_Player_Shinku_Melee1_1_Damage"
    );
    assert_eq!(
        crate::simulation::tests::support::hit_metadata(&report, &receipts[1])["packet"]["damage_effect_id"],
        "GE_Player_Shinku_Melee1_1_Damage"
    );

    let mut req_cont = request();
    req_cont.actions = vec![
        make_action(
            0,
            0,
            "GA_Shinku_Melee",
            "GE_Player_Shinku_Melee1_1_Damage",
            0,
            0,
        ),
        make_action(
            2_000_000,
            0,
            "GA_Shinku_Melee",
            "GE_Player_Shinku_Melee1_1_Damage",
            0,
            0,
        ),
    ];
    let report_cont = run_game_scenario(&req_cont, &ExecutionLimits::default()).unwrap();
    assert_eq!(report_cont["hits_settled"], 3);
    let receipts_cont = report_cont["hit_receipts"].as_array().unwrap();
    assert_eq!(
        crate::simulation::tests::support::hit_metadata(&report_cont, &receipts_cont[0])["packet"]
            ["damage_effect_id"],
        "GE_Player_Shinku_Melee1_1_Damage"
    );
    assert_eq!(
        crate::simulation::tests::support::hit_metadata(&report_cont, &receipts_cont[1])["packet"]
            ["damage_effect_id"],
        "GE_Player_Shinku_Melee1_2_Damage"
    );
    assert_eq!(
        crate::simulation::tests::support::hit_metadata(&report_cont, &receipts_cont[2])["packet"]
            ["damage_effect_id"],
        "GE_Player_Shinku_Melee1_2_1_Damage"
    );

    let mut req_skill_reset = request();
    req_skill_reset.actions = vec![
        make_action(
            0,
            0,
            "GA_Shinku_Melee",
            "GE_Player_Shinku_Melee1_1_Damage",
            0,
            0,
        ),
        make_action(
            500_000,
            0,
            "GA_Shinku_Skill",
            "GE_Player_Shinku_Skill1_1_Damage",
            0,
            0,
        ),
        make_action(
            1_000_000,
            0,
            "GA_Shinku_Melee",
            "GE_Player_Shinku_Melee1_1_Damage",
            0,
            0,
        ),
    ];
    let report_skill = run_game_scenario(&req_skill_reset, &ExecutionLimits::default()).unwrap();
    assert_eq!(report_skill["hits_settled"], 5);
    let receipts_skill = report_skill["hit_receipts"].as_array().unwrap();
    assert_eq!(
        crate::simulation::tests::support::hit_metadata(&report_skill, &receipts_skill[0])["packet"]
            ["damage_effect_id"],
        "GE_Player_Shinku_Melee1_1_Damage"
    );
    assert_eq!(
        crate::simulation::tests::support::hit_metadata(&report_skill, &receipts_skill[1])["packet"]
            ["damage_effect_id"],
        "GE_Player_Shinku_Skill1_1_Damage"
    );
    assert_eq!(
        crate::simulation::tests::support::hit_metadata(&report_skill, &receipts_skill[2])["packet"]
            ["damage_effect_id"],
        "GE_Player_Shinku_Skill1_2_Damage"
    );
    assert_eq!(
        crate::simulation::tests::support::hit_metadata(&report_skill, &receipts_skill[3])["packet"]
            ["damage_effect_id"],
        "GE_Player_Shinku_Skill1_3_Damage"
    );
    assert_eq!(
        crate::simulation::tests::support::hit_metadata(&report_skill, &receipts_skill[4])["packet"]
            ["damage_effect_id"],
        "GE_Player_Shinku_Melee1_1_Damage"
    );

    let mut req_noop = request();
    req_noop.actions = vec![
        make_action(
            0,
            0,
            "GA_Shinku_Melee",
            "GE_Player_Shinku_Melee1_1_Damage",
            0,
            0,
        ),
        GameActionCommand::SwitchActor {
            timestamp_us: 100_000,
            target_actor_index: 0,
            cooldown_us: 0,
        },
        make_action(
            300_000,
            0,
            "GA_Shinku_Melee",
            "GE_Player_Shinku_Melee1_1_Damage",
            0,
            0,
        ),
    ];
    let report_noop = run_game_scenario(&req_noop, &ExecutionLimits::default()).unwrap();
    assert_eq!(report_noop["hits_settled"], 3);
    let receipts_noop = report_noop["hit_receipts"].as_array().unwrap();
    assert_eq!(
        crate::simulation::tests::support::hit_metadata(&report_noop, &receipts_noop[0])["packet"]
            ["damage_effect_id"],
        "GE_Player_Shinku_Melee1_1_Damage"
    );
    assert_eq!(
        crate::simulation::tests::support::hit_metadata(&report_noop, &receipts_noop[1])["packet"]
            ["damage_effect_id"],
        "GE_Player_Shinku_Melee1_2_Damage"
    );
    assert_eq!(
        crate::simulation::tests::support::hit_metadata(&report_noop, &receipts_noop[2])["packet"]
            ["damage_effect_id"],
        "GE_Player_Shinku_Melee1_2_1_Damage"
    );

    let mut req_exit = request();
    let mut ally = req_exit.actors[0].clone();
    ally.character_id = "character:1019".into();
    ally.slot = 1;
    req_exit.actors.push(ally);
    req_exit.actions = vec![
        make_action(
            0,
            0,
            "GA_Shinku_Melee",
            "GE_Player_Shinku_Melee1_1_Damage",
            0,
            0,
        ),
        GameActionCommand::SwitchActor {
            timestamp_us: 100_000,
            target_actor_index: 1,
            cooldown_us: 0,
        },
        GameActionCommand::SwitchActor {
            timestamp_us: 200_000,
            target_actor_index: 0,
            cooldown_us: 0,
        },
        make_action(
            300_000,
            0,
            "GA_Shinku_Melee",
            "GE_Player_Shinku_Melee1_1_Damage",
            0,
            0,
        ),
    ];
    let report_exit = run_game_scenario(&req_exit, &ExecutionLimits::default()).unwrap();
    assert_eq!(report_exit["hits_settled"], 2);
    let receipts_exit = report_exit["hit_receipts"].as_array().unwrap();
    assert_eq!(
        crate::simulation::tests::support::hit_metadata(&report_exit, &receipts_exit[0])["packet"]
            ["damage_effect_id"],
        "GE_Player_Shinku_Melee1_1_Damage"
    );
    assert_eq!(
        crate::simulation::tests::support::hit_metadata(&report_exit, &receipts_exit[1])["packet"]
            ["damage_effect_id"],
        "GE_Player_Shinku_Melee1_1_Damage"
    );
}

#[test]
fn shinku_normal_chain_strict_and_pending_final_stage() {
    let mut req = request();
    req.actors[0].talent_levels = None;
    req.actors[0].purchased_skill_level = 1;
    let report = run_game_scenario(&req, &ExecutionLimits::default()).unwrap();
    assert_eq!(
        report["execution_completed"], true,
        "{} {}",
        report["halt_diagnostic"], report["rejected_action"]
    );
    assert_eq!(report["hits_settled"], 1);

    let mut req_exit = request();
    let mut ally = req_exit.actors[0].clone();
    ally.character_id = "character:1019".into();
    ally.slot = 1;
    req_exit.actors.push(ally);
    req_exit.actions = (0..3)
        .map(|index| {
            make_action(
                index * 100_000,
                0,
                "GA_Shinku_Melee",
                "GE_Player_Shinku_Melee1_1_Damage",
                0,
                0,
            )
        })
        .collect();
    req_exit.actions.push(GameActionCommand::SwitchActor {
        timestamp_us: 200_050,
        target_actor_index: 1,
        cooldown_us: 0,
    });
    req_exit.relative_duration_us = 200_150;
    let report_exit = run_game_scenario(&req_exit, &ExecutionLimits::default()).unwrap();
    assert_eq!(report_exit["execution_completed"], true);
    assert_eq!(report_exit["hits_settled"], 7);
    let receipts = report_exit["hit_receipts"].as_array().unwrap();
    for receipt in &receipts[3..7] {
        assert_eq!(receipt["actor_index"], 0);
    }
    assert_eq!(
        crate::simulation::tests::support::hit_metadata(&report_exit, &receipts[3])["packet"]["damage_effect_id"],
        "GE_Player_Shinku_Melee1_3_Damage"
    );
    assert_eq!(
        crate::simulation::tests::support::hit_metadata(&report_exit, &receipts[4])["packet"]["damage_effect_id"],
        "GE_Player_Shinku_Melee1_3_1_Damage"
    );
    assert_eq!(
        crate::simulation::tests::support::hit_metadata(&report_exit, &receipts[5])["packet"]["damage_effect_id"],
        "GE_Player_Shinku_Melee1_3_2_Damage"
    );
    assert_eq!(
        crate::simulation::tests::support::hit_metadata(&report_exit, &receipts[6])["packet"]["damage_effect_id"],
        "GE_Player_Shinku_Melee1_3_3_Damage"
    );
}

#[test]
fn shinku_skill_and_burst_deliver_the_native_packet_counts() {
    for (ability, primary, expected_hits) in [
        ("GA_Shinku_Skill", "GE_Player_Shinku_Skill1_1_Damage", 3),
        (
            "GA_Shinku_UltraSkill",
            "GE_Player_Shinku_UltraSkill1_Damage",
            9,
        ),
    ] {
        let mut req = request();
        req.actors[0].talent_levels = None;
        req.actors[0].purchased_skill_level = 8;
        req.actions = vec![make_action(0, 0, ability, primary, 0, 0)];
        let report = run_game_scenario(&req, &ExecutionLimits::default()).unwrap();
        assert_eq!(
            report["execution_completed"], true,
            "{} {}",
            report["halt_diagnostic"], report["rejected_action"]
        );
        assert_eq!(report["hits_settled"], expected_hits);
    }
}

#[test]
fn shinku_crimson_judgment_and_dragonflame_inputs_deliver_one_talent_scaled_packet() {
    let packets: [(&str, [u16; 9]); 2] = [
        (
            "GE_Player_Shinku_UltraSkillPre_Rage_Damage",
            [600, 648, 700, 756, 816, 882, 952, 1028, 1111],
        ),
        (
            "GE_Player_Shinku_UltraSkill_Rage_Damage",
            [200, 216, 233, 252, 272, 294, 317, 343, 370],
        ),
    ];

    for (packet_id, rates) in packets {
        for (level, rate) in (1_u32..=9).zip(rates) {
            let mut req = request();
            req.actors[0].talent_levels = Some([1, 1, level]);
            req.actors[0].initial_energy = 0;
            req.actions = vec![make_action(0, 0, "GA_Shinku_UltraSkill", packet_id, 0, 0)];
            let report = run_game_scenario(&req, &ExecutionLimits::default()).unwrap();
            assert_eq!(
                report["execution_completed"], true,
                "{} {}",
                report["halt_diagnostic"], report["rejected_action"]
            );
            assert_eq!(report["hits_settled"], 1);
            assert_eq!(
                crate::simulation::tests::support::json_hit_at(&report, 0)["action"]["ability_id"],
                "GA_Shinku_UltraSkill"
            );
            assert_eq!(
                crate::simulation::tests::support::json_hit_at(&report, 0)["packet"]["damage_effect_id"],
                packet_id
            );
            // Passive 2 Wrathscale (BT >= 4 non-boss): +50% DMG on UltraSkill packets -> (3/2) * (1/2) DEF = 3/4
            assert_eq!(
                report["hit_receipts"][0]["non_crit_damage"],
                fraction_json(u128::from(rate) * 3, 4)
            );
            assert_eq!(
                super::support::hit_metadata(&report, &report["hit_receipts"][0])["packet"]["native_damage_source_category"],
                "EExecutionDamageSourceCategory::DAMAGE_SOURCE_CATEGORY_Q"
            );
        }
    }

    let mut sequence = request();
    sequence.actions = vec![
        make_action(
            0,
            0,
            "GA_Shinku_UltraSkill",
            "GE_Player_Shinku_UltraSkill1_Damage",
            60,
            0,
        ),
        make_action(
            1_000_000,
            0,
            "GA_Shinku_UltraSkill",
            "GE_Player_Shinku_UltraSkillPre_Rage_Damage",
            0,
            0,
        ),
        make_action(
            2_000_000,
            0,
            "GA_Shinku_UltraSkill",
            "GE_Player_Shinku_UltraSkill_Rage_Damage",
            0,
            0,
        ),
    ];
    let report = run_game_scenario(&sequence, &ExecutionLimits::default()).unwrap();
    assert_eq!(
        report["execution_completed"], true,
        "{} {}",
        report["halt_diagnostic"], report["rejected_action"]
    );
    assert_eq!(report["hits_settled"], 11);
    assert_eq!(
        crate::simulation::tests::support::json_hit_at(&report, 9)["packet"]["damage_effect_id"],
        "GE_Player_Shinku_UltraSkillPre_Rage_Damage"
    );
    // Surging Crimson (+30%) + Passive 2 non-boss (+50%) = +80% (9/5), over 1/2 DEF = 9/10.
    assert_eq!(
        report["hit_receipts"][9]["non_crit_damage"],
        fraction_json(600 * 9, 10)
    );
    assert_eq!(
        crate::simulation::tests::support::json_hit_at(&report, 10)["packet"]["damage_effect_id"],
        "GE_Player_Shinku_UltraSkill_Rage_Damage"
    );
    assert_eq!(
        report["hit_receipts"][10]["non_crit_damage"],
        fraction_json(200 * 9, 10)
    );
    assert_eq!(report["final_actor_states"][0]["energy"], 0);
    assert_eq!(report["final_actor_states"][0]["spent_energy"], 60);
}

#[test]
fn shinku_direct_followup_packet_requires_exact_strict_acceptance() {
    let mut req = request();
    req.actors[0].talent_levels = None;
    req.actors[0].purchased_skill_level = 8;
    req.actions = vec![make_action(
        0,
        0,
        "GA_Shinku_UltraSkill",
        "GE_Player_Shinku_UltraSkillPre_Rage_Damage",
        0,
        0,
    )];
    let report = run_game_scenario(&req, &ExecutionLimits::default()).unwrap();
    assert_eq!(
        report["execution_completed"], true,
        "{} {}",
        report["halt_diagnostic"], report["rejected_action"]
    );
    assert_eq!(report["hits_settled"], 1);
}

#[test]
fn shinku_two_continuing_cycles_preserve_resources_and_state() {
    let source = "
        options iteration=1 duration=140 crit=fixed;
        shinku char lvl=80/80 awakening=[1,2,3,4,5,6] talent=8,8,8 qte=8 start_energy=60;
        mint char lvl=80/80 awakening=0 talent=1,1,1 qte=1;
        target hp=100000000 def=1080 resist%=0;
        active shinku;
        repeat 2 {
            shinku skill; shinku burst; shinku attack:5;
            mint swap; mint attack;
            shinku swap;
            repeat 8 { shinku attack:5; }
        }
    ";
    let req = super::support::live_source_request(source);
    let report = super::edgar_full::run(&req);
    let owner = &report["final_actor_states"][0];
    assert_eq!(owner["spent_energy"], 120);
    assert_eq!(owner["energy_conserved"], true);
    assert!(
        report["hit_receipts"]
            .as_array()
            .unwrap()
            .iter()
            .any(|hit| hit["actor_index"] == 1)
    );
    let second = run_game_scenario(&req, &ExecutionLimits::default()).unwrap();
    assert_eq!(report["hit_receipts"], second["hit_receipts"]);
    assert_eq!(report["final_actor_states"], second["final_actor_states"]);
}

#[test]
fn shinku_surging_crimson_full_rotation_loop() {
    let mut req = request();
    req.actors[0].talent_levels = Some([8, 8, 8]);

    let mut actions = Vec::new();

    // 1. Enter Surging Crimson with Ultimate (Crimson Fury) at t = 0 (13s duration, 9 hits)
    actions.push(make_action(
        0,
        0,
        "GA_Shinku_UltraSkill",
        "GE_Player_Shinku_UltraSkill1_Damage",
        0,
        0,
    ));

    // 2. 3 rounds of (5 Tidal Assault stages -> build >=12 Fading Reason -> Scarlet Descent, >=3.0s CD apart)
    for round in 0..3 {
        let base_us = 1_000_000 + round * 3_500_000;
        for stage in 0..5 {
            actions.push(make_action(
                base_us + stage * 400_000,
                0,
                "GA_Shinku_Melee",
                "GE_Player_Shinku_Melee1_1_Damage",
                0,
                0,
            ));
        }
        // Scarlet Descent: consumes 12 Fading Reason, grants +1 Crimson Judgment stack (2 hits)
        actions.push(make_action(
            base_us + 2_000_000,
            0,
            "GA_Shinku_Skill",
            "GE_Player_Shinku_Skill1_Rage_Damage",
            0,
            0,
        ));
    }

    // After 3 rounds: crimson_judgment_stacks = 3. Last Scarlet Descent at 10.0s.
    // 3. Remaining Surging Crimson <= 4.0s (expires at 13s/14s): 3 Crimson Judgment dashes
    for dash in 0..3 {
        actions.push(make_action(
            10_500_000 + dash * 500_000,
            0,
            "GA_Shinku_UltraSkill",
            "GE_Player_Shinku_UltraSkillPre_Rage_Damage",
            0,
            0,
        ));
    }

    // 4. Stacks exhausted: Dragonflame Verdict finisher at 12.0s (10 rapid flurry + 1 finisher nuke = 11 hits)
    actions.push(make_action(
        12_000_000,
        0,
        "GA_Shinku_UltraSkill",
        "GE_Player_Shinku_UltraSkill_Rage_Damage",
        0,
        20_000_000,
    ));

    req.actions = actions;

    let report = run_game_scenario(&req, &ExecutionLimits::default()).unwrap();
    assert_eq!(
        report["execution_completed"], true,
        "{} {}",
        report["halt_diagnostic"], report["rejected_action"]
    );
    assert_eq!(report["success"], true);

    // Hit breakdown:
    // Crimson Fury initial burst: 9 hits
    // 3 rounds * (Tidal Assault 5 stages [2+1+6+2+1=12 hits] + Scarlet Descent [2 hits]) = 42 hits
    // 3 Crimson Judgment dashes: 3 * 4 = 12 hits
    // Dragonflame Verdict finisher: 10 + 1 = 11 hits
    // Total = 9 + 42 + 12 + 11 = 74 hits!
    assert_eq!(report["hits_settled"], 74);

    // Verify finisher nuke is present and has 685.5% scaling rate at Lv8
    let receipts = report["hit_receipts"].as_array().unwrap();
    let finisher = receipts
        .iter()
        .find(|h| crate::simulation::tests::support::hit_metadata(&report, h)["packet"]["damage_effect_id"] == "GE_Player_Shinku_UltraSkill2_Rage_Damage")
        .expect("finisher nuke packet present");
    assert_eq!(finisher["scaling_rate"], "1371/200");
}

#[test]
fn shinku_a6_boosts_only_rage_skill_and_rage_burst_packets_and_skill_uses_3s_cd() {
    assert!(crate::characters::shinku::buff_duration("GA_Shinku_Skill").is_none());
    assert_eq!(
        crate::characters::shinku::buff_duration("GA_Shinku_UltraSkill"),
        Some(13_000_000)
    );
    let studio_req = serde_json::from_value(json!({
        "content_id": "ntesim-current",
        "character_id": "character:1076",
        "level": 80,
        "max_level": 80,
        "refinement": 1,
        "set_count": 0
    }))
    .unwrap();
    let projection = crate::build::studio_projection::project(
        ntesim_data::stat_projection::frozen_tables(),
        &studio_req,
    )
    .unwrap();
    let GameActionCommand::InvokeAbility { cooldown_us, .. } =
        &projection.public_actions["skill"].command
    else {
        panic!("expected ability command for shinku skill");
    };
    assert_eq!(*cooldown_us, 3_000_000);

    let mut req = request();
    req.actors[0].awakening = ntesim_data::AwakeningSelection::selected([6]).unwrap();

    // 1. Ordinary Skill before Burst: does not enter Surging Crimson, 3s CD allows recast after Burst.
    // 2. Initial Burst at 1s: enters Surging Crimson (+30% DMG); UltraSkill1..5 get Passive 2 (+50% non-boss), NOT A6 +30% ratio.
    // 3. Ordinary Skill at 4.5s (inside Surging Crimson): gets +30% DMG, NOT A6 +30% ratio.
    // 4. 5 Tidal Assault stages build >=12 Fading Reason -> Scarlet Descent -> Crimson Judgment -> Dragonflame Verdict (all get A6 +30% ratio; Verdict settles BEFORE EndVerdictRage clears Surging Crimson).
    req.actions = vec![
        make_action(
            0,
            0,
            "GA_Shinku_Skill",
            "GE_Player_Shinku_Skill1_1_Damage",
            0,
            3_000_000,
        ),
        make_action(
            1_000_000,
            0,
            "GA_Shinku_UltraSkill",
            "GE_Player_Shinku_UltraSkill1_Damage",
            0,
            20_000_000,
        ),
        make_action(
            8_500_000,
            0,
            "GA_Shinku_Melee",
            "GE_Player_Shinku_Melee1_1_Damage",
            0,
            0,
        ),
        make_action(
            9_000_000,
            0,
            "GA_Shinku_Melee",
            "GE_Player_Shinku_Melee1_1_Damage",
            0,
            0,
        ),
        make_action(
            9_400_000,
            0,
            "GA_Shinku_Melee",
            "GE_Player_Shinku_Melee1_1_Damage",
            0,
            0,
        ),
        make_action(
            9_800_000,
            0,
            "GA_Shinku_Melee",
            "GE_Player_Shinku_Melee1_1_Damage",
            0,
            0,
        ),
        make_action(
            10_200_000,
            0,
            "GA_Shinku_Melee",
            "GE_Player_Shinku_Melee1_1_Damage",
            0,
            0,
        ),
        make_action(
            10_800_000,
            0,
            "GA_Shinku_Skill",
            "GE_Player_Shinku_Skill1_Rage_Damage",
            0,
            0,
        ),
        make_action(
            18_000_000,
            0,
            "GA_Shinku_UltraSkill",
            "GE_Player_Shinku_UltraSkillPre_Rage_Damage",
            0,
            0,
        ),
        make_action(
            19_000_000,
            0,
            "GA_Shinku_UltraSkill",
            "GE_Player_Shinku_UltraSkill_Rage_Damage",
            0,
            0,
        ),
    ];

    let report = run_game_scenario(&req, &ExecutionLimits::default()).unwrap();
    assert_eq!(
        report["execution_completed"], true,
        "{} {}",
        report["halt_diagnostic"], report["rejected_action"]
    );
    let receipts = report["hit_receipts"].as_array().unwrap();
    let find_first = |effect_id: &str, min_time: u64| {
        receipts
            .iter()
            .find(|h| {
                crate::simulation::tests::support::hit_metadata(&report, h)["packet"]["damage_effect_id"] == effect_id && h["time_us"].as_u64().unwrap() >= min_time
            })
            .expect(effect_id)["non_crit_damage"]
            .clone()
    };

    // Pre-Burst Skill: no Surging Crimson, no A6 ratio.
    assert_eq!(
        find_first("GE_Player_Shinku_Skill1_1_Damage", 0),
        fraction_json(173, 2)
    );
    // Initial Burst inside Surging Crimson: +30% Rage + +50% Passive 2 (non-boss) = +80% (9/5), no A6 ratio.
    assert_eq!(
        find_first("GE_Player_Shinku_UltraSkill1_Damage", 1_000_000),
        fraction_json(185 * 9, 10)
    );
    assert_eq!(
        find_first("GE_Player_Shinku_UltraSkill5_Damage", 1_000_000),
        fraction_json(425 * 9, 10)
    );
    // Scarlet Descent: A6 +0.30 ratio + Surging +30% DMG (not UltraSkill -> no Passive 2).
    assert_eq!(
        find_first("GE_Player_Shinku_Skill1_Rage_Damage", 7_500_000),
        fraction_json((224 + 300) * 13, 20)
    );
    assert_eq!(
        find_first("GE_Player_Shinku_Skill2_Rage_Damage", 7_500_000),
        fraction_json((2176 + 300) * 13, 20)
    );
    // Crimson Judgment & Dragonflame Verdict: A6 +0.30 ratio + Surging +30% DMG + Passive 2 +50% DMG = +80% (9/5).
    assert_eq!(
        find_first("GE_Player_Shinku_UltraSkillPre_Rage_Damage", 18_000_000),
        fraction_json((600 + 300) * 9, 10)
    );
    assert_eq!(
        find_first("GE_Player_Shinku_UltraSkill_Rage_Damage", 19_000_000),
        fraction_json((200 + 300) * 9, 10)
    );
    assert_eq!(
        find_first("GE_Player_Shinku_UltraSkill2_Rage_Damage", 19_000_000),
        fraction_json((4000 + 300) * 9, 10)
    );
}

#[test]
fn shinku_cycle_accrual_and_zero_cycle_packets_match_client_heterochrome() {
    let mut req = request();

    // Burst (0, 7.25s pause -> expires 20.250242s) -> 5-stage Tidal Assault at 7.5..9.5s (21.598)
    // -> Scarlet Descent at 12.6s (8.900 + Watch #1 6.250 from 3.1s gap)
    // -> Crimson Judgment x4 at 17.0s (13.332 + Watch #2 12.500 from 4.4s gap; inside final 4s)
    // -> Dragonflame Verdict at 18.0s (0, 5.3s pause -> ends Surging Crimson)
    // -> Ordinary Skill at 23.5s (8.700) -> QTE at 24.5s (0).
    // Total Cycle raw = 21.598 + 8.700 + 8.900 + 13.332 + 3*6.250 = 71.280.
    req.relative_duration_us = 25_000_000;
    let mut actions = vec![make_action(
        0,
        0,
        "GA_Shinku_UltraSkill",
        "GE_Player_Shinku_UltraSkill1_Damage",
        60,
        0,
    )];
    for stage in 0..5 {
        actions.push(make_action(
            7_500_000 + stage * 500_000,
            0,
            "GA_Shinku_Melee",
            "GE_Player_Shinku_Melee1_1_Damage",
            0,
            0,
        ));
    }
    actions.push(make_action(
        12_600_000,
        0,
        "GA_Shinku_Skill",
        "GE_Player_Shinku_Skill1_Rage_Damage",
        0,
        0,
    ));
    actions.push(make_action(
        17_000_000,
        0,
        "GA_Shinku_UltraSkill",
        "GE_Player_Shinku_UltraSkillPre_Rage_Damage",
        0,
        0,
    ));
    actions.push(make_action(
        18_000_000,
        0,
        "GA_Shinku_UltraSkill",
        "GE_Player_Shinku_UltraSkill_Rage_Damage",
        0,
        0,
    ));
    actions.push(make_action(
        23_500_000,
        0,
        "GA_Shinku_Skill",
        "GE_Player_Shinku_Skill1_1_Damage",
        0,
        3_000_000,
    ));
    actions.push(make_action(
        24_500_000,
        0,
        "GA_Shinku_QTE",
        "GE_Player_Shinku_QTE_Damage",
        0,
        0,
    ));
    req.actions = actions;

    let report = run_game_scenario(&req, &ExecutionLimits::default()).unwrap();
    assert_eq!(
        report["execution_completed"], true,
        "{} {}",
        report["halt_diagnostic"], report["rejected_action"]
    );
    assert_eq!(report["final_actor_states"][0]["cycle"]["current"], 71);

    let cycle_events: Vec<&serde_json::Value> = report["trace"]
        .as_array()
        .unwrap()
        .iter()
        .filter(|e| e["event_kind"] == "packet_cycle_grant")
        .collect();
    // 12 Tidal Assault + 3 Skill + 2 Scarlet Descent + 4 Crimson Judgment + 2 Watch = 23 Cycle-granting hits.
    assert_eq!(cycle_events.len(), 23);
    for zero_id in [
        "GE_Player_Shinku_UltraSkill1_Damage",
        "GE_Player_Shinku_UltraSkill2_Damage",
        "GE_Player_Shinku_UltraSkill3_Damage",
        "GE_Player_Shinku_UltraSkill4_Damage",
        "GE_Player_Shinku_UltraSkill5_Damage",
        "GE_Player_Shinku_UltraSkill_Rage_Damage",
        "GE_Player_Shinku_UltraSkill2_Rage_Damage",
        "GE_Player_Shinku_QTE_Damage",
    ] {
        assert!(
            !cycle_events
                .iter()
                .any(|e| e["data"]["damage_effect_id"] == zero_id),
            "{zero_id} must not grant cycle"
        );
    }
    let last_event = cycle_events.last().unwrap();
    assert_eq!(last_event["data"]["exact_carry"], "7/25");
}

mod full_kit;
mod multi_target;
mod pre_dawn;
