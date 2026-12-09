use super::*;
use crate::simulation::tests::support::formula_damage_total;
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
    req.actors[0].character_id = "character:1070".into();
    req.actors[0].weapon_id.clear();
    req.actors[0].gear_procs.clear();
    req.actors[0].set_id = None;
    req.actors[0].talent_levels = Some([1; 3]);
    req.actors[0].character_max_level = Some(80);
    req.actors[0].character_level = 80;
    req.actors[0].static_stats.base_atk = 1000;
    req.actors[0].static_stats.atk = Ratio {
        numerator: 1000,
        denominator: 1,
    };
    req.actors[0].static_stats.elemental_bonus = Ratio::zero();
    req.actors[0].initial_energy = 120;
    req.actors[0].energy_capacity = 120;
    req.targets[0].resistance = Ratio::zero();
    req.targets[0].level = 80;
    req.actions = vec![make_action(
        0,
        0,
        "GA_Mitsuki_Melee",
        "GE_Player_Mitsuki_Melee1_Damage",
        0,
        0,
    )];
    req
}

fn source_request(rotation: &str) -> GameScenarioRequest {
    super::support::live_source_request(&format!(
        "options duration=30 crit=fixed;
        aurelia char lvl=80/80 awakening=[] talent=1,1,1 qte=1 start_energy=120;
        mint char lvl=80/80 awakening=[] talent=1,1,1 qte=1;
        target hp=100000000 def=1080 resist%=0; active aurelia;
        {rotation}"
    ))
}

fn with_source_rotation(mut request: GameScenarioRequest, rotation: &str) -> GameScenarioRequest {
    let source = source_request(rotation);
    request.action_timing = source.action_timing;
    request.action_admission_order = source.action_admission_order;
    request.input_time_contexts = source.input_time_contexts;
    request.actions = source.actions;
    request
}

#[test]
fn aurelia_normal_chain_damage_multiplicity_loop_and_resonance() {
    let fixture = with_source_rotation(request(), "aurelia attack:5;");
    for (level, awakening, coefficients) in [
        (1, 0, [347, 630, 300, 300, 300, 99, 99, 99, 99, 347]),
        (8, 0, [595, 1080, 514, 514, 514, 170, 170, 170, 170, 595]),
        (8, 3, [642, 1166, 555, 555, 555, 183, 183, 183, 183, 642]),
    ] {
        let mut req = fixture.clone();
        req.actors[0].talent_levels = Some([level, 1, 1]);
        req.actors[0].awakening = ntesim_data::AwakeningSelection::prefix(awakening);
        let report = run_game_scenario(&req, &ExecutionLimits::default()).unwrap();
        assert_eq!(
            report["execution_completed"], true,
            "{} {}",
            report["halt_diagnostic"], report["rejected_action"]
        );
        assert_eq!(report["hits_settled"], 10);
        // The three Legato 3 bullets each add one percent of 1000 base ATK.
        let atk_pct = [100, 100, 100, 101, 102, 103, 103, 103, 103, 103];
        let mut total = ExactFraction::new(0, 1).unwrap();
        for ((hit, coefficient), atk_pct) in report["hit_receipts"]
            .as_array()
            .unwrap()
            .iter()
            .zip(coefficients)
            .zip(atk_pct)
        {
            let expected = ExactFraction::new(coefficient * atk_pct, 200).unwrap();
            assert_eq!(hit["non_crit_damage"], json!(expected));
            total = total.add(expected).unwrap();
        }
        assert_eq!(formula_damage_total(&report), total);
        let stages = [1, 2, 3, 3, 3, 4, 4, 4, 4, 1];
        for (hit, stage) in report["hit_receipts"]
            .as_array()
            .unwrap()
            .iter()
            .zip(stages)
        {
            assert_eq!(
                crate::simulation::tests::support::hit_metadata(&report, hit)["packet"]["damage_effect_id"],
                format!("GE_Player_Mitsuki_Melee{stage}_Damage")
            );
        }
    }
}

#[test]
fn aurelia_normal_chain_reset_and_noop_boundaries() {
    for (between, next_stage) in [
        ("wait(2000001us);", 1),
        ("wait(2);", 2),
        ("aurelia skill;", 1),
        ("mint swap; aurelia swap;", 1),
        ("aurelia swap;", 2),
    ] {
        let req = source_request(&format!("aurelia attack; {between} aurelia attack;"));
        let report = run_game_scenario(&req, &ExecutionLimits::default()).unwrap();
        assert_eq!(
            report["execution_completed"], true,
            "{} {}",
            report["halt_diagnostic"], report["rejected_action"]
        );
        assert_eq!(
            crate::simulation::tests::support::hit_metadata(
                &report,
                report["hit_receipts"].as_array().unwrap().last().unwrap()
            )["packet"]["damage_effect_id"],
            format!("GE_Player_Mitsuki_Melee{next_stage}_Damage"),
            "{between}"
        );
    }
}

#[test]
fn aurelia_fourth_normal_delivers_the_full_train_through_the_last_contact() {
    let mut req = with_source_rotation(request(), "aurelia attack:4;");
    req.actors[0].talent_levels = None;
    req.actors[0].purchased_skill_level = 1;
    let fourth_start = req.actions[3].timestamp_us();
    req.relative_duration_us = fourth_start + 588_609;
    let pending = run_game_scenario(&req, &ExecutionLimits::default()).unwrap();
    assert_eq!(pending["hits_settled"], 8);
    req.relative_duration_us += 1;
    let delivered = run_game_scenario(&req, &ExecutionLimits::default()).unwrap();
    assert_eq!(delivered["hits_settled"], 9);
    for hit in &delivered["hit_receipts"].as_array().unwrap()[5..] {
        assert_eq!(hit["actor_index"], 0);
        assert_eq!(
            crate::simulation::tests::support::hit_metadata(&delivered, hit)["packet"]["damage_effect_id"],
            "GE_Player_Mitsuki_Melee4_Damage"
        );
    }
}

#[test]
fn aurelia_normal_chain_samples_cadenza_crit_at_delivery_expiry() {
    let mut req = with_source_rotation(
        request(),
        "aurelia skill; wait_until(11.73); aurelia attack:3;",
    );
    req.actors[0].awakening = ntesim_data::AwakeningSelection::prefix(1);
    req.actors[0].static_stats.crit_rate = Ratio {
        numerator: 1,
        denominator: 20,
    };
    // Cadenza expires at 12.828678s, between the first and second Legato 3 contacts.
    let report = run_game_scenario(&req, &ExecutionLimits::default()).unwrap();
    assert_eq!(
        report["execution_completed"], true,
        "{} {}",
        report["halt_diagnostic"], report["rejected_action"]
    );
    assert_eq!(report["hits_settled"], 6);
    let hits = report["hit_receipts"].as_array().unwrap();
    for (bullet, (effect, rate, damage)) in hits[3..].iter().zip([
        ("GE_Player_Mitsuki_Melee3_Power_Damage", "1/5", "255/1"),
        ("GE_Player_Mitsuki_Melee3_Damage", "1/20", "303/2"),
        ("GE_Player_Mitsuki_Melee3_Damage", "1/20", "153/1"),
    ]) {
        assert_eq!(
            crate::simulation::tests::support::hit_metadata(&report, bullet)["packet"]["damage_effect_id"],
            effect
        );
        assert_eq!(bullet["crit_rate"], rate);
        assert_eq!(bullet["non_crit_damage"], damage);
    }
}

#[test]
fn aurelia_normal_skill_and_burst_use_native_talent_coefficients_and_resonance_bonus() {
    // Normal attack (GA_Mitsuki_Melee / GE_Player_Mitsuki_Melee1_Damage)
    // Coeffs: Lv1 = 0.347, Lv8 = 0.595, Lv9 (A3 resonance) = 0.642.
    // At A0: ATK = 1000, DEF factor = 0.5.
    //   Lv1: 1000 * 0.347 * 0.5 = 347 / 2
    //   Lv8: 1000 * 0.595 * 0.5 = 595 / 2
    // At A3: resonance_3 grants +1 level -> Lv9:
    //   Lv9: 1000 * 0.642 * 0.5 = 321 / 1
    for (level, awakening, expected_num, expected_den) in [
        (1, 0, 347, 2),
        (8, 0, 595, 2),
        (8, 1, 595, 2),
        (8, 3, 321, 1),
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

    // Skill (GA_Mitsuki_Skill / GE_Player_Mitsuki_Skill_Damage)
    // Coeffs: Lv1 = 1.000, Lv8 = 1.714, Lv9 (A3 resonance) = 1.851.
    // At A0: ATK = 1000, DEF factor = 0.5.
    //   Lv1: 1000 * 1.000 * 0.5 = 500 / 1
    //   Lv8: 1000 * 1.714 * 0.5 = 857 / 1
    // At A3: resonance_3 grants +1 level -> Lv9:
    //   Lv9: 1000 * 1.851 * 0.5 = 1851 / 2
    for (level, awakening, expected_num, expected_den) in
        [(1, 0, 500, 1), (8, 0, 857, 1), (8, 3, 1851, 2)]
    {
        let mut req = request();
        req.actors[0].talent_levels = Some([1, level, 1]);
        req.actors[0].awakening = ntesim_data::AwakeningSelection::prefix(awakening);
        req.actions = vec![make_action(
            0,
            0,
            "GA_Mitsuki_Skill",
            "GE_Player_Mitsuki_Skill_Damage",
            0,
            11_000_000,
        )];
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
            "EExecutionDamageSourceCategory::DAMAGE_SOURCE_CATEGORY_E"
        );
    }

    // Burst (GA_Mitsuki_UltraSkill / GE_Player_Mitsuki_UltraSkill_Damage + child packets)
    // Coeffs:
    //   UltraSkill1: Lv1 = 0.890, Lv8 = 1.525, Lv9 (A3 resonance) = 1.647.
    //   UltraSkill2: Lv1 = 0.552, Lv8 = 0.946, Lv9 (A3 resonance) = 1.022.
    // At A0: ATK = 1000, DEF factor = 0.5.
    //   Lv1:
    //     UltraSkill1 (5 hits): 1000 * 0.890 * 0.5 = 445 / 1
    //     UltraSkill2 (1 hit):  1000 * 0.552 * 0.5 = 276 / 1
    //     Total: 5 * 445 + 276 = 2501 / 1
    //   Lv8:
    //     UltraSkill1 (5 hits): 1000 * 1.525 * 0.5 = 1525 / 2
    //     UltraSkill2 (1 hit):  1000 * 0.946 * 0.5 = 473 / 1
    //     Total: 5 * (1525 / 2) + 473 = 8571 / 2
    //   Lv8 A3: Resonance 3 selects Lv9. Burst alone does not grant Cadenza.
    //     UltraSkill1 (5 hits): 1000 * 1.647 * 0.5 = 1647 / 2
    //     UltraSkill2 (1 hit):  1000 * 1.022 * 0.5 = 511 / 1
    //     Total: 5 * (1647 / 2) + 511 = 9257 / 2
    for (level, awakening, u1, u2, total) in [
        (1, 0, (445, 1), (276, 1), (2501, 1)),
        (8, 0, (1525, 2), (473, 1), (8571, 2)),
        (8, 3, (1647, 2), (511, 1), (9257, 2)),
    ] {
        let mut req = request();
        req.actors[0].talent_levels = Some([1, 1, level]);
        req.actors[0].awakening = ntesim_data::AwakeningSelection::prefix(awakening);
        req.actions = vec![make_action(
            0,
            0,
            "GA_Mitsuki_UltraSkill",
            "GE_Player_Mitsuki_UltraSkill_Damage",
            100,
            20_000_000,
        )];
        let report = run_game_scenario(&req, &ExecutionLimits::default()).unwrap();
        assert_eq!(
            report["execution_completed"], true,
            "{} {}",
            report["halt_diagnostic"], report["rejected_action"]
        );
        assert_eq!(report["hits_settled"], 6);
        let receipts = report["hit_receipts"].as_array().unwrap();
        assert_eq!(receipts.len(), 6);
        for receipt in &receipts[..5] {
            assert_eq!(
                receipt["non_crit_damage"],
                json!(format!("{}/{}", u1.0, u1.1))
            );
            assert_eq!(
                crate::simulation::tests::support::hit_metadata(&report, receipt)["packet"]["damage_effect_id"],
                "GE_Player_Mitsuki_UltraSkill_Damage"
            );
            assert_eq!(
                super::support::hit_metadata(&report, receipt)["packet"]["native_damage_source_category"],
                "EExecutionDamageSourceCategory::DAMAGE_SOURCE_CATEGORY_Q"
            );
        }
        assert_eq!(
            receipts[5]["non_crit_damage"],
            json!(format!("{}/{}", u2.0, u2.1))
        );
        assert_eq!(
            crate::simulation::tests::support::hit_metadata(&report, &receipts[5])["packet"]["damage_effect_id"],
            "GE_Player_Mitsuki_UltraSkill_Damage2"
        );
        assert_eq!(
            super::support::hit_metadata(&report, &receipts[5])["packet"]["native_damage_source_category"],
            "EExecutionDamageSourceCategory::DAMAGE_SOURCE_CATEGORY_Q"
        );
        assert_eq!(
            serde_json::json!(formula_damage_total(&report)),
            json!(format!("{}/{}", total.0, total.1))
        );
    }
}

#[test]
fn aurelia_a1_and_a5_crit_rate_modifiers() {
    // A1: Skill cast enters Cadenza, granting +15% Crit Rate (3/20).
    // With 5% (1/20) base, total is 20% (1/5).
    let mut req_a1 = request();
    req_a1.actors[0].awakening = ntesim_data::AwakeningSelection::prefix(1);
    req_a1.actors[0].static_stats.crit_rate = Ratio {
        numerator: 1,
        denominator: 20,
    };
    req_a1.actions = vec![make_action(
        0,
        0,
        "GA_Mitsuki_Skill",
        "GE_Player_Mitsuki_Skill_Damage",
        0,
        11_000_000,
    )];
    let report_a1 = run_game_scenario(&req_a1, &ExecutionLimits::default()).unwrap();
    assert_eq!(report_a1["execution_completed"], true);
    assert_eq!(report_a1["hits_settled"], 1);
    assert_eq!(report_a1["hit_receipts"][0]["crit_rate"], json!("1/5"));

    // A5: Canon Chorus (UltraSkill) in Cadenza receives A1 (+15%) + A5 (+15%) = +30% (3/10).
    // With 5% (1/20) base, total is 35% (7/20) across all 6 hits.
    let mut req_a5 = request();
    req_a5.actors[0].awakening = ntesim_data::AwakeningSelection::prefix(5);
    req_a5.actors[0].static_stats.crit_rate = Ratio {
        numerator: 1,
        denominator: 20,
    };
    req_a5.actions = vec![
        make_action(
            0,
            0,
            "GA_Mitsuki_Skill",
            "GE_Player_Mitsuki_Skill_Damage",
            0,
            11_000_000,
        ),
        make_action(
            2_000_000,
            0,
            "GA_Mitsuki_UltraSkill",
            "GE_Player_Mitsuki_UltraSkill_Damage",
            100,
            20_000_000,
        ),
    ];
    let report_a5 = run_game_scenario(&req_a5, &ExecutionLimits::default()).unwrap();
    assert_eq!(report_a5["execution_completed"], true);
    assert_eq!(report_a5["hits_settled"], 7);
    for receipt in &report_a5["hit_receipts"].as_array().unwrap()[1..] {
        assert_eq!(receipt["crit_rate"], json!("7/20"));
    }
}

#[test]
fn aurelia_explicit_skill_uses_the_authored_hit_time() {
    let mut req = request();
    req.relative_duration_us = 1_000_000;
    let mut skill = make_action(
        0,
        0,
        "GA_Mitsuki_Skill",
        "GE_Player_Mitsuki_Skill_Damage",
        0,
        0,
    );
    if let GameActionCommand::InvokeAbility { hit_delay_us, .. } = &mut skill {
        *hit_delay_us = 200_000;
    }
    req.actions = vec![skill];
    let report = run_game_scenario(&req, &ExecutionLimits::default()).unwrap();
    assert_eq!(report["execution_completed"], true);
    assert_eq!(report["hit_receipts"][0]["time_us"], 200_000);
}

#[test]
fn aurelia_skill_settles_before_switch_and_skips_a_defeated_target() {
    let req = source_request("aurelia skill; mint swap;");
    let report = run_game_scenario(&req, &ExecutionLimits::default()).unwrap();
    assert_eq!(
        report["execution_completed"], true,
        "{} {}",
        report["halt_diagnostic"], report["rejected_action"]
    );
    assert_eq!(report["hits_settled"], 1);
    assert_eq!(report["hit_receipts"][0]["actor_index"], 0);

    let mut early = req.clone();
    early.actions[1].set_timestamp_us(1_128_080);
    early.input_time_contexts.clear();
    let denied = run_game_scenario(&early, &ExecutionLimits::default()).unwrap();
    assert_eq!(
        denied["rejected_action"]["reason"],
        json!({"kind":"recovery","until_us":1_128_081})
    );

    let mut req_dead = request();
    req_dead.targets[0].hp_current = 0;
    let report_dead = run_game_scenario(&req_dead, &ExecutionLimits::default()).unwrap();
    assert_eq!(report_dead["execution_completed"], true);
    assert_eq!(report_dead["hits_settled"], 0);
}

#[test]
fn aurelia_two_skill_one_burst_rotation_hit_count_and_energy() {
    let req = source_request("aurelia skill; aurelia burst; wait_until(21); aurelia skill;");
    let report = run_game_scenario(&req, &ExecutionLimits::default()).unwrap();
    assert_eq!(
        report["execution_completed"], true,
        "{} {}",
        report["halt_diagnostic"], report["rejected_action"]
    );
    assert_eq!(report["hits_settled"], 8);
    assert_eq!(report["final_actor_states"][0]["spent_energy"], 120);
}

#[test]
fn aurelia_air_and_evade_packets_match_rates_energy_and_plunge_resets_legato() {
    let packets: [(&str, [u16; 9], &str); 2] = [
        (
            "GE_Player_Mitsuki_AirAttack_Damage",
            [1300, 1404, 1516, 1638, 1769, 1910, 2063, 2228, 2406],
            "EExecutionDamageSourceCategory::DAMAGE_SOURCE_CATEGORY_X",
        ),
        (
            "GE_Player_Mitsuki_EvadeBranch_Damage",
            [258, 279, 301, 325, 351, 379, 409, 442, 478],
            "EExecutionDamageSourceCategory::DAMAGE_SOURCE_CATEGORY_A",
        ),
    ];

    for (packet_id, rates, category) in packets {
        for (level, rate) in (1_u32..=9).zip(rates) {
            let mut req = request();
            req.actors[0].talent_levels = Some([level, 1, 1]);
            req.actors[0].initial_energy = 0;
            req.actions = vec![make_action(0, 0, "GA_Mitsuki_Melee", packet_id, 0, 0)];
            let report = run_game_scenario(&req, &ExecutionLimits::default()).unwrap();
            let (contacts, expected_energy, expected_remainder) =
                if packet_id == "GE_Player_Mitsuki_AirAttack_Damage" {
                    (1, 6, "1/2")
                } else {
                    (4, 5, "1/5")
                };
            assert_eq!(
                report["execution_completed"], true,
                "{} {}",
                report["halt_diagnostic"], report["rejected_action"]
            );
            assert_eq!(report["hits_settled"], contacts);
            for (index, hit) in report["hit_receipts"]
                .as_array()
                .unwrap()
                .iter()
                .enumerate()
            {
                assert_eq!(
                    crate::simulation::tests::support::hit_metadata(&report, hit)["action"]["ability_id"],
                    "GA_Mitsuki_Melee"
                );
                assert_eq!(
                    crate::simulation::tests::support::hit_metadata(&report, hit)["packet"]["damage_effect_id"],
                    packet_id
                );
                let expected =
                    ExactFraction::new(u128::from(rate) * (100 + index as u128), 200).unwrap();
                assert_eq!(hit["non_crit_damage"], json!(expected));
                assert_eq!(
                    super::support::hit_metadata(&report, hit)["packet"]["native_damage_source_category"],
                    category
                );
            }
            assert_eq!(report["final_actor_states"][0]["energy"], expected_energy);
            assert_eq!(
                report["final_actor_states"][0]["charge_remainder"],
                expected_remainder
            );
        }
    }

    let chain = source_request(
        "aurelia attack; aurelia plunge[airtime=0.5,height_bonus%=0.5]; aurelia attack;",
    );
    let report = run_game_scenario(&chain, &ExecutionLimits::default()).unwrap();
    let effects: Vec<_> = report["hit_receipts"]
        .as_array()
        .unwrap()
        .iter()
        .map(|receipt| crate::simulation::tests::support::hit_metadata(&report, receipt)["packet"]["damage_effect_id"].as_str().unwrap())
        .collect();
    assert_eq!(
        effects,
        [
            "GE_Player_Mitsuki_Melee1_Damage",
            "GE_Player_Mitsuki_AirAttack_Damage",
            "GE_Player_Mitsuki_Melee1_Damage"
        ]
    );
}

#[test]
fn aurelia_direct_packet_input_requires_exact_strict_acceptance() {
    let mut req = request();
    req.actors[0].talent_levels = None;
    req.actions = vec![make_action(
        0,
        0,
        "GA_Mitsuki_Melee",
        "GE_Player_Mitsuki_AirAttack_Damage",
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
fn aurelia_multi_target_all_in_range_skill_and_burst() {
    let mut req = request();
    let mut target2 = req.targets[0].clone();
    target2.target_index = 1;
    req.targets.push(target2);

    // Test Skill across 2 targets: 1 hit each = 2 hits
    req.actions = vec![make_action(
        0,
        0,
        "GA_Mitsuki_Skill",
        "GE_Player_Mitsuki_Skill_Damage",
        0,
        11_000_000,
    )];
    let report = run_game_scenario(&req, &ExecutionLimits::default()).unwrap();
    assert_eq!(
        report["execution_completed"], true,
        "{} {}",
        report["halt_diagnostic"], report["rejected_action"]
    );
    assert_eq!(report["hits_settled"], 2);
    assert_eq!(report["hit_receipts"][0]["target_index"], 0);
    assert_eq!(report["hit_receipts"][1]["target_index"], 1);

    // Test Burst across 2 targets: 6 hits each = 12 hits
    let mut req_burst = request();
    let mut target2 = req_burst.targets[0].clone();
    target2.target_index = 1;
    req_burst.targets.push(target2);
    req_burst.actors[0].initial_energy = 100;
    req_burst.actions = vec![make_action(
        0,
        0,
        "GA_Mitsuki_UltraSkill",
        "GE_Player_Mitsuki_UltraSkill_Damage",
        100,
        20_000_000,
    )];
    let report_burst = run_game_scenario(&req_burst, &ExecutionLimits::default()).unwrap();
    assert_eq!(report_burst["execution_completed"], true);
    assert_eq!(report_burst["hits_settled"], 12);

    req_burst.actors[0].talent_levels = None;
    req_burst.actors[0].purchased_skill_level = 8;
    let report_strict = run_game_scenario(&req_burst, &ExecutionLimits::default()).unwrap();
    assert_eq!(report_strict["execution_completed"], true);
    assert_eq!(report_strict["hits_settled"], 12);
}

#[test]
fn aurelia_riposte_from_critical_dodge_consumed_once_and_grants_energy() {
    let mut req = request();
    req.combat_stamina = Some(crate::simulation::CombatStaminaProfile {
        capacity: Ratio {
            numerator: 60,
            denominator: 1,
        },
        initial: Ratio {
            numerator: 60,
            denominator: 1,
        },
        recovery_rate: Ratio::zero(),
        use_efficiency: Ratio::one(),
    });
    req.actors[0].talent_levels = Some([8, 1, 1]);
    req.actors[0].static_stats.base_atk = 1000;
    req.actors[0].static_stats.atk = Ratio {
        numerator: 1000,
        denominator: 1,
    };
    req.actors[0].initial_energy = 0;
    req.targets[0].defense = 0;
    req.targets[0].resistance = Ratio::zero();
    req.actions = vec![
        GameActionCommand::PlayerInput {
            timestamp_us: 100_000,
            actor_index: 0,
            input: crate::simulation::PlayerInput::Dash,
            critical_success: true,
        },
        make_action(
            600_000,
            0,
            "GA_Mitsuki_Melee",
            "GE_Player_Mitsuki_Melee1_Damage",
            0,
            0,
        ),
        make_action(
            2_500_000,
            0,
            "GA_Mitsuki_Melee",
            "GE_Player_Mitsuki_Melee1_Damage",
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
    assert_eq!(report["hits_settled"], 2);
    let hits = report["hit_receipts"].as_array().unwrap();
    assert_eq!(
        crate::simulation::tests::support::hit_metadata(&report, &hits[0])["packet"]["damage_effect_id"],
        "GE_Player_Mitsuki_PerfectEvadeAtk_Damage"
    );
    assert_eq!(
        super::support::hit_metadata(&report, &hits[0])["packet"]["native_damage_source_category"],
        "EExecutionDamageSourceCategory::DAMAGE_SOURCE_CATEGORY_Z"
    );
    // Lv8 coefficient 3.342 * 1000 = 3342
    assert_eq!(hits[0]["non_crit_damage"], json!("3342/1"));
    // Consumed once: second normal reverts to Melee1
    assert_eq!(
        crate::simulation::tests::support::hit_metadata(&report, &hits[1])["packet"]["damage_effect_id"],
        "GE_Player_Mitsuki_Melee1_Damage"
    );
    // Energy: 6.500 from riposte + 2.168 from Melee1 = 8.668 -> 8 whole units, carry 668/1000 (167/250)
    assert_eq!(report["final_actor_states"][0]["energy"], 8);
    assert_eq!(
        report["final_actor_states"][0]["charge_remainder"],
        json!("167/250")
    );
}

#[test]
fn aurelia_plunge_damage_and_energy() {
    let mut req = request();
    req.actors[0].talent_levels = Some([8, 1, 1]);
    req.actors[0].static_stats.base_atk = 1000;
    req.actors[0].static_stats.atk = Ratio {
        numerator: 1000,
        denominator: 1,
    };
    req.actors[0].initial_energy = 0;
    req.targets[0].defense = 0;
    req.targets[0].resistance = Ratio::zero();
    req.actions = vec![make_action(
        100_000,
        0,
        "GA_Mitsuki_Melee",
        "GE_Player_Mitsuki_AirAttack_Damage",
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
    let hits = report["hit_receipts"].as_array().unwrap();
    assert_eq!(
        crate::simulation::tests::support::hit_metadata(&report, &hits[0])["packet"]["damage_effect_id"],
        "GE_Player_Mitsuki_AirAttack_Damage"
    );
    assert_eq!(
        super::support::hit_metadata(&report, &hits[0])["packet"]["native_damage_source_category"],
        "EExecutionDamageSourceCategory::DAMAGE_SOURCE_CATEGORY_X"
    );
    // Lv8 AirAttack coefficient 2.228 * 1000 = 2228
    assert_eq!(hits[0]["non_crit_damage"], json!("2228/1"));
    // Direct packet energy: 6.500 -> 6 whole units, carry 1/2
    assert_eq!(report["final_actor_states"][0]["energy"], 6);
    assert_eq!(
        report["final_actor_states"][0]["charge_remainder"],
        json!("1/2")
    );
}

#[test]
fn aurelia_stage_3_power_selection_and_all_target_aoe() {
    let mut req = with_source_rotation(request(), "aurelia attack:3;");
    let mut target2 = req.targets[0].clone();
    target2.target_index = 1;
    req.targets.push(target2);
    req.targets[0].defense = 0;
    req.targets[0].resistance = Ratio::zero();
    req.targets[1].defense = 0;
    req.targets[1].resistance = Ratio::zero();
    req.actors[0].talent_levels = Some([8, 8, 8]);
    req.actors[0].static_stats.base_atk = 1000;
    req.actors[0].static_stats.atk = Ratio {
        numerator: 1000,
        denominator: 1,
    };

    // Part 1: Without Cadenza, Stage 3 is ordinary GE_Player_Mitsuki_Melee3_Damage to target 0 only (3 hits).
    let report = run_game_scenario(&req, &ExecutionLimits::default()).unwrap();
    assert_eq!(
        report["execution_completed"], true,
        "{} {}",
        report["halt_diagnostic"], report["rejected_action"]
    );
    // Legato 1 and 2 each hit both targets. Ordinary Legato 3 hits the aimed target three times.
    assert_eq!(report["hits_settled"], 7);
    let hits = report["hit_receipts"].as_array().unwrap();
    for (hit, (numerator, denominator)) in
        hits[4..].iter().zip([(514, 1), (25957, 50), (13107, 25)])
    {
        assert_eq!(
            crate::simulation::tests::support::hit_metadata(&report, hit)["packet"]["damage_effect_id"],
            "GE_Player_Mitsuki_Melee3_Damage"
        );
        assert_eq!(hit["target_index"], 0);
        assert_eq!(
            hit["non_crit_damage"],
            json!(ExactFraction::new(numerator, denominator).unwrap())
        );
    }

    // Part 2: With Cadenza (from Skill), Stage 3 replaces with GE_Player_Mitsuki_Melee3_Power_Damage
    // and hits ALL living targets (3 hits to target 0 + 3 hits to target 1 = 6 hits for Stage 3).
    let req2 = with_source_rotation(req, "aurelia skill; aurelia attack:3;");
    let report2 = run_game_scenario(&req2, &ExecutionLimits::default()).unwrap();
    assert_eq!(report2["execution_completed"], true);
    let hits2 = report2["hit_receipts"].as_array().unwrap();
    let power_hits: Vec<_> = hits2
        .iter()
        .filter(|h| crate::simulation::tests::support::hit_metadata(&report2, h)["packet"]["damage_effect_id"] == "GE_Player_Mitsuki_Melee3_Power_Damage")
        .collect();
    assert_eq!(power_hits.len(), 6);
    let t0_count = power_hits.iter().filter(|h| h["target_index"] == 0).count();
    let t1_count = power_hits.iter().filter(|h| h["target_index"] == 1).count();
    assert_eq!(t0_count, 3);
    assert_eq!(t1_count, 3);
    // Lv8 power coefficient 0.874 * 1000 = 874 (before crescendo/buffs)
    for h in power_hits {
        let dmg: crate::simulation::ExactFraction =
            serde_json::from_value(h["non_crit_damage"].clone()).unwrap();
        assert!(dmg.numerator >= dmg.denominator * 874);
    }
}

#[test]
fn aurelia_crescendo_b4_stacks_increase_later_bullet_damage() {
    let mut request = super::support::live_source_request(
        "options duration=5 crit=fixed;
        aurelia char lvl=80/80 awakening=[] talent=8,8,8 qte=1;
        target hp=100000000 def=0 resist%=0; active aurelia;
        aurelia attack:3;",
    );
    let stats = &mut request.actors[0].static_stats;
    stats.base_atk = 1000;
    stats.atk = Ratio {
        numerator: 1000,
        denominator: 1,
    };

    let report =
        crate::simulation::run_game_scenario_report(&request, &ExecutionLimits::default()).unwrap();
    assert!(
        report.success && report.execution_completed,
        "{:?}",
        report.halt_diagnostic
    );
    assert_eq!(report.hit_receipts.len(), 5);
    let bullets = &report.hit_receipts[2..];
    for (bullet, (numerator, denominator)) in
        bullets.iter().zip([(514, 1), (25957, 50), (13107, 25)])
    {
        assert_eq!(
            report.hit_metadata(bullet).unwrap().packet.damage_effect_id,
            "GE_Player_Mitsuki_Melee3_Damage"
        );
        // The level 8 coefficient is .514. The three bullets use 1000, 1010 and 1020 ATK.
        assert_eq!(
            bullet.non_crit_damage,
            ExactFraction::new(numerator, denominator).unwrap()
        );
    }
}

#[test]
fn aurelia_harmonics_b2_triggers_on_nova_removal() {
    let mut req = request();
    // Add chaos partner to trigger Nova
    let mut chaos = req.actors[0].clone();
    chaos.slot = 1;
    chaos.character_id = "character:1004".into();
    chaos.initial_cycle = 100;
    chaos.gear_procs.clear();
    req.actors.push(chaos);

    req.actors[0].initial_cycle = 100;
    req.actors[0].static_stats.base_atk = 1000;
    req.actors[0].static_stats.atk = Ratio {
        numerator: 1000,
        denominator: 1,
    };
    req.targets[0].defense = 0;
    req.targets[0].resistance = Ratio::zero();

    // Switch to actor 1 to admit Nova
    req.actions = vec![GameActionCommand::SwitchActor {
        timestamp_us: 0,
        target_actor_index: 1,
        cooldown_us: 0,
    }];
    req.relative_duration_us = 10_000_000;
    let report = run_game_scenario(&req, &ExecutionLimits::default()).unwrap();
    assert_eq!(
        report["execution_completed"], true,
        "{} {}",
        report["halt_diagnostic"], report["rejected_action"]
    );
    let hits = report["hit_receipts"].as_array().unwrap();
    let harmonics_hits: Vec<_> = hits
        .iter()
        .filter(|h| crate::simulation::tests::support::hit_metadata(&report, h)["packet"]["damage_effect_id"] == "GE_Reaction_4_new_1070_Damage")
        .collect();
    assert_eq!(harmonics_hits.len(), 3);
    for hit in &harmonics_hits {
        assert_eq!(hit["actor_index"], 0);
        assert_eq!(hit["target_index"], 0);
        // Lv80 ATK 1000 * 0.50 rate = 500 damage
        assert_eq!(hit["non_crit_damage"], json!("500/1"));
    }
}

#[test]
fn aurelia_two_continuing_cycles_preserve_resources_and_state() {
    let mut req = request();
    req.combat_stamina = Some(crate::simulation::CombatStaminaProfile {
        capacity: Ratio {
            numerator: 200,
            denominator: 1,
        },
        initial: Ratio {
            numerator: 200,
            denominator: 1,
        },
        recovery_rate: Ratio {
            numerator: 20,
            denominator: 1,
        },
        use_efficiency: Ratio::one(),
    });
    req.actors[0].talent_levels = Some([8, 8, 8]);
    req.actors[0].energy_capacity = 120;
    req.actors[0].initial_energy = 0;
    req.actors[0].initial_cycle = 0;
    req.relative_duration_us = 125_000_000;

    let stage_durations_us = [
        1_006_006, // .9160057 + .09
        599_307,   // .57950735 + .0198
        1_815_171, // 1.7557707 + 3 * .0198
        820_717,   // .7415174 + 4 * .0198
    ];
    let chain_duration_us: u64 = stage_durations_us.iter().sum(); // 4_241_201 us

    let mut actions = Vec::new();

    for period_offset_us in [0u64, 60_000_000u64] {
        // 9 normal chains
        for chain_idx in 0..9 {
            let chain_start = period_offset_us + chain_idx * chain_duration_us;
            let mut t = chain_start;
            for &dur in &stage_durations_us {
                actions.push(make_action(
                    t,
                    0,
                    "GA_Mitsuki_Melee",
                    "GE_Player_Mitsuki_Melee1_Damage",
                    0,
                    0,
                ));
                t += dur;
            }
        }

        // Skill at 40s
        actions.push(make_action(
            period_offset_us + 40_000_000,
            0,
            "GA_Mitsuki_Skill",
            "GE_Player_Mitsuki_Skill_Damage",
            0,
            15_000_000,
        ));

        // Burst at 42s
        actions.push(make_action(
            period_offset_us + 42_000_000,
            0,
            "GA_Mitsuki_UltraSkill",
            "GE_Player_Mitsuki_UltraSkill_Damage",
            120,
            15_000_000,
        ));

        // Staccato ride at 47s (schedules 4 loop blasts):
        actions.push(make_action(
            period_offset_us + 47_000_000,
            0,
            "GA_Mitsuki_Melee",
            "GE_Player_Mitsuki_EvadeBranch_Damage",
            0,
            0,
        ));

        // Critical Dodge at 48s (schedules 4 perfect bullets):
        actions.push(GameActionCommand::PlayerInput {
            timestamp_us: period_offset_us + 48_000_000,
            actor_index: 0,
            input: crate::simulation::PlayerInput::Dash,
            critical_success: true,
        });

        // 10th normal chain at 51s
        let mut t = period_offset_us + 51_000_000;
        for &dur in &stage_durations_us {
            actions.push(make_action(
                t,
                0,
                "GA_Mitsuki_Melee",
                "GE_Player_Mitsuki_Melee1_Damage",
                0,
                0,
            ));
            t += dur;
        }
    }

    req.actions = actions;
    let report = run_game_scenario(&req, &ExecutionLimits::default()).unwrap();
    assert_eq!(
        report["execution_completed"], true,
        "{} {}",
        report["halt_diagnostic"], report["rejected_action"]
    );
    assert_eq!(report["hits_settled"], 210);
    assert_eq!(report["final_actor_states"][0]["energy"], 23);
    assert_eq!(
        report["final_actor_states"][0]["charge_remainder"],
        json!("88/125")
    );
}

#[test]
fn aurelia_crescendo_requires_b4_and_resets_7s_extension_after_expiry() {
    // Before B4 (level 40), Bullet hits must not grant Crescendo stacks.
    let mut pre_b4 = with_source_rotation(request(), "aurelia attack:3;");
    pre_b4.actors[0].character_level = 40;
    pre_b4.actors[0].character_max_level = Some(40);
    pre_b4.actors[0].purchased_skill_level = 1;
    pre_b4.actors[0].purchased_qte_level = Some(1);
    pre_b4.actors[0].talent_levels = Some([1, 1, 1]);
    pre_b4.actors[0].static_stats.base_atk = 1000;
    pre_b4.actors[0].static_stats.atk = Ratio {
        numerator: 1000,
        denominator: 1,
    };
    pre_b4.targets[0].defense = 0;
    pre_b4.targets[0].resistance = Ratio::zero();
    let pre_report = run_game_scenario(&pre_b4, &ExecutionLimits::default()).unwrap();
    assert_eq!(pre_report["execution_completed"], true);
    let pre_hits = pre_report["hit_receipts"].as_array().unwrap();
    // Lv1 Melee3_Damage coefficient is 0.300 * 1000 = 300; without Crescendo all 3 hits stay 300.
    assert_eq!(pre_hits[2]["non_crit_damage"], json!("300/1"));
    assert_eq!(pre_hits[3]["non_crit_damage"], json!("300/1"));
    assert_eq!(pre_hits[4]["non_crit_damage"], json!("300/1"));

    // After B4, reaching 10 stacks grants 7s; after full expiry, reaching 10 again grants 7s again.
    let mut b4 = request();
    b4.actors[0].static_stats.base_atk = 1000;
    b4.actors[0].static_stats.atk = Ratio {
        numerator: 1000,
        denominator: 1,
    };
    b4.targets[0].defense = 0;
    b4.targets[0].resistance = Ratio::zero();
    b4.actions.clear();
    let mut start = 0;
    for cycle in 0..2 {
        // Two Legato 3 trains supply six bullets. Four Staccato blasts finish the stack.
        let mut next = start;
        for recovery in [
            1_006_006, 599_307, 1_815_171, 820_717, 1_006_006, 599_307, 1_815_171,
        ] {
            b4.actions.push(make_action(
                next,
                0,
                "GA_Mitsuki_Melee",
                "GE_Player_Mitsuki_Melee1_Damage",
                0,
                0,
            ));
            next += recovery;
        }
        b4.actions.push(make_action(
            next,
            0,
            "GA_Mitsuki_Melee",
            "GE_Player_Mitsuki_EvadeBranch_Damage",
            0,
            0,
        ));
        let tenth_contact = next + 1_861_706;
        let probe = |time| {
            make_action(
                time - 100,
                0,
                "GA_Mitsuki_Melee",
                "GE_Player_Mitsuki_AirAttack_Damage",
                0,
                0,
            )
        };
        b4.actions.push(probe(tenth_contact + 6_500_000));
        if cycle == 0 {
            b4.actions.push(probe(tenth_contact + 7_000_000));
        }
        start = tenth_contact + 7_100_000;
    }
    b4.relative_duration_us = start;
    let b4_report = run_game_scenario(&b4, &ExecutionLimits::default()).unwrap();
    assert_eq!(
        b4_report["execution_completed"], true,
        "{} {}",
        b4_report["halt_diagnostic"], b4_report["rejected_action"]
    );
    let probes: Vec<crate::simulation::ExactFraction> = b4_report["hit_receipts"]
        .as_array()
        .unwrap()
        .iter()
        .filter(|h| crate::simulation::tests::support::hit_metadata(&b4_report, h)["packet"]["damage_effect_id"] == "GE_Player_Mitsuki_AirAttack_Damage")
        .map(|h| serde_json::from_value(h["non_crit_damage"].clone()).unwrap())
        .collect();
    assert_eq!(probes.len(), 3);
    assert_eq!(
        probes[0] * crate::simulation::ExactFraction::new(10, 1).unwrap(),
        probes[1] * crate::simulation::ExactFraction::new(11, 1).unwrap()
    );
    assert_eq!(probes[2], probes[0]);
}
