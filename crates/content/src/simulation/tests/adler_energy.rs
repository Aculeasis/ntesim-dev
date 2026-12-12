use super::adler_actions::{def_action, request as fixture};
use super::*;
use crate::simulation::tests::support::make_action;
use serde_json::json;

fn burst() -> GameActionCommand {
    make_action(
        0,
        0,
        "GA_Adler_UltraSkill",
        "GE_Player_Adler_UltraSkill_Damage",
        120,
        0,
    )
}

fn request() -> GameScenarioRequest {
    let mut req = fixture();
    req.actors[0].energy_capacity = 120;
    req.actors[0].initial_energy = 120;
    req
}

#[test]
fn adler_a5_burst_refunds_flat_energy_once_to_its_living_captured_owner() {
    for (awakening, expected_energy) in [(4, 0), (5, 20), (6, 20)] {
        let mut req = request();
        req.actors[0].awakening = ntesim_data::AwakeningSelection::prefix(awakening);
        req.actions = vec![burst()];
        let report = run_game_scenario(&req, &ExecutionLimits::default()).unwrap();
        assert_eq!(report["final_actor_states"][0]["energy"], expected_energy);
        assert_eq!(report["final_actor_states"][0]["spent_energy"], 120);
        let refunds = report["trace"]
            .as_array()
            .unwrap()
            .iter()
            .filter(|event| event["energy_change"]["source"] == "adler_a5")
            .collect::<Vec<_>>();
        assert_eq!(refunds.len(), usize::from(awakening >= 5));
        if let Some(refund) = refunds.first() {
            assert_eq!(refund["energy_change"]["gross"], 20);
            assert_eq!(refund["energy_change"]["source_actor_index"], 0);
            assert_eq!(refund["energy_change"]["recipient_actor_index"], 0);
        }
    }

    let mut carried = request();
    carried.actors[0].awakening = ntesim_data::AwakeningSelection::prefix(5);
    carried.actors[0].initial_energy = 115;
    carried.actors[0].gear_procs = vec![crate::simulation::GearProcConfig::ChargeEfficiency {
        multiplier: Ratio {
            numerator: 7,
            denominator: 5,
        },
    }];
    let skill = def_action(
        0,
        "GA_Adler_Skill",
        "GE_Player_Adler_Skill2_Damage",
        Ratio::one(),
    );
    let mut second_burst = burst();
    second_burst.set_timestamp_us(900_000);
    carried.actions = vec![skill, second_burst];
    let carried = run_game_scenario(&carried, &ExecutionLimits::default()).unwrap();
    assert_eq!(carried["final_actor_states"][0]["energy"], 20);
    assert_eq!(
        carried["final_actor_states"][0]["charge_remainder"],
        json!("3/5")
    );
    let refunds = carried["trace"]
        .as_array()
        .unwrap()
        .iter()
        .filter(|event| event["energy_change"]["source"] == "adler_a5")
        .collect::<Vec<_>>();
    assert_eq!(refunds.len(), 1);
    assert_eq!(refunds[0]["energy_change"]["gross"], 20);
}

#[test]
fn adler_a5_refund_requires_admission_and_a_living_captured_owner() {
    let mut multi = request();
    multi.actors[0].awakening = ntesim_data::AwakeningSelection::prefix(5);
    let mut second_target = multi.targets[0].clone();
    second_target.target_index = 1;
    multi.targets.push(second_target);
    multi.actions = vec![burst()];
    let multi = run_game_scenario(&multi, &ExecutionLimits::default()).unwrap();
    assert_eq!(
        multi["trace"]
            .as_array()
            .unwrap()
            .iter()
            .filter(|event| event["energy_change"]["source"] == "adler_a5")
            .count(),
        1
    );

    let mut failed = request();
    failed.actors[0].awakening = ntesim_data::AwakeningSelection::prefix(5);
    failed.actors[0].initial_energy = 119;
    failed.actions = vec![burst()];
    let failed = run_game_scenario(&failed, &ExecutionLimits::default()).unwrap();
    assert_eq!(
        failed["trace"]
            .as_array()
            .unwrap()
            .iter()
            .filter(|event| { event["energy_change"]["source"] == "adler_a5" })
            .count(),
        0
    );

    let mut switched = request();
    switched.actors[0].awakening = ntesim_data::AwakeningSelection::prefix(5);
    let mut ally = switched.actors[0].clone();
    ally.slot = 1;
    ally.character_id = "character:1019".into();
    switched.actors.push(ally);
    switched.actions = vec![
        burst(),
        GameActionCommand::SwitchActor {
            timestamp_us: 3_034_063,
            target_actor_index: 1,
            cooldown_us: 0,
        },
    ];
    let switched = super::support::run_completed(&switched);
    let refund = switched["trace"]
        .as_array()
        .unwrap()
        .iter()
        .find(|event| event["energy_change"]["source"] == "adler_a5")
        .unwrap();
    assert_eq!(refund["time_us"], 2_343_074);
    assert_eq!(switched["final_buff_state"]["active_actor_index"], 1);
    assert_eq!(refund["energy_change"]["recipient_actor_index"], 0);
    assert_eq!(switched["final_actor_states"][1]["granted_energy"], 0);

    let mut defeated = request();
    defeated.actors[0].awakening = ntesim_data::AwakeningSelection::prefix(5);
    defeated.actions = vec![burst()];
    defeated.incoming_damage_events = vec![crate::simulation::GameActorDamageEvent {
        timestamp_us: 0,
        actor_index: 0,
        delivered_damage: defeated.actors[0].initial_hp,
    }];
    let defeated = run_game_scenario(&defeated, &ExecutionLimits::default()).unwrap();
    assert_eq!(defeated["final_actor_states"][0]["hp"], 0);
    assert_eq!(defeated["final_actor_states"][0]["energy"], 0);
    assert_eq!(
        defeated["trace"]
            .as_array()
            .unwrap()
            .iter()
            .filter(|event| { event["energy_change"]["source"] == "adler_a5" })
            .count(),
        0
    );
}
