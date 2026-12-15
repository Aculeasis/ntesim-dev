use super::*;

#[test]
fn sakiri_direct_air_packet_preserves_rates_chain_and_energy_boundary() {
    let rates = [500, 540, 583, 630, 680, 735, 793, 857, 925];
    for (level, rate) in (1_u32..=9).zip(rates) {
        let mut req = request();
        req.actors[0].talent_levels = Some([level, 1, 1]);
        req.actors[0].initial_energy = 0;
        req.actions = vec![make_action(
            0,
            0,
            "GA_Sagiri_Melee",
            "GE_Player_Sagiri_AirAttack1_Damage",
            0,
            0,
        )];
        let report = run_game_scenario(&req, &ExecutionLimits::default()).unwrap();
        let expected = if rate % 2 == 0 {
            json!(format!("{}/{}", rate / 2, 1))
        } else {
            json!(format!("{}/{}", rate, 2))
        };
        assert_eq!(
            report["execution_completed"], true,
            "{} {}",
            report["halt_diagnostic"], report["rejected_action"]
        );
        assert_eq!(report["hits_settled"], 1);
        assert_eq!(
            crate::simulation::tests::support::json_hit_at(&report, 0)["action"]["ability_id"],
            "GA_Sagiri_Melee"
        );
        assert_eq!(
            crate::simulation::tests::support::json_hit_at(&report, 0)["packet"]["damage_effect_id"],
            "GE_Player_Sagiri_AirAttack1_Damage"
        );
        assert_eq!(report["hit_receipts"][0]["non_crit_damage"], expected);
        assert_eq!(
            super::support::hit_metadata(&report, &report["hit_receipts"][0])["packet"]["native_damage_source_category"],
            "EExecutionDamageSourceCategory::DAMAGE_SOURCE_CATEGORY_X"
        );
        assert_eq!(report["final_actor_states"][0]["energy"], 2);
        assert_eq!(
            report["final_actor_states"][0]["charge_remainder"],
            json!("1/2")
        );
    }

    let mut chain = request();
    chain.actors[0].initial_energy = 0;
    chain.actions = vec![
        make_action(
            0,
            0,
            "GA_Sagiri_Melee",
            "GE_Player_Sagiri_Melee1_Damage",
            0,
            0,
        ),
        make_action(
            300_000,
            0,
            "GA_Sagiri_Melee",
            "GE_Player_Sagiri_AirAttack1_Damage",
            0,
            0,
        ),
        make_action(
            600_000,
            0,
            "GA_Sagiri_Melee",
            "GE_Player_Sagiri_Melee1_Damage",
            0,
            0,
        ),
    ];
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
            "GE_Player_Sagiri_Melee1_Damage",
            "GE_Player_Sagiri_AirAttack1_Damage",
            "GE_Player_Sagiri_Melee2_Damage",
            "GE_Player_Sagiri_Melee3_Damage"
        ]
    );
}

#[test]
fn sakiri_direct_packet_input_requires_exact_strict_acceptance() {
    let mut req = request();
    req.actors[0].talent_levels = None;
    req.actions = vec![make_action(
        0,
        0,
        "GA_Sagiri_Melee",
        "GE_Player_Sagiri_AirAttack1_Damage",
        0,
        0,
    )];
    let report = run_completed(&req);
    assert_eq!(report["hits_settled"], 1);
}

#[test]
fn sakiri_held_skill_continues_after_switch_and_cancels_on_source_death() {
    let mut req = request();
    let mut teammate = req.actors[0].clone();
    teammate.slot = 1;
    teammate.character_id = "character:1039".into(); // Fadia (unbound Support)
    teammate.weapon_id.clear();
    teammate.gear_procs.clear();
    req.actors.push(teammate);

    // Sakiri (actor 0) starts at t=0 and casts Skill (GA_Sagiri_Skill).
    // Devour Whole: hit 1 (Skill1) at 150_000us, hit 2 (Skill2) at 450_000us.
    // Recovery window is 650_000us, cooldown 12_000_000us.
    // At t=650_000us, Sakiri switches to teammate (actor 1).
    req.actions = vec![
        make_action(
            0,
            0,
            "GA_Sagiri_Skill",
            "GE_Player_Sagiri_Skill1_Damage",
            0,
            12_000_000,
        ),
        GameActionCommand::SwitchActor {
            timestamp_us: 650_000,
            target_actor_index: 1,
            cooldown_us: 0,
        },
    ];
    req.relative_duration_us = 2_000_000;

    let report = run_completed(&req);
    assert_eq!(report["hits_settled"], 2);

    let hits = report["hit_receipts"].as_array().unwrap();
    assert_eq!(hits[0]["actor_index"], 0);
    assert_eq!(
        crate::simulation::tests::support::hit_metadata(&report, &hits[0])["packet"]["damage_effect_id"],
        "GE_Player_Sagiri_Skill1_Damage"
    );
    assert_eq!(hits[1]["actor_index"], 0);
    assert_eq!(
        crate::simulation::tests::support::hit_metadata(&report, &hits[1])["packet"]["damage_effect_id"],
        "GE_Player_Sagiri_Skill2_Damage"
    );
    assert_eq!(report["final_buff_state"]["active_actor_index"], 1);

    // Death scenario: Sakiri takes fatal damage before child packet delivery.
    let mut death_req = req.clone();
    death_req.incoming_damage_events = vec![GameActorDamageEvent {
        timestamp_us: 0,
        actor_index: 0,
        delivered_damage: 2 * death_req.actors[0].initial_hp,
    }];

    let death_report = run_game_scenario(&death_req, &ExecutionLimits::default()).unwrap();
    assert_eq!(death_report["execution_completed"], true);
    assert_eq!(death_report["final_actor_states"][0]["hp"], 0);
    assert!(
        death_report["trace"]
            .as_array()
            .unwrap()
            .iter()
            .any(|e| e["event_kind"] == "hit_owner_unavailable")
    );
}

#[test]
fn sakiri_riposte_from_critical_dodge_consumed_once_and_grants_energy() {
    let source = r#"
options iteration=1 duration=8 crit=fixed stamina_capacity=60 initial_stamina=60 stamina_use_efficiency%=1 stamina_recovery_rate=0;
sakiri char lvl=80/80 awakening=0 talent=1,1,1 qte=1 start_energy=0;
target hp=100000000 def=0 resist%=0;
active sakiri;

sakiri dash[critical=true]; wait(0.4); sakiri attack;
wait(0.8); sakiri attack;
"#;
    let req = crate::dsl::compiler::compile_scenario(source, Default::default())
        .unwrap()
        .request;
    let report = run_game_scenario(&req, &ExecutionLimits::default()).unwrap();
    assert_eq!(
        report["execution_completed"], true,
        "{}",
        report["halt_diagnostic"]
    );

    let hits: Vec<_> = report["hit_receipts"]
        .as_array()
        .unwrap()
        .iter()
        .filter(|h| crate::simulation::tests::support::hit_metadata(&report, h)["packet"]["damage_effect_id"] == "GE_Player_Sagiri_PerfectEvadeAttack_Damage")
        .collect();
    assert_eq!(hits.len(), 1);
    let riposte_meta = super::support::hit_metadata(&report, hits[0]);
    assert_eq!(riposte_meta["action"]["input_role"], "critical_riposte");
    assert_eq!(
        riposte_meta["packet"]["native_ga_name"],
        "GA_Sagiri_ExtremEvadeAtk"
    );
    assert_eq!(
        riposte_meta["packet"]["native_damage_source_category"],
        "EExecutionDamageSourceCategory::DAMAGE_SOURCE_CATEGORY_Z"
    );

    let melee1_hits: Vec<_> = report["hit_receipts"]
        .as_array()
        .unwrap()
        .iter()
        .filter(|h| crate::simulation::tests::support::hit_metadata(&report, h)["packet"]["damage_effect_id"] == "GE_Player_Sagiri_Melee1_Damage")
        .collect();
    assert_eq!(melee1_hits.len(), 1);

    let riposte_grants: Vec<_> = report["trace"]
        .as_array()
        .unwrap()
        .iter()
        .filter(|event| event["event_kind"] == "sakiri_riposte_energy_grant")
        .collect();
    assert_eq!(riposte_grants.len(), 1);
    assert_eq!(
        riposte_grants[0]["energy_change"]["hit_basis"]["base"],
        json!("27/5")
    );
}

#[test]
fn sakiri_air_skill_eating_delivers_three_packets_and_fans_out() {
    let mut req = request();
    let mut target2 = req.targets[0].clone();
    target2.target_index = 1;
    req.targets.push(target2);

    req.actions = vec![make_action(
        0,
        0,
        "GA_Sagiri_Skill",
        "GE_Player_Sagiri_Skill3_Damage",
        0,
        6_000_000,
    )];
    req.relative_duration_us = 2_000_000;

    let report = run_completed(&req);
    assert_eq!(report["hits_settled"], 6);

    let hits = report["hit_receipts"].as_array().unwrap();
    let s3 = hits
        .iter()
        .filter(|h| crate::simulation::tests::support::hit_metadata(&report, h)["packet"]["damage_effect_id"] == "GE_Player_Sagiri_Skill3_Damage")
        .count();
    let s4 = hits
        .iter()
        .filter(|h| crate::simulation::tests::support::hit_metadata(&report, h)["packet"]["damage_effect_id"] == "GE_Player_Sagiri_Skill4_Damage")
        .count();
    let s5 = hits
        .iter()
        .filter(|h| crate::simulation::tests::support::hit_metadata(&report, h)["packet"]["damage_effect_id"] == "GE_Player_Sagiri_Skill5_Damage")
        .count();
    assert_eq!(s3, 2);
    assert_eq!(s4, 2);
    assert_eq!(s5, 2);
}

#[test]
fn sakiri_a5_reset_triggers_from_air_skill_swallow() {
    let limits = ExecutionLimits::default();
    let mut req = request();
    req.actors[0].awakening = ntesim_data::AwakeningSelection::prefix(5);
    req.actors[0].initial_energy = 0;
    req.actors[0].energy_capacity = 100;
    req.targets[0].airborne_until_us = 2_500_000;
    req.targets[0].control_immune = false;

    req.actions = vec![
        make_action(
            0,
            0,
            "GA_Sagiri_UltraSkill",
            "GE_Player_Sagiri_UltraSkill1_Damage",
            0,
            20_000_000,
        ),
        make_action(
            1_000_000,
            0,
            "GA_Sagiri_Skill",
            "GE_Player_Sagiri_Skill3_Damage",
            0,
            6_000_000,
        ),
    ];
    req.relative_duration_us = 3_000_000;

    let report = run_game_scenario(&req, &limits).unwrap();
    assert_eq!(
        report["execution_completed"], true,
        "{} {}",
        report["halt_diagnostic"], report["rejected_action"]
    );

    let a5_events: Vec<_> = report["trace"]
        .as_array()
        .unwrap()
        .iter()
        .filter(|e| e["event_kind"] == "sakiri_a5_reset")
        .collect();
    assert_eq!(a5_events.len(), 1);
    assert_eq!(report["final_actor_states"][0]["energy"], 100);

    // Multi-target airborne Skill must only trigger A5 reset once per Skill cast.
    let mut multi = req;
    let mut target2 = multi.targets[0].clone();
    target2.target_index = 1;
    multi.targets.push(target2);
    let multi_report = run_game_scenario(&multi, &limits).unwrap();
    assert_eq!(multi_report["execution_completed"], true);
    let multi_a5: Vec<_> = multi_report["trace"]
        .as_array()
        .unwrap()
        .iter()
        .filter(|e| e["event_kind"] == "sakiri_a5_reset")
        .collect();
    assert_eq!(multi_a5.len(), 1);
}

#[test]
fn sakiri_plunge_damage_and_multi_target_scope() {
    let mut req = request();
    let mut target2 = req.targets[0].clone();
    target2.target_index = 1;
    req.targets.push(target2);

    req.actions = vec![make_action(
        0,
        0,
        "GA_Sagiri_Melee",
        "GE_Player_Sagiri_AirAttack1_Damage",
        0,
        0,
    )];
    let report = run_completed(&req);
    assert_eq!(report["hits_settled"], 2);

    let hits = report["hit_receipts"].as_array().unwrap();
    assert_eq!(
        crate::simulation::tests::support::hit_metadata(&report, &hits[0])["packet"]["damage_effect_id"],
        "GE_Player_Sagiri_AirAttack1_Damage"
    );
    assert_eq!(hits[0]["target_index"], 0);
    assert_eq!(
        crate::simulation::tests::support::hit_metadata(&report, &hits[1])["packet"]["damage_effect_id"],
        "GE_Player_Sagiri_AirAttack1_Damage"
    );
    assert_eq!(hits[1]["target_index"], 1);
}
