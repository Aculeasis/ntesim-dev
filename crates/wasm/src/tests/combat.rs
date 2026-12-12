use super::*;

#[test]
fn wide_resource_transport_preserves_native_decimal_components_in_json_and_binary() {
    let source = "options duration=150 crit=fixed;
        chiz char lvl=80/80 awakening=2 talent=8,8,8 qte=8 start_energy=0;
        chiz add weapon=fork_mamen refine=1 fons=0;
        target hp=100000000 def=1080 resist%=0; active chiz; chiz attack;";
    let input = serde_json::to_vec(&serde_json::json!({
        "action": "inspect_script", "payload": {"source": source}
    }))
    .unwrap();
    let inspected = dispatch_invoke(&input).unwrap().data;
    let native_inspection = ntesim_content::dsl::inspection::inspect_response(
        &ntesim_content::dsl::inspection::InspectionRequest {
            source: source.into(),
        },
    );
    assert_eq!(inspected, serde_json::to_value(native_inspection).unwrap());
    assert_eq!(inspected["party"]["actors"][0]["weapon"]["fons"], 0);
    let request = ntesim_content::dsl::compiler::compile_scenario(source, Default::default())
        .unwrap()
        .request;
    let native = ntesim_content::simulation::run_game_scenario(
        &request,
        &ntesim_core::execution::ExecutionLimits::default(),
    )
    .unwrap();
    let grain = &native["final_actor_states"][0]["fractional_resources"]["chiz.grain"];
    let granted = grain["granted"].as_str().unwrap();
    let (gn, gd) = granted.split_once('/').unwrap();
    assert!(!gn.is_empty() && gn.bytes().all(|b| b.is_ascii_digit()));
    assert!(!gd.is_empty() && gd.bytes().all(|b| b.is_ascii_digit()));
    assert_game_transport(&request, &native);
}

#[test]
fn combat_resource_deposits_preserve_decimal_components_in_json_and_binary() {
    let mut request = ntesim_content::dsl::compiler::compile_scenario(
        "options duration=3; chiz char lvl=80/80 awakening=5 talent=8,8,8 qte=8;
         chiz add weapon=fork_mamen refine=1 fons=0;
         target hp=100000000 def=1080 resist%=0; active chiz;",
        Default::default(),
    )
    .unwrap()
    .request;
    for (timestamp_us, leaving) in [(1_000_000, true), (2_000_000, false)] {
        request
            .combat_transition_events
            .push(simulation::GameActorCombatTransitionEvent {
                timestamp_us,
                actor_index: 0,
                leaving,
            });
    }
    let native = simulation::run_game_scenario(&request, &ExecutionLimits::default()).unwrap();
    assert_eq!(native["execution_completed"], true);
    let deposit = &native["combat_transition_receipts"][1]["resource_deposits"]["chiz.grain"];
    for component in ["input", "repaid", "credited", "overflow"] {
        let fraction = deposit[component].as_str().unwrap();
        let (n, d) = fraction.split_once('/').unwrap();
        assert!(!n.is_empty() && n.bytes().all(|b| b.is_ascii_digit()));
        assert!(!d.is_empty() && d.bytes().all(|b| b.is_ascii_digit()));
    }
    assert_game_transport(&request, &native);
}

fn assert_game_transport(request: &GameScenarioRequest, native: &Value) {
    let input = serde_json::to_vec(request).unwrap();
    let json = dispatch_transport("simulate_game", &input, true).unwrap();
    let binary = dispatch_transport("simulate_game", &input, false).unwrap();
    assert_eq!(&serde_json::from_slice::<Value>(&json).unwrap(), native);
    use std::io::Write;
    use std::process::{Command, Stdio};
    let decoder = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("js/wire.js");
    let mut child=Command::new("node").args(["-e",r#"
const assert=require('node:assert/strict');
const {parseLosslessJson}=require(require('node:path').join(require('node:path').dirname(process.argv[1]),'lossless-json.js'));
const {decodeWire}=require(process.argv[1]);
const {native,json,binary}=parseLosslessJson(require('node:fs').readFileSync(0,'utf8'));
assert.deepEqual(parseLosslessJson(Buffer.from(json).toString('utf8')),native);
assert.deepEqual(decodeWire(Uint8Array.from(binary)),native);
"#]).arg(decoder).stdin(Stdio::piped()).stderr(Stdio::piped()).spawn().unwrap();
    child
        .stdin
        .take()
        .unwrap()
        .write_all(
            &serde_json::to_vec(&serde_json::json!({"native":native,"json":json,"binary":binary}))
                .unwrap(),
        )
        .unwrap();
    let output = child.wait_with_output().unwrap();
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
}

#[test]
fn hathor_power_energy_and_pool_receipts_preserve_json_and_binary_transport() {
    let source = "options duration=3; hathor char lvl=80/80 awakening=0 talent=8,8,8 qte=8 start_energy=0; hathor add weapon=fork_wushoutieyu refine=1; hathor add cartridge=streetboxer count=4; target hp=1000000 def=0 resist%=0; active hathor; hathor skill;";
    let request = ntesim_content::dsl::compiler::compile_scenario(source, Default::default())
        .unwrap()
        .request;
    let report = simulation::run_game_scenario(&request, &ExecutionLimits::default()).unwrap();
    assert_eq!(report["execution_completed"], true);
    assert!(
        report["trace"]
            .as_array()
            .unwrap()
            .iter()
            .any(|event| event["energy_change"]["source"] == "hathor_power")
    );
    assert_game_transport(&request, &report);
}

#[test]
fn hathor_gaze_dummy_observations_preserve_native_json_binary_and_replay() {
    let source = "options duration=12; hathor char lvl=80/80 awakening=0 talent=8,8,8 qte=8 start_energy=0; hathor add weapon=fork_wushoutieyu refine=1; target hp=1000000 def=0 resist%=0; active hathor; hathor skill;";
    let mut req = ntesim_content::dsl::compiler::compile_scenario(source, Default::default())
        .unwrap()
        .request;
    req.dummy_combat_events = vec![
        simulation::GameDummyCombatEvent::Proximity {
            timestamp_us: 0,
            target_index: 0,
            in_proximity: true,
        },
        simulation::GameDummyCombatEvent::AttackStart {
            timestamp_us: 9_000_000,
            target_index: 0,
            actor_index: 0,
        },
    ];
    let report = simulation::run_game_scenario(&req, &ExecutionLimits::default()).unwrap();
    assert_eq!(report["execution_completed"], true);
    assert_eq!(
        report["final_actor_states"][0]["resources"]["hathor.express_delivery_power"]["current"],
        3
    );
    assert_game_transport(&req, &report);
}

#[test]
fn hathor_held_and_dummy_incoming_provenance_preserve_json_binary_transport() {
    let source = "options duration=8; hathor char lvl=80/80 awakening=0 talent=8,8,8 qte=8 start_energy=0; hathor add weapon=fork_wushoutieyu refine=1; target hp=1000000 def=0 resist%=0; active hathor; hathor skill;";
    let mut req = ntesim_content::dsl::compiler::compile_scenario(source, Default::default())
        .unwrap()
        .request;
    req.hold_inputs.insert(
        0,
        simulation::GameHoldInput {
            duration_us: 5_000_000,
            moving: false,
            reserved_stocks: None,
        },
    );
    req.incoming_damage_events = vec![simulation::GameActorDamageEvent {
        timestamp_us: 5_500_000,
        actor_index: 0,
        delivered_damage: 1,
    }];
    req.incoming_dummy_sources.insert(0, 0);
    req.dummy_combat_events = vec![simulation::GameDummyCombatEvent::AttackStart {
        timestamp_us: 5_500_000,
        target_index: 0,
        actor_index: 0,
    }];
    let report = simulation::run_game_scenario(&req, &ExecutionLimits::default()).unwrap();
    assert_eq!(report["execution_completed"], true);
    assert_eq!(report["hits_settled"], 27);
    assert_eq!(
        report["final_actor_states"][0]["resources"]["hathor.express_delivery_power"]["current"],
        3
    );
    assert_game_transport(&req, &report);
}

#[test]
fn incoming_defense_basis_and_sampled_exact_def_preserve_json_binary_transport() {
    let source = "options duration=2; mint char lvl=80/80 awakening=0 talent=1,1,1 qte=1; target hp=1000000 def=0 resist%=0; incoming mint at=1 damage=1000; active mint; wait(2);";
    let mut req = ntesim_content::dsl::compiler::compile_scenario(source, Default::default())
        .unwrap()
        .request;
    req.actors[0].static_stats.base_def = Some(1000);
    req.actors[0].static_stats.def = 1000;
    req.actors[0].static_stats.def_percent = ntesim_core::formula::Ratio::zero();
    req.actors[0].static_stats.def_flat = ntesim_core::formula::Ratio::zero();
    req.targets[0].level = 80;
    req.incoming_dummy_sources.insert(0, 0);
    req.incoming_damage_basis
        .insert(0, simulation::GameIncomingDamageBasis::BeforeDefense);
    let report = simulation::run_game_scenario(&req, &ExecutionLimits::default()).unwrap();
    assert_eq!(report["execution_completed"], true);
    // Mint has 1200 DEF on field. Round 1000 * 1080 / (1080 + 1200).
    assert_eq!(
        report["incoming_damage_receipts"][0]["delivered_damage"],
        474
    );
    assert_eq!(
        report["incoming_damage_receipts"][0]["defense_mitigation"]["recipient_defense"],
        serde_json::json!("1200/1")
    );
    assert_game_transport(&req, &report);
}

#[test]
fn hathor_burst_snapshot_and_expiry_preserve_json_binary_transport() {
    let source = "options duration=12; hathor char lvl=80/80 awakening=0 talent=8,8,8 qte=8 start_energy=100; hathor add weapon=fork_wushoutieyu refine=1; target hp=1000000 def=0 resist%=0; active hathor; hathor burst;";
    let req = ntesim_content::dsl::compiler::compile_scenario(source, Default::default())
        .unwrap()
        .request;
    let report = simulation::run_game_scenario(&req, &ExecutionLimits::default()).unwrap();
    assert_eq!(report["execution_completed"], true);
    assert_eq!(report["hits_settled"], 3);
    assert_eq!(report["final_actor_states"][0]["spent_energy"], 100);
    assert_game_transport(&req, &report);
}

#[test]
fn hathor_paid_cyclone_and_restored_cooldown_preserve_json_binary_transport() {
    use ntesim_content::simulation::GameActionCommand;
    let source = "options duration=12; hathor char lvl=80/80 awakening=0 talent=8,8,8 qte=8 start_energy=100; hathor add weapon=fork_wushoutieyu refine=1; target hp=1000000 def=1080 resist%=0; active hathor; hathor burst;";
    let mut req = ntesim_content::dsl::compiler::compile_scenario(source, Default::default())
        .unwrap()
        .request;
    let mut tap = req.actions[0].clone();
    if let GameActionCommand::InvokeAbility {
        ability_id,
        damage_effect_id,
        energy_cost,
        ..
    } = &mut tap
    {
        *ability_id = "GA_Hathor_Skill".into();
        *damage_effect_id = "GE_Player_Hathor_Skill1_Damage".into();
        *energy_cost = 0;
    }
    if let GameActionCommand::InvokeAbility { timestamp_us, .. } = &mut req.actions[0] {
        *timestamp_us = 2_000_000;
    }
    req.actions.insert(0, tap.clone());
    if let GameActionCommand::InvokeAbility { timestamp_us, .. } = &mut tap {
        *timestamp_us = 7_000_000;
    }
    req.actions.push(tap);
    let report = simulation::run_game_scenario(&req, &ExecutionLimits::default()).unwrap();
    assert_eq!(report["execution_completed"], true);
    assert_eq!(report["hits_settled"], 13);
    assert_eq!(
        report["final_actor_states"][0]["fractional_resources"]["hathor.express_delivery_power"]["spent"],
        serde_json::json!("1/1")
    );
    assert_game_transport(&req, &report);
}

#[test]
fn hathor_combat_reentry_and_future_gaze_deadline_preserve_json_binary_transport() {
    use ntesim_content::simulation::{GameActionCommand, GameActorCombatTransitionEvent};
    let source = "options duration=12; hathor char lvl=80/80 awakening=0 talent=8,8,8 qte=8; hathor add weapon=fork_wushoutieyu refine=1; target hp=1000000 def=1080 resist%=0; active hathor; hathor skill;";
    let mut req = ntesim_content::dsl::compiler::compile_scenario(source, Default::default())
        .unwrap()
        .request;
    let mut next = req.actions[0].clone();
    if let GameActionCommand::InvokeAbility { timestamp_us, .. } = &mut next {
        *timestamp_us = 3_100_000;
    }
    req.actions.push(next);
    req.combat_transition_events = vec![
        GameActorCombatTransitionEvent {
            timestamp_us: 100_000,
            actor_index: 0,
            leaving: true,
        },
        GameActorCombatTransitionEvent {
            timestamp_us: 1_000_000,
            actor_index: 0,
            leaving: false,
        },
    ];
    let report = simulation::run_game_scenario(&req, &ExecutionLimits::default()).unwrap();
    assert_eq!(report["execution_completed"], true);
    assert_eq!(report["hits_settled"], 3);
    assert_eq!(
        report["combat_transition_receipts"]
            .as_array()
            .unwrap()
            .len(),
        2
    );
    assert!(
        report["trace"]
            .as_array()
            .unwrap()
            .iter()
            .any(|e| e["event_kind"] == "hathor_gaze_deadline"
                && e["data"]["expires_at_us"] == 16_000_000)
    );
    assert_game_transport(&req, &report);
}

#[test]
fn hathor_paid_response_and_qualified_support_preserve_json_binary_transport() {
    use ntesim_content::simulation::{GameActionCommand, PlayerInput};
    let source =
        "options duration=5; haniel char lvl=80/80 awakening=0 talent=8,8,8 qte=8 start_cycle=100;
        haniel add weapon=fork_bitgame refine=1;
        hathor char lvl=80/80 awakening=0 talent=8,8,8 qte=8 start_energy=0;
        hathor add weapon=fork_wushoutieyu refine=1;
        target hp=1000000 def=1080 resist%=0; active hathor; hathor attack;";
    let mut req = ntesim_content::dsl::compiler::compile_scenario(source, Default::default())
        .unwrap()
        .request;
    req.active_actor_index = 0;
    let mut normal = req.actions.remove(0);
    if let GameActionCommand::InvokeAbility { timestamp_us, .. } = &mut normal {
        *timestamp_us = 3_000_000;
    }
    req.actions = vec![
        GameActionCommand::SwitchActor {
            timestamp_us: 0,
            target_actor_index: 1,
            cooldown_us: 0,
        },
        GameActionCommand::PlayerInput {
            timestamp_us: 2_000_000,
            actor_index: 1,
            input: PlayerInput::Dash,
            critical_success: true,
        },
        normal,
    ];
    req.combat_stamina = Some(
        serde_json::from_value(serde_json::json!({
            "capacity": "100/1",
            "initial": "100/1",
            "recovery_rate": "0/1",
            "use_efficiency": "1/1"
        }))
        .unwrap(),
    );
    let report = simulation::run_game_scenario(&req, &ExecutionLimits::default()).unwrap();
    assert_eq!(report["execution_completed"], true);
    assert_eq!(report["hits_settled"], 4);
    assert_eq!(
        report["final_actor_states"][1]["fractional_resources"]["hathor.express_delivery_power"]["current"],
        serde_json::json!("1/1")
    );
    assert_game_transport(&req, &report);
}

#[test]
fn hathor_airattack_exact_stamina_and_early_landing_preserve_json_binary_transport() {
    let source="options duration=5 stamina_capacity=100 initial_stamina=35 stamina_recovery_rate=0 stamina_use_efficiency%=1;
        hathor char lvl=80/80 awakening=0 talent=8,8,8 qte=8 start_energy=0;
        hathor add weapon=fork_wushoutieyu refine=1;
        target hp=1000000 def=1080 resist%=0; active hathor; hathor attack;";
    let mut req = ntesim_content::dsl::compiler::compile_scenario(source, Default::default())
        .unwrap()
        .request;
    if let simulation::GameActionCommand::InvokeAbility {
        damage_effect_id, ..
    } = &mut req.actions[0]
    {
        *damage_effect_id = "GE_Player_Hathor_AirAttack_Damage".into();
    }
    req.plunge_inputs.insert(
        0,
        simulation::GamePlungeInput {
            landing_delay_us: 4_000_000,
            height_bonus: ntesim_core::formula::Ratio {
                numerator: 1,
                denominator: 2,
            },
        },
    );
    let report = simulation::run_game_scenario(&req, &ExecutionLimits::default()).unwrap();
    assert_eq!(report["execution_completed"], true);
    assert_eq!(report["hits_settled"], 1);
    assert_eq!(report["hit_receipts"][0]["time_us"], 1_733_084);
    assert_eq!(
        report["combat_stamina"]["total_spent"],
        serde_json::json!("30/1")
    );
    assert_game_transport(&req, &report);
}

#[test]
fn hathor_branch_fallback_preserves_exact_stamina_and_packets_in_json_binary_transport() {
    let source = "options duration=6 stamina_capacity=100 initial_stamina=100 stamina_recovery_rate=0 stamina_use_efficiency%=1;
        hathor char lvl=80/80 awakening=0 talent=8,8,8 qte=8 start_energy=0;
        hathor add weapon=fork_wushoutieyu refine=1;
        target hp=1000000 def=1080 resist%=0; active hathor; hathor attack;";
    let mut req = ntesim_content::dsl::compiler::compile_scenario(source, Default::default())
        .unwrap()
        .request;
    req.hold_inputs.insert(
        0,
        simulation::GameHoldInput {
            duration_us: 1_500_000,
            moving: false,
            reserved_stocks: None,
        },
    );
    req.branch_inputs.insert(
        0,
        simulation::GameBranchInput {
            can_be_launched: false,
            landing_delay_us: 4_000_000,
            height_bonus: ntesim_core::formula::Ratio {
                numerator: 1,
                denominator: 2,
            },
        },
    );
    let report = simulation::run_game_scenario(&req, &ExecutionLimits::default()).unwrap();
    assert_eq!(report["execution_completed"], true);
    assert_eq!(report["hits_settled"], 2);
    assert_eq!(report["hit_receipts"][1]["time_us"], 4_116_417);
    assert_eq!(
        report["combat_stamina"]["total_spent"],
        serde_json::json!("40/1")
    );
    assert_eq!(
        report["combat_stamina"]["current"],
        serde_json::json!("60/1")
    );
    for kind in ["hathor_branch_fallback", "hathor_branch_fallback_landing"] {
        assert!(
            report["trace"]
                .as_array()
                .unwrap()
                .iter()
                .any(|event| event["event_kind"] == kind)
        );
    }
    assert_game_transport(&req, &report);
}

#[test]
fn atk_transfer_receipts_and_optional_dummy_attack_preserve_json_and_binary_transport() {
    let source = "options duration=7;
        haniel char lvl=80/80 awakening=0 talent=8,8,8 qte=8;
        haniel add weapon=fork_bitgame refine=1;
        lacrimosa char lvl=80/80 awakening=0 talent=8,8,8 qte=8;
        lacrimosa add weapon=fork_rose refine=1;
        target hp=1000000 def=0 resist%=0 original_atk=1000; active lacrimosa;";
    let mut request = ntesim_content::dsl::compiler::compile_scenario(source, Default::default())
        .unwrap()
        .request;
    request.actors[1].initial_cycle = 100;
    request
        .actions
        .push(simulation::GameActionCommand::SwitchActor {
            timestamp_us: 0,
            target_actor_index: 0,
            cooldown_us: 0,
        });
    request
        .combat_transition_events
        .push(simulation::GameActorCombatTransitionEvent {
            timestamp_us: 6_000_000,
            actor_index: 0,
            leaving: true,
        });
    let native = simulation::run_game_scenario(&request, &ExecutionLimits::default()).unwrap();
    assert!(native["atk_transfers"].is_array());
    assert!(native["final_target_states"][0]["attack"].is_string());
    assert_game_transport(&request, &native);
}
