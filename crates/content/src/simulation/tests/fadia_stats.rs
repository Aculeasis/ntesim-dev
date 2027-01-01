use super::*;
use crate::runtime_api::CallbackContext;
use crate::simulation::state::GameSimulatorState;
use crate::simulation::timer_queue::EventQueue as BinaryHeap;

fn request() -> GameScenarioRequest {
    let mut req = super::fadia_clock::request(1);
    req.actions.clear();
    req.actors[0].static_stats.base_hp = Some(10000);
    req.actors[0].static_stats.hp_percent = Ratio {
        numerator: 1,
        denominator: 5,
    };
    req.actors[0].static_stats.hp_flat = Ratio {
        numerator: 500,
        denominator: 1,
    };
    req.actors[0].static_stats.hp = 12500;
    req.actors[0].initial_hp_max = 12500;
    req.actors[0].initial_hp = 12500;
    let mut ally = req.actors[0].clone();
    ally.slot = 1;
    ally.character_id = "character:1019".into();
    req.actors.push(ally);
    req.targets[0].hp_max = 200000;
    req.targets[0].hp_current = 200000;
    req
}

#[test]
fn fadia_nova_extraction_waits_for_the_last_natural_expiry() {
    for fadia_ci in [Ratio::zero(), Ratio::one()] {
        let mut req = request();
        req.actors[0].static_stats.cycle_intensity = fadia_ci;
        req.actors[1].character_id = "character:1004".into();
        for actor in &mut req.actors {
            actor.initial_cycle = 100;
        }
        req.relative_duration_us = 8_000_000;
        req.actions = vec![
            super::support::switch(0, 1),
            super::support::switch(2_000_000, 0),
        ];
        let report = super::support::run_completed(&req);
        let times: Vec<_> = report["structural_hp_changes"]
            .as_array()
            .unwrap()
            .iter()
            .filter(|change| change["cause"] == "transfer")
            .map(|change| change["time_us"].as_u64().unwrap())
            .collect();
        assert_eq!(times, [7_785_983; 3]);
    }
}

#[test]
fn fadia_nova_exact_source_cap_literal_twenty_and_rollback_do_not_heal_or_damage() {
    let req = request();
    let mut state = GameSimulatorState::new(&req);
    let mut queue = BinaryHeap::new();
    let mut sequence = 0;
    let mut trace = crate::simulation::GameTrace::new(true);
    let mut ctx = CallbackContext {
        request: &req,
        state: &mut state,
        queue: &mut queue,
        sequence: &mut sequence,
        trace: &mut trace,
    };
    use crate::characters::fadia::stats;
    stats::enter(&mut ctx, 0).unwrap();
    stats::enter(&mut ctx, 0).unwrap(); // Membership is idempotent.
    assert_eq!(ctx.state.actors[0].hp_max, 13500);
    assert_eq!(ctx.state.actors[1].hp_max, 13500);
    assert_eq!(ctx.state.actors[0].hp, 12500);
    for index in 1..=6 {
        stats::nova_end(&mut ctx, 0, 0).unwrap();
        let grants = index.min(5);
        assert_eq!(ctx.state.targets[0].hp_max, 200000 - 20000 * grants);
        assert_eq!(
            ctx.state.targets[0].group_damage_limit,
            100000 - 20000 * grants
        );
        assert_eq!(ctx.state.actors[0].hp_max, 13500 + 1000 * grants);
        assert_eq!(ctx.state.actors[1].hp_max, 13500 + 1000 * grants);
        assert_eq!(ctx.state.actors[1].hp, 12500);
    }
    assert_eq!(ctx.state.rounded_damage_total, 0);
    assert_eq!(ctx.state.hits_settled, 0);
    assert_eq!(ctx.state.actors[0].energy.current(), 0);
    stats::leave(&mut ctx, 0).unwrap();
    assert_eq!(ctx.state.targets[0].hp_max, 200000);
    assert_eq!(ctx.state.targets[0].group_damage_limit, 0);
    assert_eq!(ctx.state.targets[0].hp_current, 100000); // Rollback does not restore lost current HP.
    for actor in &ctx.state.actors {
        assert_eq!(actor.hp_max, 12500);
        assert_eq!(actor.hp, 12500);
    }
    assert_eq!(
        ctx.state
            .structural_hp_changes
            .iter()
            .filter(|r| matches!(r.recipient, GameHpStatRecipient::Target(_)))
            .count(),
        6
    );
}
#[test]
fn fadia_and_lacrimosa_a5_share_a_floor_and_restore_their_own_reductions() {
    let mut req = request();
    req.actors[1].character_id = "character:1004".into();
    req.targets[0].hp_max = 100_000;
    req.targets[0].hp_current = 49_000;
    let mut state = GameSimulatorState::new(&req);
    let mut ctx = CallbackContext {
        request: &req,
        state: &mut state,
        queue: &mut BinaryHeap::new(),
        sequence: &mut 0,
        trace: &mut crate::simulation::GameTrace::new(true),
    };
    use crate::characters::fadia::stats;
    stats::enter(&mut ctx, 0).unwrap();
    ctx.reduce_target_max_hp(
        1,
        0,
        ExactFraction::new(2000, 1).unwrap(),
        GameHpStatCause::Nightmare,
    )
    .unwrap();
    assert_eq!(ctx.state.targets[0].hp_current, 48_020);
    stats::nova_end(&mut ctx, 0, 0).unwrap();
    assert_eq!(ctx.state.targets[0].hp_max, 78_000);
    stats::leave(&mut ctx, 0).unwrap();
    assert_eq!(ctx.state.targets[0].hp_max, 98_000);
    assert_eq!(ctx.state.targets[0].hp_current, 48_020);
    stats::enter(&mut ctx, 0).unwrap();
    stats::nova_end(&mut ctx, 0, 0).unwrap();
    ctx.reduce_target_max_hp(
        1,
        0,
        ExactFraction::new(100_000, 1).unwrap(),
        GameHpStatCause::Nightmare,
    )
    .unwrap();
    assert_eq!(ctx.state.targets[0].hp_max, 1);
    assert_eq!(ctx.state.targets[0].hp_current, 1);
    ctx.restore_target_max_hp(1).unwrap();
    assert_eq!(ctx.state.targets[0].hp_max, 80_000);
    assert_eq!(ctx.state.targets[0].hp_current, 1);
}

#[test]
fn fadia_small_target_limits_grant_before_rounding_and_death_keeps_membership_listener() {
    let mut req = request();
    req.targets[0].hp_max = 5001;
    req.targets[0].hp_current = 5001;
    let mut state = GameSimulatorState::new(&req);
    let mut queue = BinaryHeap::new();
    let mut sequence = 0;
    let mut trace = crate::simulation::GameTrace::new(true);
    let mut ctx = CallbackContext {
        request: &req,
        state: &mut state,
        queue: &mut queue,
        sequence: &mut sequence,
        trace: &mut trace,
    };
    use crate::characters::fadia::stats;
    stats::enter(&mut ctx, 0).unwrap();
    ctx.state.actors[0].hp = 0;
    stats::nova_end(&mut ctx, 0, 0).unwrap();
    stats::nova_end(&mut ctx, 0, 0).unwrap();
    assert_eq!(ctx.state.targets[0].hp_max, 1);
    assert_eq!(ctx.state.targets[0].hp_current, 1);
    assert_eq!(ctx.state.actors[0].hp_max, 13750);
    assert_eq!(ctx.state.actors[0].hp, 0);
    assert_eq!(ctx.state.actors[1].hp_max, 13750);
    stats::leave(&mut ctx, 0).unwrap();
    assert_eq!(ctx.state.actors[0].hp, 0);
    assert_eq!(ctx.state.actors[1].hp, 12500);
}
#[test]
fn fadia_selected_a3_changes_base_before_percent_keeps_flat_and_reenters_once() {
    let mut req = request();
    req.actors[0].awakening = ntesim_data::AwakeningSelection::selected([3]).unwrap();
    req.combat_transition_events = [(1000000, true), (2000000, false)]
        .into_iter()
        .map(|(timestamp_us, leaving)| GameActorCombatTransitionEvent {
            timestamp_us,
            actor_index: 0,
            leaving,
        })
        .collect();
    let r = super::support::run_completed(&req);
    assert_eq!(r["final_actor_states"][0]["hp_max"], 17400);
    assert_eq!(r["final_actor_states"][0]["hp"], 12500);
    assert_eq!(r["final_actor_states"][1]["hp_max"], 13500);
    assert_eq!(r["hits_settled"], 0);
    let changes = r["structural_hp_changes"].as_array().unwrap();
    assert_eq!(
        changes.iter().filter(|c| c["cause"] == "base_hp").count(),
        2
    );
}

#[test]
fn fadia_r6_adds_party_hp_to_the_breakthrough_bonus_and_leaves_attack_unchanged() {
    let mut req = request();
    req.actors[0].awakening = ntesim_data::AwakeningSelection::prefix(5);
    req.actions = vec![super::support::make_action(
        0,
        0,
        "GA_Fadia_Melee",
        "GE_Player_Fadia_Melee1_Damage",
        0,
        0,
    )];
    let without_r6 = super::support::run_completed(&req);
    assert_eq!(without_r6["final_actor_states"][1]["hp_max"], 13500);

    req.actors[0].awakening = ntesim_data::AwakeningSelection::prefix(6);
    let with_r6 = super::support::run_completed(&req);
    assert_eq!(with_r6["final_actor_states"][0]["hp_max"], 18700);
    assert_eq!(with_r6["final_actor_states"][1]["hp_max"], 14500);
    assert_eq!(with_r6["final_actor_states"][1]["hp"], 12500);
    assert_eq!(
        with_r6["hit_receipts"][0]["non_crit_damage"],
        without_r6["hit_receipts"][0]["non_crit_damage"]
    );

    req.combat_transition_events = vec![GameActorCombatTransitionEvent {
        timestamp_us: 2_000_000,
        actor_index: 0,
        leaving: true,
    }];
    let after_exit = super::support::run_completed(&req);
    for actor in after_exit["final_actor_states"].as_array().unwrap() {
        assert_eq!(actor["hp_max"], 12500);
    }
}

#[test]
fn fadia_a6_target_selection_is_separate_from_execution_work_budget() {
    let mut req = super::fadia_clock::request(12);
    req.actions.clear();
    let limits = ExecutionLimits {
        max_events: 11,
        ..Default::default()
    };
    let error = run_game_scenario(&req, &limits).unwrap_err();
    assert!(
        error.contains("target count 12 exceeds execution work limit 11"),
        "{error}"
    );
}
