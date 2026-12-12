use super::edgar_actions::{request, set_a5_vitals};
use super::edgar_full::burst;
use super::*;
use crate::simulation::tests::support::make_action;
use crate::simulation::tests::support::run_completed as run;
use serde_json::{Value, json};

const FIELD_DEF: &str = "edgar.a6_wake_team_def";

fn awakened_edgar() -> GameScenarioRequest {
    let mut req = request();
    req.actors[0].awakening = ntesim_data::AwakeningSelection::prefix(6);
    set_a5_vitals(&mut req.actors[0], 13_000);
    req
}

fn switch_to(timestamp_us: u64, target_actor_index: usize) -> GameActionCommand {
    GameActionCommand::SwitchActor {
        timestamp_us,
        target_actor_index,
        cooldown_us: 0,
    }
}

fn field_buffs(report: &Value) -> Vec<Value> {
    super::support::final_buffs(report)
        .into_iter()
        .filter(|buff| buff["id"] == FIELD_DEF)
        .collect()
}

#[test]
fn edgar_a6_def_window_runs_native_adler_skill_and_burst_damage() {
    let mut req = awakened_edgar();
    req.action_timing = crate::simulation::GameActionTiming::Source;
    let mut adler = req.actors[0].clone();
    adler.slot = 1;
    adler.character_id = "character:1033".into();
    adler.awakening = Default::default();
    adler.initial_energy = 120;
    adler.energy_capacity = 120;
    adler.static_stats.base_def = Some(1000);
    adler.static_stats.def = 1240;
    adler.static_stats.def_percent = Ratio {
        numerator: 1,
        denominator: 5,
    };
    adler.static_stats.def_flat = Ratio {
        numerator: 40,
        denominator: 1,
    };
    adler.static_stats.atk = Ratio {
        numerator: 700,
        denominator: 1,
    };
    req.actors.push(adler);
    req.targets[0].defense = 0;
    req.targets[0].resistance = Ratio::zero();
    req.relative_duration_us = 20_000_000;
    req.actions = vec![
        burst(0),
        switch_to(3_402_224, 1),
        make_action(
            3_500_000,
            1,
            "GA_Adler_Skill",
            "GE_Player_Adler_Skill2_Damage",
            0,
            0,
        ),
        make_action(
            15_000_000,
            1,
            "GA_Adler_UltraSkill",
            "GE_Player_Adler_UltraSkill_Damage",
            120,
            20_000_000,
        ),
    ];

    let mut active = req.clone();
    active.actions.truncate(1);
    active.relative_duration_us = 1_500_000;
    let snapshot = run(&active);
    let buffs = field_buffs(&snapshot);
    assert_eq!(buffs.len(), 1);
    assert_eq!(buffs[0]["owner_actor"], 0);
    assert_eq!(buffs[0]["recipient"], json!({"type": "team_all"}));
    assert_eq!(buffs[0]["stacking_scope"], "per_source");
    assert_eq!(buffs[0]["source_lifetime"], "while_alive");
    assert_eq!(buffs[0]["duration"]["expires_at_us"], 10_000_000);
    assert_eq!(buffs[0]["stat_modifiers"]["def_percent"], "3/20");

    for (edgar_defeated, skill_damage) in [(false, "1113/1"), (true, "1008/1")] {
        let mut scenario = req.clone();
        if edgar_defeated {
            scenario.incoming_damage_events = vec![GameActorDamageEvent {
                // World time projects this after the switch, before Adler's first contact.
                timestamp_us: 150_000,
                actor_index: 0,
                delivered_damage: 20_000,
            }];
        }
        let report = run(&scenario);
        assert_eq!(report["final_actor_states"][0]["hp"] == 0, edgar_defeated);
        let hits = report["hit_receipts"].as_array().unwrap();
        let first = hits
            .iter()
            .find(|hit| crate::simulation::tests::support::hit_metadata(&report, hit)["action"]["ability_id"] == "GA_Adler_Skill")
            .unwrap();
        assert_eq!(first["time_us"], 3_584_078);
        // 1440 live DEF before Edgar's +150, with the .7 Skill coefficient and no mitigation.
        assert_eq!(first["non_crit_damage"], skill_damage);
        let burst = hits
            .iter()
            .find(|hit| crate::simulation::tests::support::hit_metadata(&report, hit)["action"]["ability_id"] == "GA_Adler_UltraSkill")
            .unwrap();
        assert_eq!(burst["non_crit_damage"], "1440/1");
        assert!(field_buffs(&report).is_empty());
    }
}

#[test]
fn edgar_a6_def_recast_replaces_its_source_and_failed_admission_grants_none() {
    let mut recast = awakened_edgar();
    recast.actors[0].initial_energy = 200;
    recast.actors[0].energy_capacity = 200;
    recast.relative_duration_us = 21_000_000;
    recast.actions = vec![burst(0), burst(23_402_224)];
    let report = run(&recast);
    let buffs = field_buffs(&report);
    assert_eq!(buffs.len(), 1);
    assert_eq!(buffs[0]["owner_actor"], 0);
    assert_eq!(buffs[0]["duration"]["expires_at_us"], 30_000_000);
    assert_eq!(report["final_actor_states"][0]["spent_energy"], 200);

    let mut multiple = awakened_edgar();
    let mut second = multiple.actors[0].clone();
    second.slot = 1;
    multiple.actors.push(second);
    multiple.relative_duration_us = 5_000_000;
    multiple.actions = vec![
        burst(0),
        switch_to(3_402_224, 1),
        make_action(
            4_000_000,
            1,
            "GA_Edgar_UltraSkill",
            "GE_Player_Edgar_UltraSkill_Damage",
            100,
            20_000_000,
        ),
    ];
    let report = run(&multiple);
    let mut owners: Vec<_> = field_buffs(&report)
        .iter()
        .map(|buff| {
            assert_eq!(buff["stacks"], 1);
            buff["owner_actor"].as_u64().unwrap()
        })
        .collect();
    owners.sort_unstable();
    assert_eq!(owners, [0, 1]);

    let mut failed = awakened_edgar();
    failed.actors[0].initial_energy = 0;
    failed.actions = vec![burst(0)];
    let report = run_game_scenario(&failed, &ExecutionLimits::default()).unwrap();
    assert_eq!(report["execution_completed"], false);
    assert!(field_buffs(&report).is_empty());
}
