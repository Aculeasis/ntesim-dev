use super::*;
use crate::characters::daffodil::discord;
use crate::simulation::tests::support::run_completed;
use crate::simulation::{ExactFraction, GameTargetBreakProfileConfig, state::GameSimulatorState};
use serde_json::json;

fn profile(current_gauge: u64) -> GameTargetBreakProfileConfig {
    GameTargetBreakProfileConfig {
        capacity: Ratio {
            numerator: 100,
            denominator: 1,
        },
        current_gauge: Ratio {
            numerator: current_gauge,
            denominator: 1,
        },
        broken_duration_us: 1_000_000,
        discord_fraction: Some(Ratio {
            numerator: 1,
            denominator: 5,
        }),
    }
}

#[test]
fn discord_gauge_loss_scales_only_by_target_acceptance() {
    let mut req = super::daffodil_actions::request();
    req.targets[0].break_profile = Some(profile(70));
    // Discord is target-dependent: the owner's ordinary Break Efficiency is
    // not part of the selected loss equation.
    req.actors[0].static_stats.break_efficiency_multiplier = Ratio {
        numerator: 3,
        denominator: 1,
    };

    for (incoming, expected_gauge) in [((0, 1), 70), ((1, 2), 60), ((1, 1), 50)] {
        let mut state = GameSimulatorState::new(&req);
        state.targets[0]
            .break_state
            .as_mut()
            .unwrap()
            .incoming_efficiency_multiplier = ExactFraction::new(incoming.0, incoming.1).unwrap();
        let mut trace = crate::simulation::GameTrace::new(true);
        let broke = crate::simulation::break_state::apply_discord_gauge_loss(
            &req,
            &mut state,
            &mut Default::default(),
            &mut 0,
            &mut trace,
            0,
            0,
            ExactFraction::new(1, 5).unwrap(),
        )
        .unwrap();
        assert!(!broke);
        assert_eq!(
            state.targets[0].break_state.as_ref().unwrap().gauge,
            ExactFraction::new(expected_gauge, 1).unwrap()
        );
        assert_eq!(trace.len(), 1);
        assert_eq!(trace[0].event_kind, "target_discord_gauge_reduced");
    }
}

#[test]
fn daffodil_discord_b2_has_separate_strict_acceptance() {
    let mut req = super::daffodil_actions::request();
    req.targets[0].break_profile = Some(profile(100));
    let mut accepted = GameSimulatorState::new(&req);
    assert!(
        !discord::on_discord(
            &req,
            &mut accepted,
            &mut Default::default(),
            &mut 0,
            &mut crate::simulation::GameTrace::new(true),
            0,
            0,
        )
        .unwrap()
    );
}

fn two_discords(gauge: u64) -> crate::simulation::GameScenarioRequest {
    let mut req = super::reactions::request(&[
        (0, "character:1003", 100, 0), // Incantation applies Scorch.
        (1, "character:1054", 100, 0), // Daffodil supplies Chaos and B2.
        (2, "character:1020", 100, 0), // Psyche creates Nova generations.
        (3, "character:1004", 100, 0), // Chaos applies another Nova.
    ]);
    req.relative_duration_us = 36_000_000;
    req.targets[0].hp_max = 1_000_000_000;
    req.targets[0].hp_current = 1_000_000_000;
    req.targets[0].break_profile = Some(profile(gauge));
    req.actions = vec![
        super::support::switch(0, 1),
        super::support::switch(1_300_000, 2),
        super::support::switch(3_000_000, 3),
    ];
    req
}

#[test]
fn recovery_uses_capacity_at_depletion_and_keeps_the_original_refill_rate() {
    // Break on the first or second Discord. A later cap change during
    // recovery must not restart the timer or move its existing deadline.
    for (gauge, full_us, expected_us) in [
        (20, 10_000_000, 9_000_000),
        (40, 10_000_000, 8_000_000),
        (40, 10_000_001, 8_000_001),
    ] {
        let mut req = two_discords(gauge);
        req.targets[0]
            .break_profile
            .as_mut()
            .unwrap()
            .broken_duration_us = full_us;
        let report = run_completed(&req);
        let trace = report["trace"].as_array().unwrap();
        let time = |kind: &str| {
            trace.iter().find(|e| e["event_kind"] == kind).unwrap()["time_us"]
                .as_u64()
                .unwrap()
        };
        assert_eq!(
            time("target_break_recovered") - time("target_broken"),
            expected_us
        );
    }
}

#[test]
fn discord_pairs_reduce_gauge_once_per_generation_and_restore_cap_at_latest_expiry() {
    let report = run_completed(&two_discords(75));
    let passive_hits = report["hit_receipts"]
        .as_array()
        .unwrap()
        .iter()
        .filter(|hit| crate::simulation::tests::support::hit_metadata(&report, hit)["packet"]["damage_effect_id"] == "GE_Player_Lacrimosa_AnHunZhouTwo_Damage")
        .collect::<Vec<_>>();
    assert!(
        passive_hits.is_empty(),
        "neither Discord found the target Broken"
    );
    let trace = report["trace"].as_array().unwrap();
    for kind in [
        "reaction_discord_triggered",
        "daffodil_discord_cap_applied",
        "target_discord_gauge_reduced",
    ] {
        assert_eq!(
            trace
                .iter()
                .filter(|event| event["event_kind"] == kind)
                .count(),
            2,
            "{kind}"
        );
    }

    // Each Support costs 2.5. Each Discord rescales the remaining gauge,
    // then removes 20 based on the original cap. Expiry restores the cap.
    // (75 - 2.5) * 9/10 - 20 = 45.25, (45.25 - 2.5) * 8/9 - 20 = 18.
    // (18 - 2.5) * 10/8 = 155/8.
    assert_eq!(
        report["final_target_states"][0]["break_state"]["capacity"],
        json!("100/1")
    );
    assert_eq!(
        report["final_target_states"][0]["break_state"]["gauge"],
        json!("155/8")
    );
    assert!(
        report["final_target_states"][0]["statuses"]
            .as_array()
            .is_none_or(|statuses| statuses
                .iter()
                .all(|status| status["id"] != discord::STATUS_ID))
    );
}

#[test]
fn third_discord_at_cap_two_does_not_repeat_a_live_break_transition() {
    let mut req = super::reactions::request(&[
        (0, "character:1003", 100, 0),
        (1, "character:1054", 100, 0),
        (2, "character:1020", 100, 0),
        (3, "character:1004", 100, 0),
    ]);
    req.relative_duration_us = 36_000_000;
    req.targets[0].hp_max = 1_000_000_000;
    req.targets[0].hp_current = 1_000_000_000;
    req.targets[0].break_profile = Some(profile(20));
    req.targets[0]
        .break_profile
        .as_mut()
        .unwrap()
        .broken_duration_us = 6_000_000;
    req.actions = vec![
        super::support::switch(0, 1),
        super::support::switch(1_300_000, 2),
        super::support::switch(3_000_000, 3),
        // A fresh qualified Scorch application overlaps the latest Nova.
        super::support::switch(5_000_000, 0),
    ];

    let report = run_completed(&req);
    let trace = report["trace"].as_array().unwrap();
    assert_eq!(
        trace
            .iter()
            .filter(|event| event["event_kind"] == "reaction_scorch_applied")
            .count(),
        2
    );
    let scorch_ticks = report["hit_receipts"]
        .as_array()
        .unwrap()
        .iter()
        .filter(|hit| crate::simulation::tests::support::hit_metadata(&report, hit)["packet"]["damage_effect_id"] == "ntesim.reaction.scorch")
        .map(|hit| hit["time_us"].as_u64().unwrap())
        .collect::<Vec<_>>();
    assert_eq!(scorch_ticks.first(), Some(&1_735_033));
    assert_eq!(
        trace
            .iter()
            .filter(|event| event["event_kind"] == "reaction_discord_triggered")
            .count(),
        3
    );
    assert_eq!(
        trace
            .iter()
            .filter(|event| event["event_kind"] == "daffodil_discord_cap_applied")
            .count(),
        3
    );
    assert_eq!(
        trace
            .iter()
            .filter(|event| event["event_kind"] == "target_broken")
            .count(),
        1
    );
    assert_eq!(
        trace
            .iter()
            .filter(|event| event["event_kind"] == "target_discord_gauge_ignored_broken")
            .count(),
        2
    );
    let passive_hits = report["hit_receipts"]
        .as_array()
        .unwrap()
        .iter()
        .filter(|hit| crate::simulation::tests::support::hit_metadata(&report, hit)["packet"]["damage_effect_id"] == "GE_Player_Lacrimosa_AnHunZhouTwo_Damage")
        .collect::<Vec<_>>();
    assert_eq!(passive_hits.len(), 2);
    for (hit, expected_command) in passive_hits.iter().zip([2, 3]) {
        assert!(hit["command_index"].is_null());
        assert!(hit["parent_hit_index"].is_null());
        assert_eq!(hit["actor_index"], 3);
        let origin =
            &report["autonomous_events"][hit["autonomous_event_index"].as_u64().unwrap() as usize];
        assert_eq!(origin["ability_id"], "GA_lacrimosa_Passive_1");
        assert_eq!(
            origin["trigger"],
            json!({"kind":"action","command_index":expected_command})
        );
    }
    // The first overlap breaks the target with the direct loss of 20.
    // Later overlaps and the qualified-entry Support occur while Broken,
    // refresh the capped effect without another transition, and the shared
    // team Break is scheduled only once.
    assert_eq!(
        trace
            .iter()
            .filter(|event| event["event_kind"] == "break_damage")
            .count(),
        4
    );
    assert_eq!(
        report["final_target_states"][0]["break_state"]["capacity"],
        json!("100/1")
    );
    assert_eq!(
        report["final_target_states"][0]["break_state"]["gauge"],
        json!("100/1")
    );
}
