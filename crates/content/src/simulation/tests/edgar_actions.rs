use super::*;
use crate::simulation::tests::support::formula_damage_total;
use serde_json::json;

const NORMAL_STARTS: [u64; 6] = [0, 1_125_906, 2_105_958, 3_392_882, 4_699_077, 6_064_027];
const TAP_RECOVERY_US: u64 = 1_350_100;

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
    req.actors[0].character_id = "character:1021".into();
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
        "GA_Edgar_Melee",
        "GE_Player_Edgar_Melee1_Damage",
        0,
        0,
    )];
    req
}

pub(super) fn set_a5_vitals(actor: &mut crate::simulation::GameActorConfig, base_hp: u64) {
    actor.static_stats.base_hp = Some(base_hp);
    actor.static_stats.hp_percent = Ratio {
        numerator: 1,
        denominator: 5,
    };
    actor.static_stats.hp = base_hp * 6 / 5;
    actor.initial_hp = actor.static_stats.hp;
    actor.initial_hp_max = actor.static_stats.hp;
}

#[test]
fn edgar_a6_def_uses_native_awakenings() {
    let mut req = request();
    req.actors[0].awakening = ntesim_data::AwakeningSelection::prefix(6);
    req.actors[0].talent_levels = None;
    req.actors[0].purchased_skill_level = 1;
    set_a5_vitals(&mut req.actors[0], 13_000);
    req.relative_duration_us = 11_000_000;
    req.actions = vec![make_action(
        0,
        0,
        "GA_Edgar_UltraSkill",
        "GE_Player_Edgar_UltraSkill_Damage",
        100,
        0,
    )];
    let report = run_game_scenario(&req, &ExecutionLimits::default()).unwrap();
    assert_eq!(
        report["execution_completed"], true,
        "{} {}",
        report["halt_diagnostic"], report["rejected_action"]
    );
}

#[test]
fn edgar_normal_chain_uses_all_stages_and_loops_with_independent_totals() {
    for (level, coefficients, total) in [
        (1, [309, 627, 390, 390, 833, 698, 309], 1778),
        (8, [530, 1075, 668, 668, 1428, 1196, 530], 6095),
    ] {
        let mut req = request();
        req.actors[0].talent_levels = Some([level, 1, 1]);
        req.actions = NORMAL_STARTS
            .into_iter()
            .map(super::edgar_full::normal)
            .collect();
        let report = super::edgar_full::run(&req);
        assert_eq!(report["hits_settled"], 7);
        for (hit, coefficient) in report["hit_receipts"]
            .as_array()
            .unwrap()
            .iter()
            .zip(coefficients)
        {
            let divisor = if coefficient % 2 == 0 { 1 } else { 2 };
            assert_eq!(
                hit["non_crit_damage"],
                json!(format!("{}/{}", coefficient / (2 / divisor), divisor))
            );
        }
        // Sum level-one ratios = 3.556; level-eight = 6.095, times 1000 ATK * 0.5 DEF.
        assert_eq!(
            serde_json::json!(formula_damage_total(&report)),
            json!(format!("{}/{}", total, if level == 1 { 1 } else { 2 }))
        );
        let packets: Vec<_> = report["hit_receipts"]
            .as_array()
            .unwrap()
            .iter()
            .map(|hit| crate::simulation::tests::support::hit_metadata(&report, hit)["packet"]["damage_effect_id"].as_str().unwrap())
            .collect();
        assert_eq!(
            packets,
            [
                "GE_Player_Edgar_Melee1_Damage",
                "GE_Player_Edgar_Melee2_Damage",
                "GE_Player_Edgar_Melee3_Damage",
                "GE_Player_Edgar_Melee3_Damage",
                "GE_Player_Edgar_Melee4_Damage",
                "GE_Player_Edgar_Melee5_Damage",
                "GE_Player_Edgar_Melee1_Damage"
            ]
        );
    }
}

#[test]
fn edgar_normal_chain_delivers_its_native_packets() {
    let mut req = request();
    req.actors[0].talent_levels = None;
    req.actors[0].purchased_skill_level = 1;
    req.actions = NORMAL_STARTS[..5]
        .iter()
        .copied()
        .map(super::edgar_full::normal)
        .collect();
    let report = super::edgar_full::run(&req);
    assert_eq!(report["hits_settled"], 6);
}

#[test]
fn edgar_normal_chain_resets_after_gap_other_ability_and_field_exit() {
    for boundary in [0, 1, 2] {
        let mut req = request();
        req.relative_duration_us = 5_000_000;
        req.actions = vec![make_action(
            0,
            0,
            "GA_Edgar_Melee",
            "GE_Player_Edgar_Melee1_Damage",
            0,
            0,
        )];
        match boundary {
            0 => {}
            1 => req.actions.push(make_action(
                NORMAL_STARTS[1],
                0,
                "GA_Edgar_Skill",
                "GE_Player_Edgar_Skill_Damage",
                0,
                0,
            )),
            _ => {
                req.actors.push(req.actors[0].clone());
                req.actions.push(GameActionCommand::SwitchActor {
                    timestamp_us: NORMAL_STARTS[1],
                    target_actor_index: 1,
                    cooldown_us: 0,
                });
                req.actions.push(GameActionCommand::SwitchActor {
                    timestamp_us: 2_000_000,
                    target_actor_index: 0,
                    cooldown_us: 0,
                });
            }
        }
        req.actions.push(make_action(
            match boundary {
                0 => NORMAL_STARTS[1] + 1,
                1 => NORMAL_STARTS[1] + TAP_RECOVERY_US,
                _ => 3_200_000,
            },
            0,
            "GA_Edgar_Melee",
            "GE_Player_Edgar_Melee1_Damage",
            0,
            0,
        ));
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
            "GE_Player_Edgar_Melee1_Damage"
        );
    }
}

#[test]
fn edgar_normal_chain_preserves_noop_switch_and_exact_gap_boundary() {
    let mut req = request();
    req.relative_duration_us = 3_000_000;
    req.actions.push(GameActionCommand::SwitchActor {
        timestamp_us: NORMAL_STARTS[1],
        target_actor_index: 0,
        cooldown_us: 0,
    });
    req.actions.push(make_action(
        NORMAL_STARTS[1],
        0,
        "GA_Edgar_Melee",
        "GE_Player_Edgar_Melee1_Damage",
        0,
        0,
    ));
    let report = run_game_scenario(&req, &ExecutionLimits::default()).unwrap();
    assert_eq!(report["hits_settled"], 2);
    assert_eq!(
        crate::simulation::tests::support::json_hit_at(&report, 1)["packet"]["damage_effect_id"],
        "GE_Player_Edgar_Melee2_Damage"
    );
}

#[test]
fn edgar_third_normal_delivers_the_second_projectile_after_hit_pause() {
    let mut req = request();
    req.actions = NORMAL_STARTS[..3]
        .iter()
        .copied()
        .map(super::edgar_full::normal)
        .collect();
    req.relative_duration_us = 2_599_991;
    let pending = run_game_scenario(&req, &ExecutionLimits::default()).unwrap();
    assert_eq!(pending["hits_settled"], 3);
    req.relative_duration_us += 1;
    let delivered = run_game_scenario(&req, &ExecutionLimits::default()).unwrap();
    assert_eq!(delivered["hits_settled"], 4);
    for hit in &delivered["hit_receipts"].as_array().unwrap()[2..] {
        assert_eq!(hit["actor_index"], 0);
        assert_eq!(
            crate::simulation::tests::support::hit_metadata(&delivered, hit)["packet"]["damage_effect_id"],
            "GE_Player_Edgar_Melee3_Damage"
        );
    }
}

#[test]
fn edgar_normal_skill_and_burst_use_native_talent_coefficients_and_resonance_bonus() {
    // Normal attack (GA_Edgar_Melee / GE_Player_Edgar_Melee1_Damage)
    // Coeffs: Lv1 = 0.309, Lv8 = 0.530.
    // Edgar's resonance_3 modifies GA_Edgar_QTE, GA_Edgar_Skill, GA_Edgar_UltraSkill (not Melee).
    // At A0..A3: ATK = 1000, DEF factor = 0.5.
    //   Lv1: 1000 * 0.309 * 0.5 = 309 / 2
    //   Lv8: 1000 * 0.530 * 0.5 = 265 / 1
    //   Lv8 at A3: still 265 / 1 (resonance_3 does not include Melee).
    for (level, awakening, expected_num, expected_den) in [
        (1, 0, 309, 2),
        (8, 0, 265, 1),
        (8, 1, 265, 1),
        (8, 3, 265, 1),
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

    // Skill (GA_Edgar_Skill / GE_Player_Edgar_Skill_Damage + 6 child packets)
    // Coeffs: Lv1 = 0.800, Lv8 = 1.371, Lv9 (A3 resonance) = 1.481.
    // At A0: ATK = 1000, DEF factor = 0.5.
    //   Lv1: 1000 * 0.800 * 0.5 = 400 / 1 per hit -> total 7 * 400 = 2800 / 1
    //   Lv8: 1000 * 1.371 * 0.5 = 1371 / 2 per hit -> total 7 * 1371 / 2 = 9597 / 2
    // At A3: resonance_3 grants +1 level -> Lv9:
    //   Lv9: 1000 * 1.481 * 0.5 = 1481 / 2 per hit -> total 7 * 1481 / 2 = 10367 / 2
    // At A4: A4 grants +50% (1/2) Skill damage bonus -> factor (1 + 1/2) = 3/2:
    //   Lv9: (1481 / 2) * (3 / 2) = 4443 / 4 per hit -> total 7 * 4443 / 4 = 31101 / 4
    for (level, awakening, expected_num, expected_den, total_num, total_den) in [
        (1, 0, 400, 1, 2800, 1),
        (8, 0, 1371, 2, 9597, 2),
        (8, 3, 1481, 2, 10367, 2),
        (8, 4, 4443, 4, 31101, 4),
    ] {
        let mut req = request();
        req.actors[0].talent_levels = Some([1, level, 1]);
        req.actors[0].awakening = ntesim_data::AwakeningSelection::prefix(awakening);
        req.actions = vec![make_action(
            0,
            0,
            "GA_Edgar_Skill",
            "GE_Player_Edgar_Skill_Damage",
            0,
            16_000_000,
        )];
        super::edgar_full::hold(&mut req, 0, 4_900_000);
        let report = run_game_scenario(&req, &ExecutionLimits::default()).unwrap();
        assert_eq!(
            report["execution_completed"], true,
            "{} {}",
            report["halt_diagnostic"], report["rejected_action"]
        );
        assert_eq!(report["hits_settled"], 7);
        let receipts = report["hit_receipts"].as_array().unwrap();
        assert_eq!(receipts.len(), 7);
        for receipt in receipts {
            assert_eq!(
                receipt["non_crit_damage"],
                json!(format!("{}/{}", expected_num, expected_den))
            );
            assert_eq!(
                crate::simulation::tests::support::hit_metadata(&report, receipt)["packet"]["damage_effect_id"],
                "GE_Player_Edgar_Skill_Damage"
            );
            assert_eq!(
                super::support::hit_metadata(&report, receipt)["packet"]["native_damage_source_category"],
                "EExecutionDamageSourceCategory::DAMAGE_SOURCE_CATEGORY_E"
            );
        }
        assert_eq!(
            serde_json::json!(formula_damage_total(&report)),
            json!(format!("{}/{}", total_num, total_den))
        );
    }

    // Burst (GA_Edgar_UltraSkill / GE_Player_Edgar_UltraSkill_Damage)
    // Coeffs: Lv1 = 4.000, Lv8 = 6.855, Lv9 (A3 resonance) = 7.404.
    // At A0: ATK = 1000, DEF factor = 0.5.
    //   Lv1: 1000 * 4.000 * 0.5 = 2000 / 1
    //   Lv8: 1000 * 6.855 * 0.5 = 6855 / 2
    // At A3: resonance_3 grants +1 level -> Lv9:
    //   Lv9: 1000 * 7.404 * 0.5 = 3702 / 1
    for (level, awakening, expected_num, expected_den) in
        [(1, 0, 2000, 1), (8, 0, 6855, 2), (8, 3, 3702, 1)]
    {
        let mut req = request();
        req.actors[0].talent_levels = Some([1, 1, level]);
        req.actors[0].awakening = ntesim_data::AwakeningSelection::prefix(awakening);
        req.actions = vec![make_action(
            0,
            0,
            "GA_Edgar_UltraSkill",
            "GE_Player_Edgar_UltraSkill_Damage",
            100,
            20_000_000,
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
            "EExecutionDamageSourceCategory::DAMAGE_SOURCE_CATEGORY_Q"
        );
    }
}

#[test]
fn edgar_key_extends_a0_wake_without_changing_packet_damage() {
    let mut req = request();
    req.actors[0].talent_levels = Some([1, 8, 8]);
    req.actors[0].awakening = ntesim_data::AwakeningSelection::prefix(0);
    req.actions = vec![
        make_action(
            0,
            0,
            "GA_Edgar_Skill",
            "GE_Player_Edgar_Skill_Damage",
            0,
            16_000_000,
        ),
        make_action(
            TAP_RECOVERY_US,
            0,
            "GA_Edgar_UltraSkill",
            "GE_Player_Edgar_UltraSkill_Damage",
            100,
            20_000_000,
        ),
    ];
    let report = run_game_scenario(&req, &ExecutionLimits::default()).unwrap();
    assert_eq!(
        report["execution_completed"], true,
        "{} {}",
        report["halt_diagnostic"], report["rejected_action"]
    );
    assert_eq!(report["hits_settled"], 2);
    assert_eq!(
        report["hit_receipts"][1]["non_crit_damage"],
        json!("6855/2")
    );
    let ticks = healing_ticks(&report);
    assert_eq!(ticks.len(), 11);
    assert_eq!(
        ticks
            .iter()
            .map(|tick| tick["time_us"].as_u64().unwrap())
            .collect::<Vec<_>>(),
        (1..=11)
            .map(|second| TAP_RECOVERY_US + 3_402_224 + second * 1_000_000)
            .collect::<Vec<_>>()
    );
}

fn switch(timestamp_us: u64, target_actor_index: usize) -> GameActionCommand {
    GameActionCommand::SwitchActor {
        timestamp_us,
        target_actor_index,
        cooldown_us: 0,
    }
}

fn add_mint(req: &mut GameScenarioRequest) {
    let mut ally = req.actors[0].clone();
    ally.slot = req.actors.len();
    ally.character_id = "character:1019".into();
    ally.awakening = Default::default();
    ally.initial_cycle = 0;
    req.actors.push(ally);
}

#[test]
fn edgar_teammate_support_grants_a1_key_and_shares_the_held_skill_and_burst_path() {
    for (awakening, expected_keys) in [([4].as_slice(), 1), ([1, 4].as_slice(), 2)] {
        let mut req = request();
        req.actors[0].awakening =
            ntesim_data::AwakeningSelection::selected(awakening.iter().copied()).unwrap();
        req.actors[0].talent_levels = Some([1, 8, 1]);
        req.actors[0].initial_cycle = 100;
        add_mint(&mut req);
        req.actions = vec![
            switch(0, 1),
            switch(2_000_000, 0),
            super::edgar_full::skill(2_100_000),
            super::edgar_full::burst(7_500_000),
        ];
        super::edgar_full::hold(&mut req, 2, 4_900_000);
        req.relative_duration_us = 22_000_000;
        let report = super::edgar_full::run(&req);
        assert_eq!(report["final_actor_states"][0]["cycle"]["spent"], 100);
        assert_eq!(
            super::edgar_full::heals(&report, "support_dispatch").len(),
            1
        );
        let hits: Vec<_> = report["hit_receipts"]
            .as_array()
            .unwrap()
            .iter()
            .filter(|hit| hit["actor_index"] == 0)
            .collect();
        assert_eq!(hits.len(), 8);
        for hit in &hits[..7] {
            assert_eq!(
                crate::simulation::tests::support::hit_metadata(&report, hit)["packet"]["damage_effect_id"],
                "GE_Player_Edgar_Skill_Damage"
            );
            // Level 8 Skill with A4 is .5 DEF Ã— 1.371 Ã— 1000 ATK Ã— 1.5.
            assert_eq!(hit["non_crit_damage"], json!("4113/4"));
        }
        assert_eq!(
            crate::simulation::tests::support::hit_metadata(&report, hits[7])["packet"]["damage_effect_id"],
            "GE_Player_Edgar_UltraSkill_Damage"
        );
        assert_eq!(hits[7]["non_crit_damage"], json!("2000/1"));
        let grants = super::edgar_full::heals(&report, "edgar_key_of_truth_granted");
        assert_eq!(grants.len(), expected_keys);
        for (index, grant) in grants.iter().enumerate() {
            assert_eq!(grant["data"]["stacks_before"], index);
            assert_eq!(grant["data"]["stacks"], index + 1);
            assert_eq!(grant["data"]["max_stacks"], 3);
        }
        let spawn = super::edgar_full::heals(&report, "edgar_field_spawned");
        assert_eq!(spawn.len(), 1);
        assert_eq!(spawn[0]["data"]["consumed"], expected_keys);
        assert_eq!(healing_ticks(&report).len(), 10 + expected_keys);
    }
}

#[test]
fn edgar_three_keys_cap_wake_at_thirteen_ticks() {
    let mut req = request();
    req.relative_duration_us = 68_000_000;
    // A native tap's 16s cooldown starts at .849585s.
    req.actions = [0, 17_000_000, 34_000_000, 51_000_000]
        .into_iter()
        .map(super::edgar_full::skill)
        .chain([super::edgar_full::burst(53_000_000)])
        .collect();
    let report = super::edgar_full::run(&req);
    let grants = super::edgar_full::heals(&report, "edgar_key_of_truth_granted");
    assert_eq!(grants.len(), 4);
    assert_eq!(grants[3]["data"]["stacks_before"], 3);
    assert_eq!(grants[3]["data"]["stacks"], 3);
    assert_eq!(grants[3]["data"]["max_stacks"], 3);
    let spawn = super::edgar_full::heals(&report, "edgar_field_spawned");
    assert_eq!(spawn[0]["data"]["consumed"], 3);
    assert_eq!(healing_ticks(&report).len(), 13);
}

#[test]
fn edgar_support_grants_one_key_to_its_owner_and_one_to_the_other_a1_edgar() {
    let mut req = request();
    req.actors[0].awakening = ntesim_data::AwakeningSelection::prefix(1);
    let mut other_edgar = req.actors[0].clone();
    other_edgar.slot = 1;
    req.actors.push(other_edgar);
    add_mint(&mut req);
    req.actors[2].initial_cycle = 100;
    req.active_actor_index = 2;
    req.actions = vec![switch(0, 0), super::edgar_full::burst(2_000_000)];
    let report = super::edgar_full::run(&req);
    let grants = super::edgar_full::heals(&report, "edgar_key_of_truth_granted");
    assert_eq!(grants.len(), 2);
    for (owner, grant) in grants.iter().enumerate() {
        assert_eq!(grant["to_actor"], owner);
        assert_eq!(grant["data"]["reason"], "support");
        assert_eq!(grant["data"]["stacks_before"], 0);
        assert_eq!(grant["data"]["stacks"], 1);
        assert_eq!(grant["data"]["max_stacks"], 3);
    }
    let owner = &report["final_actor_states"][0];
    let other = &report["final_actor_states"][1];
    assert_eq!(owner["resources"]["edgar.keys_of_truth"]["current"], 0);
    assert_eq!(other["resources"]["edgar.keys_of_truth"]["current"], 1);
    assert_eq!(healing_ticks(&report).len(), 11);
}

#[test]
fn edgar_key_gained_during_wake_extends_only_the_next_burst() {
    let mut req = request();
    req.actors[0].initial_energy = 200;
    req.actors[0].energy_capacity = 200;
    req.relative_duration_us = 32_000_000;
    req.actions = vec![
        super::edgar_full::burst(0),
        super::edgar_full::skill(4_000_000),
        super::edgar_full::burst(23_402_224),
    ];
    let report = super::edgar_full::run(&req);
    let spawn = super::edgar_full::heals(&report, "edgar_field_spawned");
    assert_eq!(spawn.len(), 2);
    assert_eq!(spawn[0]["data"]["consumed"], 0);
    assert_eq!(spawn[1]["data"]["consumed"], 1);
    let ticks = healing_ticks(&report);
    assert_eq!(ticks.len(), 21);
    assert_eq!(ticks[9]["time_us"], 13_402_224);
    assert_eq!(ticks[10]["time_us"], 27_804_448);
}

#[test]
fn edgar_a1_ignores_ally_skill_and_defeated_support_recipient() {
    let mut req = request();
    req.actors[0].awakening = ntesim_data::AwakeningSelection::prefix(1);
    add_mint(&mut req);
    req.active_actor_index = 1;
    req.actions = vec![
        make_action(
            0,
            1,
            "GA_Mint019_Skill",
            "GE_Player_Mint_Skill1_Damage_New",
            0,
            0,
        ),
        switch(2_000_000, 0),
        super::edgar_full::burst(2_100_000),
    ];
    let report = super::edgar_full::run(&req);
    assert!(super::edgar_full::heals(&report, "edgar_key_of_truth_granted").is_empty());
    assert_eq!(healing_ticks(&report).len(), 10);

    req.active_actor_index = 0;
    req.actors[0].initial_cycle = 100;
    req.actors[1].initial_hp = 0;
    req.actions = vec![switch(0, 1)];
    let report = run_game_scenario(&req, &ExecutionLimits::default()).unwrap();
    assert_eq!(report["execution_completed"], false);
    assert!(super::edgar_full::heals(&report, "support_dispatch").is_empty());
    assert!(super::edgar_full::heals(&report, "edgar_key_of_truth_granted").is_empty());
}

#[test]
fn edgar_team_support_grants_no_key_to_a_defeated_edgar() {
    let mut req = request();
    req.actors[0].awakening = ntesim_data::AwakeningSelection::prefix(1);
    add_mint(&mut req);
    let mut outgoing = req.actors[1].clone();
    outgoing.slot = 2;
    outgoing.character_id = "character:1003".into();
    outgoing.initial_cycle = 100;
    req.actors.push(outgoing);
    req.active_actor_index = 2;
    req.actors[0].initial_hp = 0;
    req.actions = vec![switch(0, 1)];
    let report = super::edgar_full::run(&req);
    assert_eq!(
        super::edgar_full::heals(&report, "support_dispatch").len(),
        1
    );
    assert!(super::edgar_full::heals(&report, "edgar_key_of_truth_granted").is_empty());
}

#[test]
fn edgar_skill_admits_switch_after_recovery_and_respects_defeated_targets() {
    let mut req = request();
    let mut ally = req.actors[0].clone();
    ally.character_id = "character:1019".into();
    ally.slot = 1;
    req.actors.push(ally);
    req.actions = vec![
        make_action(
            0,
            0,
            "GA_Edgar_Skill",
            "GE_Player_Edgar_Skill_Damage",
            0,
            16_000_000,
        ),
        GameActionCommand::SwitchActor {
            timestamp_us: TAP_RECOVERY_US,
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
    assert_eq!(report["hits_settled"], 1);
    for receipt in report["hit_receipts"].as_array().unwrap() {
        assert_eq!(receipt["actor_index"], 0);
    }

    let mut req_dead = request();
    req_dead.targets[0].hp_current = 0;
    let report_dead = run_game_scenario(&req_dead, &ExecutionLimits::default()).unwrap();
    assert_eq!(report_dead["execution_completed"], true);
    assert_eq!(report_dead["hits_settled"], 0);
}

#[test]
fn edgar_two_skill_one_burst_rotation_hit_count_and_energy() {
    let mut req = request();
    req.actors[0].talent_levels = Some([1, 8, 8]);
    req.actors[0].initial_energy = 100;
    req.actors[0].energy_capacity = 100;
    req.relative_duration_us = 35_000_000;
    req.actions = vec![
        make_action(
            0,
            0,
            "GA_Edgar_Skill",
            "GE_Player_Edgar_Skill_Damage",
            0,
            16_000_000,
        ),
        make_action(
            TAP_RECOVERY_US,
            0,
            "GA_Edgar_UltraSkill",
            "GE_Player_Edgar_UltraSkill_Damage",
            100,
            20_000_000,
        ),
        make_action(
            20_251_809,
            0,
            "GA_Edgar_Skill",
            "GE_Player_Edgar_Skill_Damage",
            0,
            16_000_000,
        ),
    ];
    let report = run_game_scenario(&req, &ExecutionLimits::default()).unwrap();
    assert_eq!(
        report["execution_completed"], true,
        "{} {}",
        report["halt_diagnostic"], report["rejected_action"]
    );
    assert_eq!(report["hits_settled"], 3);
    assert_eq!(report["final_actor_states"][0]["spent_energy"], 100);
}

fn healing_ticks(report: &serde_json::Value) -> Vec<serde_json::Value> {
    report["trace"]
        .as_array()
        .unwrap()
        .iter()
        .filter(|event| event["event_kind"] == "edgar_field_heal")
        .cloned()
        .collect()
}

#[test]
fn edgar_ultimate_healing_curves_follow_native_burst_coordinate() {
    for (purchase, awakening, flat, permyriad) in
        [(1, 0, 350, 110), (8, 0, 600, 188), (8, 3, 648, 203)]
    {
        let mut req = request();
        req.relative_duration_us = 1_000_000;
        req.actors[0].initial_hp = 1_000;
        req.actors[0].initial_hp_max = 10_000;
        req.actors[0].talent_levels = Some([1, 1, purchase]);
        req.actors[0].awakening = ntesim_data::AwakeningSelection::prefix(awakening);
        req.actions = vec![make_action(
            0,
            0,
            "GA_Edgar_UltraSkill",
            "GE_Player_Edgar_UltraSkill_Damage",
            100,
            0,
        )];
        let report = run_game_scenario(&req, &ExecutionLimits::default()).unwrap();
        let ticks = healing_ticks(&report);
        assert_eq!(ticks.len(), 1);
        assert_eq!(ticks[0]["time_us"], 4_402_224);
        let expected = flat + (10_000 * permyriad + 5_000) / 10_000;
        assert_eq!(ticks[0]["data"]["gross"], expected);
    }
}

#[test]
fn edgar_healing_tracks_field_switch_overflow_deadlines_and_recast_generation() {
    let mut req = request();
    req.relative_duration_us = 32_000_000;
    req.actors[0].initial_hp = 10_000;
    req.actors[0].initial_hp_max = 10_000;
    req.actors[0].initial_energy = 200;
    req.actors[0].energy_capacity = 200;
    req.actors[0].talent_levels = Some([1, 1, 1]);
    let mut ally = req.actors[0].clone();
    ally.slot = 1;
    ally.character_id = "character:1019".into();
    ally.initial_hp = 100;
    ally.initial_hp_max = 2_000;
    req.actors.push(ally);
    req.actions = vec![
        make_action(
            0,
            0,
            "GA_Edgar_UltraSkill",
            "GE_Player_Edgar_UltraSkill_Damage",
            100,
            0,
        ),
        GameActionCommand::SwitchActor {
            timestamp_us: 3_500_000,
            target_actor_index: 1,
            cooldown_us: 0,
        },
        GameActionCommand::SwitchActor {
            timestamp_us: 5_000_000,
            target_actor_index: 0,
            cooldown_us: 0,
        },
        make_action(
            23_402_224,
            0,
            "GA_Edgar_UltraSkill",
            "GE_Player_Edgar_UltraSkill_Damage",
            100,
            0,
        ),
    ];
    let report = super::edgar_full::run(&req);
    let ticks = healing_ticks(&report);
    let times = ticks
        .iter()
        .map(|tick| tick["time_us"].as_u64().unwrap())
        .collect::<Vec<_>>();
    let expected_times: Vec<_> = [3_402_224, 26_804_448]
        .into_iter()
        .flat_map(|release| (1..=10).map(move |second| release + second * 1_000_000))
        .collect();
    assert_eq!(times, expected_times);
    assert_eq!(ticks[0]["data"]["applied"], 460);
    assert_eq!(ticks[1]["active_actor"], 0);
    assert_eq!(ticks[1]["to_actor"], 0);
    assert_eq!(report["final_actor_states"][1]["hp"], 560);
    assert_eq!(report["final_actor_states"][0]["hp"], 10_000);
    assert_eq!(
        ticks
            .iter()
            .filter(|tick| tick["data"]["applied"] == 0 && tick["data"]["overflow"] == 460)
            .count(),
        19
    );

    req.relative_duration_us = 9_999_999;
    req.actions.truncate(2);
    let prior = run_game_scenario(&req, &ExecutionLimits::default()).unwrap();
    assert_eq!(healing_ticks(&prior).len(), 9);
    assert_eq!(prior["execution_completed"], true);
    req.relative_duration_us = 10_000_000;
    let exact = run_game_scenario(&req, &ExecutionLimits::default()).unwrap();
    assert_eq!(healing_ticks(&exact).len(), 10);
    assert_eq!(exact["execution_completed"], true);
}

#[test]
fn edgar_failed_admission_does_not_create_healing_stream() {
    let mut req = request();
    req.actors[0].talent_levels = None;
    req.actions = vec![make_action(
        0,
        0,
        "GA_Edgar_UltraSkill",
        "GE_Player_Edgar_UltraSkill_Damage",
        100,
        0,
    )];
    let report = run_game_scenario(&req, &ExecutionLimits::default()).unwrap();
    assert_eq!(healing_ticks(&report).len(), 10);
    req.actors[0].initial_energy = 0;
    req.actions = vec![make_action(
        0,
        0,
        "GA_Edgar_UltraSkill",
        "GE_Player_Edgar_UltraSkill_Damage",
        100,
        0,
    )];
    let failed = run_game_scenario(&req, &ExecutionLimits::default()).unwrap();
    assert_eq!(failed["execution_completed"], false);
    assert!(healing_ticks(&failed).is_empty());
}

#[test]
fn edgar_a5_burst_heals_from_projected_max_hp_and_rejects_missing_or_contradictory_provenance() {
    let mut req = request();
    req.relative_duration_us = 1_000_000;
    req.actors[0].awakening = ntesim_data::AwakeningSelection::prefix(5);
    set_a5_vitals(&mut req.actors[0], 10_000);
    req.actors[0].static_stats.hp_flat = Ratio::zero();
    req.actors[0].initial_hp = 1;
    req.actions = vec![make_action(
        0,
        0,
        "GA_Edgar_UltraSkill",
        "GE_Player_Edgar_UltraSkill_Damage",
        100,
        0,
    )];
    let report = run_game_scenario(&req, &ExecutionLimits::default()).unwrap();
    let ticks = healing_ticks(&report);
    assert_eq!(ticks.len(), 1);
    assert_eq!(ticks[0]["data"]["hp_max"], 12_000);
    assert_eq!(ticks[0]["data"]["gross"], 520);
    assert_eq!(report["final_actor_states"][0]["hp_max"], 12_000);
    assert_eq!(report["final_actor_states"][0]["hp"], 521);
    let repeated = run_game_scenario(&req, &ExecutionLimits::default()).unwrap();
    assert_eq!(repeated["final_actor_states"][0]["hp_max"], 12_000);
    let mut full = req.clone();
    full.actors[0].initial_hp = 12_000;
    let full_report = run_game_scenario(&full, &ExecutionLimits::default()).unwrap();
    assert_eq!(full_report["final_actor_states"][0]["hp"], 12_000);

    let mut missing = req.clone();
    missing.actors[0].static_stats.base_hp = None;
    let error = run_game_scenario(&missing, &ExecutionLimits::default()).unwrap_err();
    assert!(error.contains("Edgar A5 Burst requires base-HP provenance"));

    let mut omitted = req.clone();
    omitted.actors[0].static_stats.hp_percent = Ratio::zero();
    omitted.actors[0].static_stats.hp = 10_000;
    omitted.actors[0].initial_hp_max = 10_000;
    let error = run_game_scenario(&omitted, &ExecutionLimits::default()).unwrap_err();
    assert!(error.contains("HP percent pool omits the A5 contribution"));

    let mut contradictory = req;
    contradictory.actors[0].initial_hp_max = 11_999;
    let error = run_game_scenario(&contradictory, &ExecutionLimits::default()).unwrap_err();
    assert!(error.contains("Edgar A5 MaxHP provenance mismatch"));
}

#[test]
fn edgar_healing_callback_cannot_revive_a_dead_source_or_recipient() {
    let mut req = request();
    req.actors[0].static_stats.healing_bonus = Ratio {
        numerator: 1,
        denominator: 2,
    };
    let mut ally = req.actors[0].clone();
    ally.slot = 1;
    ally.character_id = "character:1019".into();
    req.actors.push(ally);
    let event = crate::callbacks::ContentEvent::EdgarHealTick {
        actor_index: 0,
        generation: 1,
        end_time_us: 10_000_000,
        interval_us: 1_000_000,
        flat_heal: crate::simulation::ExactFraction::new(350, 1).unwrap(),
        max_hp_ratio: crate::simulation::ExactFraction::new(11, 1000).unwrap(),
    };

    let mut state = crate::simulation::state::GameSimulatorState::new(&req);
    state.advance_unpaused_test_clock(1_000_000);
    state.active_actor_index = 1;
    state.actors[1].hp = 0;
    if let crate::characters::RuntimeState::Edgar(edgar) = &mut state.actors[0].character {
        edgar.healing_generation = 1;
    }
    let mut queue = crate::simulation::timer_queue::EventQueue::new();
    let mut sequence = 0;
    let mut trace = crate::simulation::GameTrace::new(true);
    crate::callbacks::apply(
        event.clone(),
        &mut crate::runtime_api::CallbackContext {
            state: &mut state,
            request: &req,
            queue: &mut queue,
            sequence: &mut sequence,
            trace: &mut trace,
        },
    )
    .unwrap();
    assert_eq!(state.actors[1].hp, 0);
    assert!(
        trace[0]
            .data
            .as_ref()
            .is_some_and(|d| d.target_alive == Some(false) && d.applied == Some(0))
    );

    state.actors[0].hp = 0;
    if let crate::characters::RuntimeState::Edgar(edgar) = &mut state.actors[0].character {
        edgar.healing_generation = 1;
    }
    trace.truncate(0);
    queue.clear();
    crate::callbacks::apply(
        event,
        &mut crate::runtime_api::CallbackContext {
            state: &mut state,
            request: &req,
            queue: &mut queue,
            sequence: &mut sequence,
            trace: &mut trace,
        },
    )
    .unwrap();
    assert_eq!(trace[0].event_kind, "edgar_healing_cancelled");
    assert!(queue.is_empty());
}

#[test]
fn edgar_healing_rejects_zero_denominator_static_source_bonus() {
    let mut req = request();
    req.actors[0].static_stats.healing_bonus = Ratio {
        numerator: 1,
        denominator: 0,
    };
    let error = run_game_scenario(&req, &ExecutionLimits::default()).unwrap_err();
    assert!(error.contains("fraction denominator cannot be zero"));
}

#[test]
fn edgar_healing_callback_samples_live_source_max_hp_and_applies_healing_modifiers() {
    let mut req = request();
    let event = crate::callbacks::ContentEvent::EdgarHealTick {
        actor_index: 0,
        generation: 1,
        end_time_us: 10_000_000,
        interval_us: 1_000_000,
        flat_heal: crate::simulation::ExactFraction::new(350, 1).unwrap(),
        max_hp_ratio: crate::simulation::ExactFraction::new(11, 1000).unwrap(),
    };
    let mut state = crate::simulation::state::GameSimulatorState::new(&req);
    state.advance_unpaused_test_clock(1_000_000);
    state.actors[0].hp = 100;
    state.actors[0].hp_max = 20_000;
    if let crate::characters::RuntimeState::Edgar(edgar) = &mut state.actors[0].character {
        edgar.healing_generation = 1;
    }
    let mut queue = crate::simulation::timer_queue::EventQueue::new();
    let mut sequence = 0;
    let mut trace = crate::simulation::GameTrace::new(true);
    crate::callbacks::apply(
        event.clone(),
        &mut crate::runtime_api::CallbackContext {
            state: &mut state,
            request: &req,
            queue: &mut queue,
            sequence: &mut sequence,
            trace: &mut trace,
        },
    )
    .unwrap();
    assert_eq!(
        trace[0].data.as_ref().and_then(|d| d.hp_max.zip(d.gross)),
        Some((20_000, 570))
    );
    assert_eq!(state.actors[0].hp, 670);

    let mut fractional_req = request();
    let mut ally = fractional_req.actors[0].clone();
    ally.slot = 1;
    ally.character_id = "character:1019".into();
    ally.initial_hp = 100;
    ally.initial_hp_max = 2_000;
    fractional_req.actors.push(ally);
    let mut fractional_state = crate::simulation::state::GameSimulatorState::new(&fractional_req);
    fractional_state.advance_unpaused_test_clock(1_000_000);
    fractional_state.active_actor_index = 1;
    fractional_state.actors[0].hp_max = 50;
    if let crate::characters::RuntimeState::Edgar(edgar) = &mut fractional_state.actors[0].character
    {
        edgar.healing_generation = 1;
    }
    let mut fractional_queue = crate::simulation::timer_queue::EventQueue::new();
    let mut fractional_sequence = 0;
    let mut fractional_trace = crate::simulation::GameTrace::new(true);
    crate::callbacks::apply(
        event.clone(),
        &mut crate::runtime_api::CallbackContext {
            state: &mut fractional_state,
            request: &fractional_req,
            queue: &mut fractional_queue,
            sequence: &mut fractional_sequence,
            trace: &mut fractional_trace,
        },
    )
    .unwrap();
    assert!(fractional_trace[0].data.as_ref().is_some_and(|d| {
        d.gross == Some(351) && d.applied == Some(351) && d.overflow == Some(0)
    }));
    assert_eq!(fractional_state.actors[1].hp, 451);

    for (modifier, actor_index) in [("healing_bonus", 0), ("incoming_healing_bonus", 0)] {
        req.actors[0].initial_hp = 100;
        let mut state = crate::simulation::state::GameSimulatorState::new(&req);
        state.advance_unpaused_test_clock(1_000_000);
        state.actors[0].hp_max = 20_000;
        state.actors[0].hp = 100;
        state
            .apply_buff(
                0,
                crate::simulation::state::TimedBuffDeclaration::reset(
                    "test.edgar_healing_modifier",
                    "test",
                    ntesim_core::buffs::dispatch::BuffRecipient::SpecificActor(actor_index),
                    10_000_000,
                    ntesim_core::buffs::dispatch::BuffStackingScope::PerSource,
                    std::collections::BTreeMap::from([(
                        modifier.into(),
                        crate::simulation::ExactFraction::new(1, 10).unwrap(),
                    )]),
                ),
            )
            .unwrap();
        if let crate::characters::RuntimeState::Edgar(edgar) = &mut state.actors[0].character {
            edgar.healing_generation = 1;
        }
        let mut queue = crate::simulation::timer_queue::EventQueue::new();
        let mut sequence = 0;
        let mut trace = crate::simulation::GameTrace::new(true);
        crate::callbacks::apply(
            event.clone(),
            &mut crate::runtime_api::CallbackContext {
                state: &mut state,
                request: &req,
                queue: &mut queue,
                sequence: &mut sequence,
                trace: &mut trace,
            },
        )
        .unwrap();
        assert_eq!(
            trace[0].data.as_ref().and_then(|d| d.gross.zip(d.applied)),
            Some((627, 627))
        );
        assert_eq!(state.actors[0].hp, 727);
    }
}

#[test]
fn edgar_heal_uses_stacked_source_outgoing_and_recipient_incoming_only() {
    let mut req = request();
    for (slot, character_id) in [(1, "character:1019"), (2, "character:1042")] {
        let mut ally = req.actors[0].clone();
        ally.slot = slot;
        ally.character_id = character_id.into();
        ally.initial_hp = 10;
        req.actors.push(ally);
    }
    let mut state = crate::simulation::state::GameSimulatorState::new(&req);
    state.advance_unpaused_test_clock(1);
    state.active_actor_index = 1;
    state.actors[0].hp_max = 50;
    state.actors[1].hp = 10;
    state.actors[2].hp = 10;
    if let crate::characters::RuntimeState::Edgar(edgar) = &mut state.actors[0].character {
        edgar.healing_generation = 1;
    }
    let mut apply = |id: &str, actor: usize, stat: &str, numerator: u128, denominator: u128| {
        state
            .apply_buff(
                0,
                crate::simulation::state::TimedBuffDeclaration::reset(
                    id,
                    "test",
                    ntesim_core::buffs::dispatch::BuffRecipient::SpecificActor(actor),
                    100,
                    ntesim_core::buffs::dispatch::BuffStackingScope::PerSource,
                    std::collections::BTreeMap::from([(
                        stat.into(),
                        crate::simulation::ExactFraction::new(numerator, denominator).unwrap(),
                    )]),
                ),
            )
            .unwrap();
    };
    apply("outgoing.one", 0, "healing_bonus", 1, 10);
    apply("outgoing.two", 0, "healing_bonus", 1, 10);
    apply("source.incoming", 0, "incoming_healing_bonus", 9, 10);
    apply("recipient.incoming", 1, "incoming_healing_bonus", 1, 5);
    apply("recipient.outgoing", 1, "healing_bonus", 9, 10);
    req.actors[0].static_stats.healing_bonus = Ratio {
        numerator: 1,
        denominator: 5,
    };

    let mut queue = crate::simulation::timer_queue::EventQueue::new();
    let mut sequence = 0;
    let mut trace = crate::simulation::GameTrace::new(true);
    crate::callbacks::apply(
        crate::callbacks::ContentEvent::EdgarHealTick {
            actor_index: 0,
            generation: 1,
            end_time_us: 1,
            interval_us: 1,
            flat_heal: crate::simulation::ExactFraction::new(7, 2).unwrap(),
            max_hp_ratio: crate::simulation::ExactFraction::new(0, 1).unwrap(),
        },
        &mut crate::runtime_api::CallbackContext {
            state: &mut state,
            request: &req,
            queue: &mut queue,
            sequence: &mut sequence,
            trace: &mut trace,
        },
    )
    .unwrap();
    assert_eq!(
        trace[0].data.as_ref().and_then(|d| d.gross.zip(d.applied)),
        Some((6, 6))
    );
    assert_eq!(state.actors[1].hp, 16);
    assert_eq!(state.actors[2].hp, 10);
    assert!(queue.is_empty());
}

#[test]
fn edgar_healing_samples_off_field_source_current_recipient_expiry_and_source_life() {
    let mut req = request();
    for (slot, character_id) in [
        (1, "character:1019"),
        (2, "character:1042"),
        (3, "character:1046"),
    ] {
        let mut ally = req.actors[0].clone();
        ally.slot = slot;
        ally.character_id = character_id.into();
        ally.initial_hp = 100;
        req.actors.push(ally);
    }
    let mut state = crate::simulation::state::GameSimulatorState::new(&req);
    state.active_actor_index = 1;
    state.actors[0].hp = 100;
    state.actors[0].hp_max = 100;
    state.actors[1].hp = 100;
    state.actors[2].hp = 100;
    state.actors[3].hp = 100;
    if let crate::characters::RuntimeState::Edgar(edgar) = &mut state.actors[0].character {
        edgar.healing_generation = 1;
    }
    let add_buff = |state: &mut crate::simulation::state::GameSimulatorState,
                    owner_actor: usize,
                    id: &str,
                    recipient,
                    stat: &str,
                    duration_us: u64,
                    amount: crate::simulation::ExactFraction,
                    source_lifetime| {
        state
            .buffs
            .apply_buff(
                ntesim_core::buffs::dispatch::BuffDefinition {
                    stacking_scope: ntesim_core::buffs::dispatch::BuffStackingScope::PerSource,
                    semantic_tags: Default::default(),
                    source_lifetime,
                    id: id.into(),
                    source: id.into(),
                    recipient,
                    duration_us: Some(duration_us),
                    refresh_policy: ntesim_core::buffs::dispatch::RefreshPolicy::Disallow,
                    max_stacks: 1,
                    decay_policy: ntesim_core::buffs::dispatch::DecayPolicy::AllAtOnce,
                    stat_modifiers: std::collections::BTreeMap::from([(
                        stat.into(),
                        ntesim_core::kernel::formula::Ratio {
                            numerator: u64::try_from(amount.numerator).unwrap(),
                            denominator: u64::try_from(amount.denominator).unwrap(),
                        },
                    )]),
                },
                owner_actor,
                0,
            )
            .unwrap();
    };
    add_buff(
        &mut state,
        0,
        "edgar.outgoing",
        ntesim_core::buffs::dispatch::BuffRecipient::SpecificActor(0),
        "healing_bonus",
        20,
        crate::simulation::ExactFraction::new(1, 5).unwrap(),
        ntesim_core::buffs::dispatch::BuffSourceLifetime::WhileAlive,
    );
    add_buff(
        &mut state,
        3,
        "ally.incoming.long",
        ntesim_core::buffs::dispatch::BuffRecipient::ActiveActor,
        "incoming_healing_bonus",
        20,
        crate::simulation::ExactFraction::new(1, 5).unwrap(),
        ntesim_core::buffs::dispatch::BuffSourceLifetime::WhileAlive,
    );
    add_buff(
        &mut state,
        3,
        "ally.incoming.short",
        ntesim_core::buffs::dispatch::BuffRecipient::ActiveActor,
        "incoming_healing_bonus",
        8,
        crate::simulation::ExactFraction::new(1, 10).unwrap(),
        ntesim_core::buffs::dispatch::BuffSourceLifetime::WhileAlive,
    );
    let mut queue = crate::simulation::timer_queue::EventQueue::new();
    let mut sequence = 0;
    let mut trace = crate::simulation::GameTrace::new(true);
    let mut tick = |state: &mut crate::simulation::state::GameSimulatorState,
                    time_us: u64,
                    active_actor_index: usize| {
        state.advance_unpaused_test_clock(time_us);
        state.active_actor_index = active_actor_index;
        crate::callbacks::apply(
            crate::callbacks::ContentEvent::EdgarHealTick {
                actor_index: 0,
                generation: 1,
                end_time_us: time_us,
                interval_us: 1,
                flat_heal: crate::simulation::ExactFraction::new(100, 1).unwrap(),
                max_hp_ratio: crate::simulation::ExactFraction::new(0, 1).unwrap(),
            },
            &mut crate::runtime_api::CallbackContext {
                state,
                request: &req,
                queue: &mut queue,
                sequence: &mut sequence,
                trace: &mut trace,
            },
        )
        .unwrap();
        trace.last().unwrap().data.clone().unwrap()
    };
    let first = tick(&mut state, 1, 1);
    assert_eq!(state.actors[1].hp, 256);
    assert_eq!((first.gross, first.applied), (Some(156), Some(156)));
    let second = tick(&mut state, 8, 2);
    assert_eq!(state.actors[2].hp, 244);
    assert_eq!((second.gross, second.applied), (Some(144), Some(144)));
    state.actors[3].hp = 0;
    let third = tick(&mut state, 9, 1);
    assert_eq!(state.actors[1].hp, 376);
    assert_eq!((third.gross, third.applied), (Some(120), Some(120)));
}

#[test]
fn edgar_a5_burst_succeeds_with_fadia_b4_r6_team_max_hp_bonus() {
    let mut req = request();
    req.actors[0].awakening = ntesim_data::AwakeningSelection::prefix(5);
    set_a5_vitals(&mut req.actors[0], 10_000);
    let mut fadia = req.actors[0].clone();
    fadia.slot = 1;
    fadia.character_id = "character:1039".into();
    fadia.energy_capacity = 120;
    fadia.purchased_qte_level = None;
    fadia.awakening = ntesim_data::AwakeningSelection::prefix(6);
    fadia.static_stats.base_hp = Some(10_000);
    fadia.static_stats.hp_percent = Ratio::zero();
    fadia.static_stats.hp = 10_000;
    fadia.initial_hp = 10_000;
    fadia.initial_hp_max = 10_000;
    req.actors.push(fadia);
    req.relative_duration_us = 2_000_000;
    req.actions = vec![make_action(
        0,
        0,
        "GA_Edgar_UltraSkill",
        "GE_Player_Edgar_UltraSkill_Damage",
        100,
        20_000_000,
    )];
    let report = run_game_scenario(&req, &ExecutionLimits::default()).unwrap();
    assert_eq!(
        report["execution_completed"], true,
        "{} {}",
        report["halt_diagnostic"], report["rejected_action"]
    );
    // Edgar base 10_000 * (1 + 0.20 A5 + 0.10 Fadia B4 + 0.10 Fadia R6) = 14_000 MaxHP.
    assert_eq!(report["final_actor_states"][0]["hp_max"], 14_000);
}
