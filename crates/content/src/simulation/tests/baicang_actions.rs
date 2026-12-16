use super::*;
use crate::simulation::tests::support::formula_damage_total;
use crate::simulation::tests::support::run_completed;
use serde_json::json;

#[test]
fn baicang_selected_a6_crit_is_separate_from_resonance_team_atk() {
    // Burst primary Lv1=4.0, Lv2=4.32. R3 raises the coefficient;
    // ETD-4 grants .20 base ATK. Effect6 grants .30 crit; R6 adds another .20 base ATK.
    for (effects, damage, crit_num, crit_den) in [
        (vec![6], 2400, 3, 10),
        (vec![1, 2, 3, 4, 5], 2592, 0, 1),
        (vec![1, 2, 3, 4, 5, 6], 3024, 3, 10),
    ] {
        let mut req = request();
        req.actors[0].awakening = ntesim_data::AwakeningSelection::selected(effects).unwrap();
        req.actors[0].static_stats.crit_rate = Ratio::zero();
        req.actors[0].initial_energy = 120;
        req.actors[0].energy_capacity = 120;
        req.relative_duration_us = 1_000_000;
        req.actions = vec![make_action(
            0,
            0,
            "GA_Cang_UltraSkill",
            "GE_Player_Cang_UltraSkill2_Damage",
            120,
            20_000_000,
        )];
        let report = run_game_scenario(&req, &ExecutionLimits::default()).unwrap();
        assert_eq!(report["hits_settled"], 1);
        let frames = report["state_timeline"].as_array().unwrap();
        assert_eq!(frames[0]["inspection"][0]["atk"], "1200/1");
        let active = frames
            .iter()
            .flat_map(|frame| frame["inspection"].as_array().into_iter().flatten())
            .rfind(|entry| entry["slot"] == 0)
            .unwrap();
        let atk = if req.actors[0].awakening.has_resonance_6() {
            "1400/1"
        } else {
            "1200/1"
        };
        assert_eq!(active["atk"], atk);
        assert_eq!(active["crit_rate"], report["hit_receipts"][0]["crit_rate"]);
        assert_eq!(
            report["hit_receipts"][0]["non_crit_damage"],
            json!(format!("{}/{}", damage, 1))
        );
        assert_eq!(
            report["hit_receipts"][0]["crit_rate"],
            json!(format!("{}/{}", crit_num, crit_den))
        );
    }
}

use crate::simulation::tests::support::make_action;

pub(super) fn request() -> GameScenarioRequest {
    let mut req = sample_s1_request();
    req.actors[0].character_id = "character:1023".into();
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
    req.targets[0].resistance = Ratio::zero();
    req.targets[0].level = 80;
    req.actions = vec![make_action(
        0,
        0,
        "GA_Cang_Melee",
        "GE_Player_Cang_Melee1_Damage",
        0,
        0,
    )];
    req
}

const NORMAL_STARTS: [u64; 6] = [0, 923_724, 1_764_001, 2_982_688, 4_570_229, 5_390_508];

fn normal(time: u64) -> GameActionCommand {
    make_action(
        time,
        0,
        "GA_Cang_Melee",
        "GE_Player_Cang_Melee1_Damage",
        0,
        0,
    )
}
fn skill(time: u64) -> GameActionCommand {
    make_action(
        time,
        0,
        "GA_Cang_Skill",
        "GE_Player_Cang_Skill_Damage",
        0,
        0,
    )
}

#[test]
fn baicang_normal_skill_and_burst_use_native_talent_coefficients_and_resonance_bonus() {
    // ETD-4 supplies +20% base ATK even with no Skia in the party.
    // A2 adds +6% per reached Power Word; R3 raises the talent coordinate.
    // With DEF .5, each milli-coefficient contributes ATK / 2000.
    for (level, awakening, expected_num, expected_den) in [
        (1, 0, 285, 1),
        (8, 0, 2442, 5),
        (8, 1, 2442, 5),
        (8, 3, 2637, 5), // A2 grants +6% ATK, A3 adds resonance_3 (+1 level -> Lv9)
        (8, 4, 2637, 5),
    ] {
        let mut req = request();
        req.actors[0].talent_levels = Some([level, 1, 1]);
        req.actors[0].awakening = ntesim_data::AwakeningSelection::prefix(awakening);
        let report = run_completed(&req);
        assert_eq!(report["hits_settled"], 1);
        assert_eq!(
            report["hit_receipts"][0]["non_crit_damage"],
            json!(format!("{}/{}", expected_num, expected_den))
        );
        assert_eq!(
            support::hit_metadata(&report, &report["hit_receipts"][0])["packet"]["native_damage_source_category"],
            "EExecutionDamageSourceCategory::DAMAGE_SOURCE_CATEGORY_A"
        );
    }

    // The ordinary Skill does not generate a Power Word.
    for (level, awakening, expected_num, expected_den) in [
        (1, 0, 720, 1),
        (8, 0, 6171, 5),
        (8, 1, 6171, 5),
        (8, 2, 6171, 5),
        (8, 3, 6663, 5),
    ] {
        let mut req = request();
        req.actors[0].talent_levels = Some([1, level, 1]);
        req.actors[0].awakening = ntesim_data::AwakeningSelection::prefix(awakening);
        req.actions = vec![make_action(
            0,
            0,
            "GA_Cang_Skill",
            "GE_Player_Cang_Skill_Damage",
            0,
            6_000_000,
        )];
        let report = run_completed(&req);
        assert_eq!(report["hits_settled"], 1);
        assert_eq!(
            report["hit_receipts"][0]["non_crit_damage"],
            json!(format!("{}/{}", expected_num, expected_den))
        );
        assert_eq!(
            support::hit_metadata(&report, &report["hit_receipts"][0])["packet"]["native_damage_source_category"],
            "EExecutionDamageSourceCategory::DAMAGE_SOURCE_CATEGORY_E"
        );
    }

    // A fresh Burst without retained Words starts at 1200 ATK.
    for (level, awakening, expected_num, expected_den) in [
        (1, 0, 2400, 1),
        (8, 0, 4113, 1),
        (8, 1, 4113, 1),
        (8, 3, 22212, 5),
    ] {
        let mut req = request();
        req.actors[0].initial_energy = 120;
        req.actors[0].energy_capacity = 120;
        req.actors[0].talent_levels = Some([1, 1, level]);
        req.actors[0].awakening = ntesim_data::AwakeningSelection::prefix(awakening);
        req.actions = vec![make_action(
            0,
            0,
            "GA_Cang_UltraSkill",
            "GE_Player_Cang_UltraSkill2_Damage",
            120,
            20_000_000,
        )];
        let report = run_completed(&req);
        assert_eq!(report["hits_settled"], 7);
        assert_eq!(
            report["hit_receipts"][0]["non_crit_damage"],
            json!(format!("{}/{}", expected_num, expected_den))
        );
        assert_eq!(
            support::hit_metadata(&report, &report["hit_receipts"][0])["packet"]["native_damage_source_category"],
            "EExecutionDamageSourceCategory::DAMAGE_SOURCE_CATEGORY_Q"
        );
    }
}

#[test]
fn baicang_domain_packet_train_uses_effective_coordinate_and_native_metadata() {
    for (
        level,
        awakening,
        expected_ticks,
        expected_rate,
        expected_tick_damage,
        expected_tick_den,
        expected_primary_num,
        expected_primary_den,
    ) in [
        (1, 0, 6, json!("2/5"), 1200, 5, 2400, 1),
        (8, 0, 6, json!("343/500"), 2058, 5, 4113, 1),
        (8, 3, 6, json!("37/50"), 2220, 5, 22212, 5),
        (8, 5, 8, json!("37/50"), 2220, 5, 22212, 5),
    ] {
        let mut req = request();
        req.actors[0].initial_energy = 120;
        req.actors[0].energy_capacity = 120;
        req.actors[0].awakening = ntesim_data::AwakeningSelection::prefix(awakening);
        req.actors[0].talent_levels = Some([1, 1, level]);
        req.actions = vec![make_action(
            0,
            0,
            "GA_Cang_UltraSkill",
            "GE_Player_Cang_UltraSkill2_Damage",
            120,
            20_000_000,
        )];
        let report = run_completed(&req);
        assert_eq!(report["hits_settled"], 1 + expected_ticks);
        assert_eq!(report["final_actor_states"][0]["spent_energy"], 120);
        let ticks = report["hit_receipts"]
            .as_array()
            .unwrap()
            .iter()
            .filter(|hit| crate::simulation::tests::support::hit_metadata(&report, hit)["packet"]["damage_effect_id"] == "GE_Player_Cang_UltraSkill_Damage")
            .collect::<Vec<_>>();
        assert_eq!(ticks.len(), expected_ticks);
        assert_eq!(ticks.first().unwrap()["time_us"], 4_854_959);
        assert_eq!(
            ticks.last().unwrap()["time_us"],
            if awakening >= 5 {
                18_854_959
            } else {
                14_854_959
            }
        );
        assert_eq!(ticks[0]["scaling_rate"], expected_rate);
        let tick_packet = &support::hit_metadata(&report, ticks[0])["packet"];
        assert_eq!(tick_packet["fixed_crit_rate"], json!("1/2"));
        assert_eq!(
            tick_packet["semantic_tags"],
            json!([
                "State.Damage",
                "State.Damage.Dot",
                "State.Damage.UltraSkill"
            ])
        );
        assert_eq!(
            tick_packet["native_damage_source_category"],
            "EExecutionDamageSourceCategory::DAMAGE_SOURCE_CATEGORY_Q"
        );
        let tick_damage = ExactFraction::new(expected_tick_damage, expected_tick_den).unwrap();
        for tick in &ticks {
            assert_eq!(tick["non_crit_damage"], json!(tick_damage));
        }
        let total = ExactFraction::new(expected_primary_num, expected_primary_den)
            .unwrap()
            .add(
                tick_damage
                    .mul(ExactFraction::new(expected_ticks as u128, 1).unwrap())
                    .unwrap(),
            )
            .unwrap();
        assert_eq!(formula_damage_total(&report), total);
    }
}

#[test]
fn baicang_domain_validates_admission_and_resolves_live_execute_and_fatal_hit() {
    let burst = || {
        make_action(
            0,
            0,
            "GA_Cang_UltraSkill",
            "GE_Player_Cang_UltraSkill2_Damage",
            120,
            20_000_000,
        )
    };
    let mut pending = request();
    pending.actors[0].initial_energy = 120;
    pending.actors[0].energy_capacity = 120;
    pending.actions = vec![burst()];
    pending.relative_duration_us = 2_000_000;
    let at_tick = run_game_scenario(&pending, &ExecutionLimits::default()).unwrap();
    assert_eq!(at_tick["hits_settled"], 2);
    pending.relative_duration_us = 1_999_999;
    let before_tick = run_game_scenario(&pending, &ExecutionLimits::default()).unwrap();
    assert_eq!(before_tick["hits_settled"], 1);

    let mut failed = request();
    failed.actors[0].initial_energy = 0;
    failed.actions = vec![burst()];
    let failed_report = run_game_scenario(&failed, &ExecutionLimits::default()).unwrap();
    assert_eq!(failed_report["hits_settled"], 0);

    let mut execute = request();
    execute.actors[0].initial_energy = 120;
    execute.actors[0].energy_capacity = 120;
    execute.actions = vec![burst()];
    execute.targets[0].hp_max = 100_000;
    execute.targets[0].hp_current = 9_999;
    let report = run_game_scenario(&execute, &ExecutionLimits::default()).unwrap();
    assert_eq!(report["final_target_states"][0]["hp_current"], 0);
    assert!(
        report["hit_receipts"]
            .as_array()
            .unwrap()
            .iter()
            .any(|hit| { crate::simulation::tests::support::hit_metadata(&report, hit)["packet"]["damage_effect_id"] == "ntesim.baicang.execute" })
    );

    let mut execute_after_tick = request();
    execute_after_tick.actors[0].initial_energy = 120;
    execute_after_tick.actors[0].energy_capacity = 120;
    execute_after_tick.targets[0].hp_max = 10_000;
    // The primary takes 2,400 HP. The first 240-damage tick then crosses 10%.
    execute_after_tick.targets[0].hp_current = 3_500;
    execute_after_tick.actions = vec![burst()];
    let report = run_game_scenario(&execute_after_tick, &ExecutionLimits::default()).unwrap();
    assert_eq!(report["final_target_states"][0]["hp_current"], 0);
    assert!(
        report["hit_receipts"]
            .as_array()
            .unwrap()
            .windows(2)
            .any(|hits| {
                crate::simulation::tests::support::hit_metadata(&report, &hits[0])["packet"]["damage_effect_id"] == "GE_Player_Cang_UltraSkill_Damage"
                    && crate::simulation::tests::support::hit_metadata(&report, &hits[1])["packet"]["damage_effect_id"] == "ntesim.baicang.execute"
                    && hits[0]["time_us"] == hits[1]["time_us"]
            })
    );

    let mut forged = request();
    forged.actors[0].initial_energy = 120;
    forged.actors[0].energy_capacity = 120;
    forged.actions = vec![make_action(
        0,
        0,
        "GA_Cang_UltraSkill",
        "GE_Player_Cang_Skill_Damage",
        120,
        20_000_000,
    )];
    let forged_error = run_game_scenario(&forged, &ExecutionLimits::default()).unwrap_err();
    assert!(
        forged_error.contains("unsupported action/packet relationship"),
        "{forged_error}"
    );

    let mut fatal = request();
    fatal.actors[0].initial_energy = 120;
    fatal.actors[0].energy_capacity = 120;
    fatal.actors[0].initial_hp = 1_000;
    fatal.actions = vec![burst()];
    fatal.incoming_damage_events = vec![crate::simulation::GameActorDamageEvent {
        timestamp_us: 3_500_000,
        actor_index: 0,
        delivered_damage: 1_000,
    }];
    let report = run_game_scenario(&fatal, &ExecutionLimits::default()).unwrap();
    assert_eq!(report["incoming_damage_receipts"][0]["hp_after"], 1);
    assert!(
        report["trace"]
            .as_array()
            .unwrap()
            .iter()
            .any(|event| { event["event_kind"] == "baicang_fatal_hit_intercepted" })
    );
}

#[test]
fn baicang_domain_endpoint_owner_death_cancels_the_due_tick() {
    let mut req = request();
    req.actors[0].initial_energy = 120;
    req.actors[0].energy_capacity = 120;
    req.actors[0].initial_hp = 1_000;
    req.actions = vec![make_action(
        0,
        0,
        "GA_Cang_UltraSkill",
        "GE_Player_Cang_UltraSkill2_Damage",
        120,
        0,
    )];
    req.incoming_damage_events = vec![crate::simulation::GameActorDamageEvent {
        timestamp_us: 12_000_000,
        actor_index: 0,
        delivered_damage: 1_000,
    }];
    let report = run_game_scenario(&req, &ExecutionLimits::default()).unwrap();
    let ticks = report["hit_receipts"]
        .as_array()
        .unwrap()
        .iter()
        .filter(|hit| crate::simulation::tests::support::hit_metadata(&report, hit)["packet"]["damage_effect_id"] == "GE_Player_Cang_UltraSkill_Damage")
        .collect::<Vec<_>>();
    assert_eq!(ticks.len(), 5);
    assert_eq!(ticks.last().unwrap()["time_us"], 12_854_959);
    assert_eq!(report["incoming_damage_receipts"][0]["defeated"], true);
    assert_eq!(report["final_actor_states"][0]["hp"], 0);
    assert!(report["trace"].as_array().unwrap().iter().any(|event| {
        event["time_us"] == 14_854_959 && event["event_kind"] == "hit_owner_unavailable"
    }));
}

#[test]
fn baicang_domain_delivers_periodic_damage() {
    let mut req = request();
    req.actors[0].talent_levels = None;
    req.actors[0].purchased_skill_level = 1;
    req.actors[0].initial_energy = 120;
    req.actors[0].energy_capacity = 120;
    req.actions = vec![make_action(
        0,
        0,
        "GA_Cang_UltraSkill",
        "GE_Player_Cang_UltraSkill2_Damage",
        120,
        20_000_000,
    )];
    let accepted = run_game_scenario(&req, &ExecutionLimits::default()).unwrap();
    assert_eq!(accepted["execution_completed"], true);
    assert_eq!(accepted["hits_settled"], 7);
}

#[test]
fn baicang_skill_switch_domain_ownership_and_defeated_targets() {
    let mut req = request();
    let mut ally = req.actors[0].clone();
    ally.slot = 1;
    ally.character_id = "character:1019".into();
    req.actors.push(ally);
    req.actions = vec![
        make_action(
            0,
            0,
            "GA_Cang_Skill",
            "GE_Player_Cang_Skill_Damage",
            0,
            6_000_000,
        ),
        GameActionCommand::SwitchActor {
            timestamp_us: 1_100_000,
            target_actor_index: 1,
            cooldown_us: 0,
        },
    ];
    let report = super::support::run_completed(&req);
    assert_eq!(report["hits_settled"], 1);
    assert_eq!(report["hit_receipts"][0]["actor_index"], 0);

    let mut dead_req = request();
    dead_req.targets[0].hp_current = 0;
    dead_req.actions = vec![make_action(
        0,
        0,
        "GA_Cang_Melee",
        "GE_Player_Cang_Melee1_Damage",
        0,
        0,
    )];
    let dead_report = run_game_scenario(&dead_req, &ExecutionLimits::default()).unwrap();
    assert_eq!(dead_report["hits_settled"], 0);

    let mut domain = request();
    domain.actors[0].initial_energy = 120;
    domain.actors[0].energy_capacity = 120;
    let mut ally = domain.actors[0].clone();
    ally.slot = 1;
    ally.character_id = "character:1019".into();
    domain.actors.push(ally);
    domain.actions = vec![
        make_action(
            0,
            0,
            "GA_Cang_UltraSkill",
            "GE_Player_Cang_UltraSkill2_Damage",
            120,
            0,
        ),
        GameActionCommand::SwitchActor {
            timestamp_us: 2_866_837,
            target_actor_index: 1,
            cooldown_us: 0,
        },
    ];
    let off_field = super::support::run_completed(&domain);
    let off_field_ticks = off_field["hit_receipts"]
        .as_array()
        .unwrap()
        .iter()
        .filter(|hit| crate::simulation::tests::support::hit_metadata(&off_field, hit)["packet"]["damage_effect_id"] == "GE_Player_Cang_UltraSkill_Damage")
        .collect::<Vec<_>>();
    assert_eq!(off_field_ticks.len(), 6);
    assert!(off_field_ticks.iter().all(|hit| hit["actor_index"] == 0));

    let mut target_dies = request();
    target_dies.actors[0].initial_energy = 120;
    target_dies.actors[0].energy_capacity = 120;
    target_dies.targets[0].hp_current = 2_800;
    target_dies.targets[0].hp_max = 2_800;
    target_dies.actions = vec![
        make_action(
            0,
            0,
            "GA_Cang_UltraSkill",
            "GE_Player_Cang_UltraSkill2_Damage",
            120,
            0,
        ),
        make_action(
            5_854_959,
            0,
            "GA_Cang_Skill",
            "GE_Player_Cang_Skill_Damage",
            0,
            0,
        ),
    ];
    let dead_domain_target = run_game_scenario(&target_dies, &ExecutionLimits::default()).unwrap();
    let dot_hits =
        dead_domain_target["hit_receipts"]
            .as_array()
            .unwrap()
            .iter()
            .filter(|hit| {
                crate::simulation::tests::support::hit_metadata(&dead_domain_target, hit)["packet"]
                    ["damage_effect_id"]
                    == "GE_Player_Cang_UltraSkill_Damage"
            })
            .count();
    assert_eq!(dot_hits, 1);
    assert_eq!(
        dead_domain_target["final_target_states"][0]["hp_current"],
        0
    );
}

#[test]
fn baicang_domain_recast_and_live_power_word_atk_are_sampled_at_each_tick() {
    let burst = |timestamp_us| GameActionCommand::InvokeAbility {
        timestamp_us,
        actor_index: 0,
        ability_id: "GA_Cang_UltraSkill".into(),
        damage_effect_id: "GE_Player_Cang_UltraSkill2_Damage".into(),
        array_index: 0,
        atk_rate: Ratio::one(),
        scaling_stat: crate::simulation::NativeScalingStat::Atk,
        energy_cost: 120,
        recovery_us: 0,
        cooldown_us: 20_000_000,
        hit_delay_us: 100,
    };

    let mut recast = request();
    recast.actors[0].initial_energy = 240;
    recast.actors[0].energy_capacity = 240;
    recast.actions = vec![burst(0), burst(24_000_000)];
    recast.relative_duration_us = 45_000_000;
    let report = super::support::run_completed(&recast);
    let times = report["hit_receipts"]
        .as_array()
        .unwrap()
        .iter()
        .filter(|hit| crate::simulation::tests::support::hit_metadata(&report, hit)["packet"]["damage_effect_id"] == "GE_Player_Cang_UltraSkill_Damage")
        .map(|hit| hit["time_us"].as_u64().unwrap())
        .collect::<Vec<_>>();
    assert_eq!(
        times,
        [0, 24_000_000]
            .into_iter()
            .flat_map(|start| (0..6).map(move |tick| start + 4_854_959 + tick * 2_000_000))
            .collect::<Vec<_>>(),
    );

    let mut live_atk = request();
    live_atk.actors[0].awakening = ntesim_data::AwakeningSelection::prefix(2);
    live_atk.actors[0].initial_energy = 120;
    live_atk.actors[0].energy_capacity = 120;
    live_atk.actions = vec![
        normal(0),
        normal(923_724),
        normal(1_764_001),
        burst(4_000_000),
    ];
    let report = super::support::run_completed(&live_atk);
    let ticks = report["hit_receipts"]
        .as_array()
        .unwrap()
        .iter()
        .filter(|hit| crate::simulation::tests::support::hit_metadata(&report, hit)["packet"]["damage_effect_id"] == "GE_Player_Cang_UltraSkill_Damage")
        .collect::<Vec<_>>();
    assert_eq!(ticks.len(), 6);
    // The third Normal grants one +6% ATK Word at 1930256. The cinematic pauses its World timer.
    for (index, hit) in ticks.into_iter().enumerate() {
        assert_eq!(hit["time_us"], 8_854_959 + index as u64 * 2_000_000);
        assert_eq!(
            hit["non_crit_damage"],
            if index < 3 { "252/1" } else { "240/1" }
        );
    }
}

#[test]
fn baicang_normal_chain_damage_multiplicity_loop_and_resonance() {
    for (level, awakening, coefficients) in [
        (1, 0, [475, 423, 1190, 251, 863]),
        (8, 0, [814, 725, 2039, 430, 1479]),
        (8, 3, [879, 783, 2203, 465, 1597]),
    ] {
        let mut req = request();
        req.actors[0].talent_levels = Some([level, 1, 1]);
        req.actors[0].awakening = ntesim_data::AwakeningSelection::prefix(awakening);
        req.actions = NORMAL_STARTS.map(normal).into();
        let report = super::support::run_completed(&req);
        let hits = report["hit_receipts"].as_array().unwrap();
        assert_eq!(hits.len(), 8);
        let stages = [0, 1, 2, 3, 3, 3, 4, 0];
        let word_stacks = [0, 0, 0, 1, 1, 1, 1, 1];
        let mut expected_total = ExactFraction::new(0, 1).unwrap();
        for (index, hit) in hits.iter().enumerate() {
            let stage = stages[index];
            let atk = 1200
                + if awakening == 3 {
                    60 * word_stacks[index]
                } else {
                    0
                };
            let damage = ExactFraction::new(atk * coefficients[stage], 2000).unwrap();
            assert_eq!(
                crate::simulation::tests::support::hit_metadata(&report, hit)["packet"]["damage_effect_id"],
                format!("GE_Player_Cang_Melee{}_Damage", stage + 1)
            );
            assert_eq!(hit["non_crit_damage"], json!(damage));
            expected_total = expected_total.add(damage).unwrap();
        }
        assert_eq!(formula_damage_total(&report), expected_total);
    }
}

#[test]
fn baicang_normal_chain_reset_and_noop_boundaries() {
    for boundary in 0..5 {
        let mut req = request();
        req.relative_duration_us = 4_000_000;
        let timestamp = match boundary {
            0 => 2_923_725,
            1 => 2_923_724,
            2 => 2_200_000,
            _ => 923_726,
        };
        match boundary {
            2 => req.actions.push(make_action(
                1_000_000,
                0,
                "GA_Cang_Skill",
                "GE_Player_Cang_Skill_Damage",
                0,
                0,
            )),
            3 => {
                let mut ally = req.actors[0].clone();
                ally.slot = 1;
                ally.character_id = "character:1019".into();
                req.actors.push(ally);
                req.actions.push(GameActionCommand::SwitchActor {
                    timestamp_us: 923_724,
                    target_actor_index: 1,
                    cooldown_us: 0,
                });
                req.actions.push(GameActionCommand::SwitchActor {
                    timestamp_us: 923_725,
                    target_actor_index: 0,
                    cooldown_us: 0,
                });
            }
            4 => req.actions.push(GameActionCommand::SwitchActor {
                timestamp_us: 923_724,
                target_actor_index: 0,
                cooldown_us: 0,
            }),
            _ => {}
        }
        req.actions.push(make_action(
            timestamp,
            0,
            "GA_Cang_Melee",
            "GE_Player_Cang_Melee1_Damage",
            0,
            0,
        ));
        let report = run_completed(&req);
        let expected = if boundary == 1 || boundary == 4 {
            "GE_Player_Cang_Melee2_Damage"
        } else {
            "GE_Player_Cang_Melee1_Damage"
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
fn baicang_fourth_normal_settles_all_three_packets_at_purchased_talent() {
    let mut req = request();
    req.actors[0].talent_levels = None;
    req.actors[0].purchased_skill_level = 1;
    req.actions = NORMAL_STARTS[..4].iter().copied().map(normal).collect();
    req.relative_duration_us = 3_692_013;
    let pending = super::support::run_completed(&req);
    assert_eq!(pending["hits_settled"], 5);
    req.relative_duration_us += 1;
    let settled = super::support::run_completed(&req);
    assert_eq!(settled["hits_settled"], 6);
    assert_eq!(settled["hit_receipts"][5]["time_us"], 3_692_014);
}

mod continuation;
mod multi_target;
mod phase2;

#[test]
fn revived_baicang_starts_a_distinct_domain_before_the_previous_tick() {
    use crate::simulation::tests::support::switch;
    let mut req = crate::dsl::compiler::compile_scenario(
        "options duration=12 crit=fixed;
        baicang char lvl=80/80 awakening=0 talent=1,1,1 qte=1 start_hp=1000 start_energy=120;
        iroi char lvl=80/80 awakening=0 talent=1,1,1 qte=1 start_energy=100 start_moon=100;
        target hp=100000000 def=0 resist%=0;
        incoming baicang at=500ms damage=1000; incoming baicang at=510ms damage=1;
        active baicang;",
        Default::default(),
    )
    .unwrap()
    .request;
    // A native request can recast before the old field's next scheduled tick.
    let cast = |t| {
        make_action(
            t,
            0,
            "GA_Cang_UltraSkill",
            "GE_Player_Cang_UltraSkill2_Damage",
            0,
            0,
        )
    };
    req.actions = vec![
        cast(0),
        switch(3_000_000, 1),
        make_action(
            3_500_000,
            1,
            "GA_Oneiroi_UltraSkill",
            "GE_Player_Oneiroi_UltraSkill_Damage",
            0,
            0,
        ),
        switch(8_000_000, 0),
        cast(8_100_000),
    ];
    let report =
        crate::simulation::run_game_scenario_report(&req, &ExecutionLimits::default()).unwrap();
    assert!(report.execution_completed, "{:?}", report.halt_diagnostic);
    assert!(report.incoming_damage_receipts[1].defeated);
    let ticks = report
        .hit_receipts
        .iter()
        .filter(|hit| {
            report.hit_metadata(hit).unwrap().packet.damage_effect_id
                == "GE_Player_Cang_UltraSkill_Damage"
        })
        .map(|hit| (hit.time_us, hit.command_index))
        .collect::<Vec<_>>();
    assert_eq!(ticks.first(), Some(&(12_954_959, Some(4))));
    assert!(ticks.iter().all(|(_, command)| *command == Some(4)));
}
