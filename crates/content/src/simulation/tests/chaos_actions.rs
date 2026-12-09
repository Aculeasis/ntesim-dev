use super::*;
use serde_json::json;

#[test]
fn chaos_selected_awakenings_separate_defense_damage_crit_and_resonance() {
    // Native Burst1 Lv1 = 1.273, Lv2 = 1.375. B4 Warrant adds .3;
    // A5 adds another .2 within that same zone, A2 gives Fdef=5/9,
    // A3 adds .3 Crit DMG independently of resonance_3's talent level.
    for (selection, num, den, crit_num, crit_den) in [
        (vec![2], 16549, 18, 3, 2),
        (vec![3], 16549, 20, 9, 5),
        (vec![5], 3819, 4, 3, 2),
        (vec![6], 16549, 20, 3, 2),
        (vec![1, 4, 5], 4125, 4, 3, 2),
    ] {
        let mut req = request();
        req.actors[0].awakening = ntesim_data::AwakeningSelection::selected(selection).unwrap();
        req.actors[0].static_stats.crit_damage_bonus = Ratio {
            numerator: 1,
            denominator: 2,
        };
        req.actions = vec![make_action(
            0,
            0,
            "GA_Chaos071_UltraSkill",
            "GE_Player_Chaos_UltraSkill1_Damage",
            100,
            20_000_000,
        )];
        let report = run_game_scenario(&req, &ExecutionLimits::default()).unwrap();
        assert_eq!(
            report["execution_completed"], true,
            "{} {}",
            report["halt_diagnostic"], report["rejected_action"]
        );
        assert_eq!(report["hits_settled"], 5);
        assert_eq!(
            report["hit_receipts"][0]["non_crit_damage"],
            json!(format!("{}/{}", num, den))
        );
        let crit = ExactFraction::new(num, den)
            .unwrap()
            .mul(ExactFraction::new(crit_num, crit_den).unwrap())
            .unwrap();
        assert_eq!(
            report["hit_receipts"][0]["crit_damage"],
            serde_json::to_value(crit).unwrap()
        );
    }
}

pub(super) fn make_action(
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
    req.actors[0].character_id = "character:1071".into();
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
    req.actors[0].initial_energy = 100;
    req.actors[0].energy_capacity = 100;
    req.targets[0].resistance = Ratio::zero();
    req.targets[0].level = 80;
    req.actions = vec![make_action(
        0,
        0,
        "GA_Chaos071_Melee",
        "GE_Player_Chaos_Melee1_Damage",
        0,
        0,
    )];
    req
}

#[test]
fn chaos_normal_skill_and_burst_use_native_talent_coefficients_and_resonance_bonus() {
    // Normal attack (GA_Chaos071_Melee / GE_Player_Chaos_Melee1_Damage)
    // Coeffs: Lv1 = 0.182, Lv8 = 0.312, Lv9 (A3 resonance) = 0.337.
    // At A0: ATK = 1000, DEF factor = 0.5.
    //   Lv1: 1000 * 0.182 * 0.5 = 91 / 1
    //   Lv8: 1000 * 0.312 * 0.5 = 156 / 1
    // At A3: resonance_3 grants +1 level -> Lv9:
    //   Lv9: 1000 * 0.337 * 0.5 = 337 / 2
    for (level, awakening, expected_num, expected_den) in [
        (1, 0, 91, 1),
        (8, 0, 156, 1),
        (8, 1, 156, 1),
        (8, 3, 337, 2),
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

    // Skill (GA_Chaos071_Skill / GE_Player_Chaos_Skill1_Damage) delivers two bites:
    // Skill1 coeffs: Lv1 = 0.825, Lv8 = 1.414, Lv9 (A3 resonance) = 1.527.
    // Skill2 (child) coeffs: Lv1 = 2.175, Lv8 = 3.728, Lv9 (A3 resonance) = 4.026.
    // B4 Warrant applies before damage, multiplying 1000 ATK by 1.3 and
    // half DEF. At A3, Resonance 3 selects Lv9 and A2 changes DEF to 5/9.
    for (level, awakening, bite1_num, bite1_den, bite2_num, bite2_den) in [
        (1, 0, 2145, 4, 5655, 4),
        (8, 0, 9191, 10, 12116, 5),
        (8, 3, 6617, 6, 8723, 3),
    ] {
        let mut req = request();
        req.actors[0].talent_levels = Some([1, level, 1]);
        req.actors[0].awakening = ntesim_data::AwakeningSelection::prefix(awakening);
        req.actions = vec![make_action(
            0,
            0,
            "GA_Chaos071_Skill",
            "GE_Player_Chaos_Skill1_Damage",
            0,
            16_000_000,
        )];
        let report = run_game_scenario(&req, &ExecutionLimits::default()).unwrap();
        assert_eq!(
            report["execution_completed"], true,
            "{} {}",
            report["halt_diagnostic"], report["rejected_action"]
        );
        assert_eq!(report["hits_settled"], 2);
        assert_eq!(
            crate::simulation::tests::support::json_hit_at(&report, 0)["packet"]["damage_effect_id"],
            "GE_Player_Chaos_Skill1_Damage"
        );
        assert_eq!(
            report["hit_receipts"][0]["non_crit_damage"],
            json!(format!("{}/{}", bite1_num, bite1_den))
        );
        assert_eq!(
            super::support::hit_metadata(&report, &report["hit_receipts"][0])["packet"]["native_damage_source_category"],
            "EExecutionDamageSourceCategory::DAMAGE_SOURCE_CATEGORY_E"
        );
        assert_eq!(
            crate::simulation::tests::support::json_hit_at(&report, 1)["packet"]["damage_effect_id"],
            "GE_Player_Chaos_Skill2_Damage"
        );
        assert_eq!(
            report["hit_receipts"][1]["non_crit_damage"],
            json!(format!("{}/{}", bite2_num, bite2_den))
        );
    }

    // Burst (GA_Chaos071_UltraSkill / GE_Player_Chaos_UltraSkill1_Damage)
    // Coeffs: Lv1 = 1.273, Lv8 = 2.182, Lv9 (A3 resonance) = 2.356.
    // B4 Warrant applies +30% DMG. A3 raises the talent coordinate once
    // through Resonance 3 and includes the A2 DEF factor of 5/9.
    for (level, awakening, first_num, first_den, final_num, final_den) in [
        (1, 0, 16549, 20, 37817, 20),
        (8, 0, 14183, 10, 32409, 10),
        (8, 3, 15314, 9, 34996, 9),
    ] {
        let mut req = request();
        req.actors[0].talent_levels = Some([1, 1, level]);
        req.actors[0].awakening = ntesim_data::AwakeningSelection::prefix(awakening);
        req.actions = vec![make_action(
            0,
            0,
            "GA_Chaos071_UltraSkill",
            "GE_Player_Chaos_UltraSkill1_Damage",
            100,
            20_000_000,
        )];
        let report = run_game_scenario(&req, &ExecutionLimits::default()).unwrap();
        assert_eq!(
            report["execution_completed"], true,
            "{} {}",
            report["halt_diagnostic"], report["rejected_action"]
        );
        assert_eq!(report["hits_settled"], 5);
        let receipts = report["hit_receipts"].as_array().unwrap();
        assert_eq!(receipts.len(), 5);
        for (index, receipt) in receipts.iter().enumerate() {
            let (packet, expected_num, expected_den) = if index < 4 {
                ("GE_Player_Chaos_UltraSkill1_Damage", first_num, first_den)
            } else {
                ("GE_Player_Chaos_UltraSkill2_Damage", final_num, final_den)
            };
            assert_eq!(
                crate::simulation::tests::support::hit_metadata(&report, receipt)["packet"]["damage_effect_id"],
                packet,
                "hit {index}"
            );
            assert_eq!(
                receipt["non_crit_damage"],
                json!(format!("{}/{}", expected_num, expected_den)),
                "hit {index}"
            );
            assert_eq!(receipt["actor_index"], 0);
            assert_eq!(
                super::support::hit_metadata(&report, receipt)["packet"]["native_damage_source_category"],
                "EExecutionDamageSourceCategory::DAMAGE_SOURCE_CATEGORY_Q"
            );
        }
    }
}

#[test]
fn chaos_a2_def_ignore_and_a5_single_target() {
    // At A2: 20% DEF ignore when attacking target with Warrant.
    // Target DEF 1080 * 0.8 = 864 -> DEF factor = 1080 / (1080 + 864) = 5 / 9.
    // Lv8 at B4: 1000 * (1.414 or 3.728) * (5/9) * 1.3.
    let mut req_a2 = request();
    req_a2.actors[0].talent_levels = Some([1, 8, 1]);
    req_a2.actors[0].awakening = ntesim_data::AwakeningSelection::prefix(2);
    req_a2.actions = vec![make_action(
        0,
        0,
        "GA_Chaos071_Skill",
        "GE_Player_Chaos_Skill1_Damage",
        0,
        16_000_000,
    )];
    let report_a2 = run_game_scenario(&req_a2, &ExecutionLimits::default()).unwrap();
    assert_eq!(report_a2["execution_completed"], true);
    assert_eq!(report_a2["hits_settled"], 2);
    assert_eq!(
        report_a2["hit_receipts"][0]["non_crit_damage"],
        json!("9191/9")
    );
    assert_eq!(
        report_a2["hit_receipts"][1]["non_crit_damage"],
        json!("24232/9")
    );

    // A5 adds .20 against a single marked target for a total zone of 1.50.
    // Lv9 Skill at 1000 ATK: (1.527 or 4.026) * 1000 * (5/9) * 1.5.
    let mut req_a5 = request();
    req_a5.actors[0].talent_levels = Some([1, 8, 1]);
    req_a5.actors[0].awakening = ntesim_data::AwakeningSelection::prefix(5);
    req_a5.actions = vec![make_action(
        0,
        0,
        "GA_Chaos071_Skill",
        "GE_Player_Chaos_Skill1_Damage",
        0,
        16_000_000,
    )];
    let report_a5 = run_game_scenario(&req_a5, &ExecutionLimits::default()).unwrap();
    assert_eq!(report_a5["execution_completed"], true);
    assert_eq!(report_a5["hits_settled"], 2);
    assert_eq!(
        report_a5["hit_receipts"][0]["non_crit_damage"],
        json!("2545/2")
    );
    assert_eq!(
        report_a5["hit_receipts"][1]["non_crit_damage"],
        json!("3355/1")
    );
}

#[test]
fn chaos_suppression_respects_native_packet_time_and_defeated_targets() {
    let mut req = super::chaos_form::request(1);
    let settled = super::edgar_full::run(&req);
    let hits = settled["hit_receipts"].as_array().unwrap();
    assert_eq!(hits.len(), 5);
    assert_eq!(hits[0]["time_us"], 2_807_466);
    assert_eq!(hits[4]["time_us"], 4_792_259);
    assert!(hits.iter().all(|hit| hit["actor_index"] == 0));

    req.targets[0].hp_current = 0;
    let defeated = super::edgar_full::run(&req);
    assert_eq!(defeated["hits_settled"], 0);
    assert_eq!(defeated["final_actor_states"][0]["spent_energy"], 100);
}

#[test]
fn chaos_suppression_applies_a2_a5_and_a6_to_each_packet() {
    let mut req = request();
    req.actors[0].awakening = ntesim_data::AwakeningSelection::prefix(6);
    req.actors[0].talent_levels = Some([1, 1, 8]);
    req.targets[0].resistance = Ratio {
        numerator: 1,
        denominator: 5,
    };
    req.actions = vec![make_action(
        0,
        0,
        "GA_Chaos071_UltraSkill",
        "GE_Player_Chaos_UltraSkill1_Damage",
        100,
        20_000_000,
    )];
    let report = run_game_scenario(&req, &ExecutionLimits::default()).unwrap();
    assert_eq!(report["hits_settled"], 5);
    for index in 0..4 {
        assert_eq!(
            report["hit_receipts"][index]["non_crit_damage"],
            json!("1767/1"),
            "initial Suppression packet {index}"
        );
    }
    assert_eq!(
        report["hit_receipts"][4]["non_crit_damage"],
        json!("4038/1")
    );
}

#[test]
fn chaos_normal_chain_damage_multiplicity_loop_and_resonance() {
    for (level, awakening, expected_hits, total_num, total_den) in [
        (
            1,
            0,
            vec![
                ("GE_Player_Chaos_Melee1_Damage", 91, 1),
                ("GE_Player_Chaos_Melee2_Damage", 151, 2),
                ("GE_Player_Chaos_Melee2_1_Damage", 195, 1),
                ("GE_Player_Chaos_Melee3_Damage", 72, 1),
                ("GE_Player_Chaos_Melee3_Damage", 72, 1),
                ("GE_Player_Chaos_Melee4_Damage", 134, 1),
                ("GE_Player_Chaos_Melee4_1_Damage", 51, 1),
                ("GE_Player_Chaos_Melee4_1_Damage", 51, 1),
                ("GE_Player_Chaos_Melee4_2_Damage", 430, 1),
                ("GE_Player_Chaos_Melee5_Damage", 249, 2),
                ("GE_Player_Chaos_Melee5_Damage", 249, 2),
                ("GE_Player_Chaos_Melee5_1_Damage", 399, 1),
                ("GE_Player_Chaos_Melee1_Damage", 91, 1),
            ],
            3821,
            2,
        ),
        (
            8,
            0,
            vec![
                ("GE_Player_Chaos_Melee1_Damage", 156, 1),
                ("GE_Player_Chaos_Melee2_Damage", 259, 2),
                ("GE_Player_Chaos_Melee2_1_Damage", 334, 1),
                ("GE_Player_Chaos_Melee3_Damage", 247, 2),
                ("GE_Player_Chaos_Melee3_Damage", 247, 2),
                ("GE_Player_Chaos_Melee4_Damage", 459, 2),
                ("GE_Player_Chaos_Melee4_1_Damage", 175, 2),
                ("GE_Player_Chaos_Melee4_1_Damage", 175, 2),
                ("GE_Player_Chaos_Melee4_2_Damage", 737, 1),
                ("GE_Player_Chaos_Melee5_Damage", 427, 2),
                ("GE_Player_Chaos_Melee5_Damage", 427, 2),
                ("GE_Player_Chaos_Melee5_1_Damage", 684, 1),
                ("GE_Player_Chaos_Melee1_Damage", 156, 1),
            ],
            3275,
            1,
        ),
        (
            8,
            3,
            vec![
                ("GE_Player_Chaos_Melee1_Damage", 337, 2),
                ("GE_Player_Chaos_Melee2_Damage", 279, 2),
                ("GE_Player_Chaos_Melee2_1_Damage", 361, 1),
                ("GE_Player_Chaos_Melee3_Damage", 267, 2),
                ("GE_Player_Chaos_Melee3_Damage", 267, 2),
                ("GE_Player_Chaos_Melee4_Damage", 248, 1),
                ("GE_Player_Chaos_Melee4_1_Damage", 189, 2),
                ("GE_Player_Chaos_Melee4_1_Damage", 189, 2),
                ("GE_Player_Chaos_Melee4_2_Damage", 796, 1),
                ("GE_Player_Chaos_Melee5_Damage", 461, 2),
                ("GE_Player_Chaos_Melee5_Damage", 461, 2),
                ("GE_Player_Chaos_Melee5_1_Damage", 1477, 2),
                ("GE_Player_Chaos_Melee1_Damage", 337, 2),
            ],
            3537,
            1,
        ),
    ] {
        let mut req = request();
        req.actors[0].talent_levels = Some([level, 1, 1]);
        req.actors[0].awakening = ntesim_data::AwakeningSelection::prefix(awakening);
        req.actions.clear();
        let mut time = 0;
        super::chaos_crime::chain(&mut req, &mut time);
        req.actions.push(normal(time));
        let report = run_game_scenario(&req, &ExecutionLimits::default()).unwrap();
        assert_eq!(
            report["execution_completed"], true,
            "{} {}",
            report["halt_diagnostic"], report["rejected_action"]
        );
        assert_eq!(report["hits_settled"], 13);
        let receipts = report["hit_receipts"].as_array().unwrap();
        assert_eq!(receipts.len(), 13);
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

fn normal(time: u64) -> GameActionCommand {
    make_action(
        time,
        0,
        "GA_Chaos071_Melee",
        "GE_Player_Chaos_Melee1_Damage",
        0,
        0,
    )
}

#[test]
fn chaos_normal_chain_reset_boundaries_and_noop_switch() {
    const READY: u64 = 518_862;
    for (time, hits) in [(READY + 2_000_000, 3), (READY + 2_000_001, 2)] {
        let mut req = request();
        req.actions = vec![normal(0), normal(time)];
        let report = super::edgar_full::run(&req);
        assert_eq!(report["hits_settled"], hits);
    }

    let mut req = request();
    req.actions = vec![
        normal(0),
        make_action(
            600_000,
            0,
            "GA_Chaos071_Skill",
            "GE_Player_Chaos_Skill1_Damage",
            0,
            0,
        ),
        normal(1_654_994),
    ];
    let report = super::edgar_full::run(&req);
    let hits = report["hit_receipts"].as_array().unwrap();
    assert_eq!(hits.len(), 4);
    assert_eq!(
        crate::simulation::tests::support::hit_metadata(&report, &hits[3])["packet"]["damage_effect_id"],
        "GE_Player_Chaos_Melee1_Damage"
    );

    req.actions = vec![normal(0), super::reactions::switch(READY, 0), normal(READY)];
    let report = super::edgar_full::run(&req);
    assert_eq!(report["hits_settled"], 3);
    assert_eq!(
        crate::simulation::tests::support::json_hit_at(&report, 2)["packet"]["damage_effect_id"],
        "GE_Player_Chaos_Melee2_1_Damage"
    );

    let mut ally = req.actors[0].clone();
    ally.character_id = "character:1019".into();
    ally.slot = 1;
    req.actors.push(ally);
    req.actions = vec![
        normal(0),
        GameActionCommand::SwitchActor {
            timestamp_us: 600_000,
            target_actor_index: 1,
            cooldown_us: 0,
        },
        GameActionCommand::SwitchActor {
            timestamp_us: 600_001,
            target_actor_index: 0,
            cooldown_us: 0,
        },
        normal(600_001),
    ];
    let report = super::edgar_full::run(&req);
    assert_eq!(report["hits_settled"], 2);
    assert_eq!(
        crate::simulation::tests::support::json_hit_at(&report, 1)["packet"]["damage_effect_id"],
        "GE_Player_Chaos_Melee1_Damage"
    );
}

#[test]
fn chaos_normal_chain_uses_purchased_talent_and_leaves_later_packets_pending() {
    let mut req = request();
    req.actors[0].talent_levels = None;
    req.actors[0].purchased_skill_level = 1;
    req.actions.clear();
    let mut time = 0;
    super::chaos_crime::chain(&mut req, &mut time);
    req.relative_duration_us = 2_907_615;
    let pending = super::edgar_full::run(&req);
    assert_eq!(pending["hits_settled"], 8);
    req.relative_duration_us += 1;
    let delivered = super::edgar_full::run(&req);
    assert_eq!(delivered["hits_settled"], 9);
    assert_eq!(
        crate::simulation::tests::support::json_hit_at(&delivered, 8)["packet"]["damage_effect_id"],
        "GE_Player_Chaos_Melee4_2_Damage"
    );
    assert_eq!(delivered["hit_receipts"][8]["time_us"], 2_907_616);
}

#[test]
fn chaos_multi_target_all_in_range_skill_and_burst() {
    let mut req = request();
    let mut target2 = req.targets[0].clone();
    target2.target_index = 1;
    req.targets.push(target2);

    // Test Skill across 2 targets: 2 hits each = 4 hits
    req.actions = vec![make_action(
        0,
        0,
        "GA_Chaos071_Skill",
        "GE_Player_Chaos_Skill1_Damage",
        0,
        6_000_000,
    )];
    let report = run_game_scenario(&req, &ExecutionLimits::default()).unwrap();
    assert_eq!(
        report["execution_completed"], true,
        "{} {}",
        report["halt_diagnostic"], report["rejected_action"]
    );
    assert_eq!(report["hits_settled"], 4);
    let target_0_hits = report["hit_receipts"]
        .as_array()
        .unwrap()
        .iter()
        .filter(|h| h["target_index"] == 0)
        .count();
    let target_1_hits = report["hit_receipts"]
        .as_array()
        .unwrap()
        .iter()
        .filter(|h| h["target_index"] == 1)
        .count();
    assert_eq!(target_0_hits, 2);
    assert_eq!(target_1_hits, 2);

    // Test Burst across 2 targets: 5 hits each = 10 hits
    let mut req_burst = request();
    let mut target2 = req_burst.targets[0].clone();
    target2.target_index = 1;
    req_burst.targets.push(target2);
    req_burst.actors[0].initial_energy = 100;
    req_burst.actions = vec![make_action(
        0,
        0,
        "GA_Chaos071_UltraSkill",
        "GE_Player_Chaos_UltraSkill1_Damage",
        100,
        20_000_000,
    )];
    let report_burst = run_game_scenario(&req_burst, &ExecutionLimits::default()).unwrap();
    assert_eq!(report_burst["execution_completed"], true);
    assert_eq!(report_burst["hits_settled"], 10);

    req_burst.actors[0].talent_levels = None;
    req_burst.actors[0].purchased_skill_level = 8;
    let report_strict = run_game_scenario(&req_burst, &ExecutionLimits::default()).unwrap();
    assert_eq!(report_strict["execution_completed"], true);
    assert_eq!(report_strict["hits_settled"], 10);
}
