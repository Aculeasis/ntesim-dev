use super::daffodil_actions::request;
use super::daffodil_clock::{run, skill};
use super::reactions::switch;
use super::*;
use serde_json::Value;

fn support_partner(req: &mut GameScenarioRequest, id: &str, cycle: u64) {
    let mut ally = req.actors[0].clone();
    ally.slot = req.actors.len();
    ally.character_id = id.into();
    ally.initial_cycle = cycle;
    ally.initial_energy = 0;
    ally.initial_resources = Default::default();
    req.actors.push(ally);
}

fn damage(report: &Value, command: usize) -> ExactFraction {
    report["hit_receipts"]
        .as_array()
        .unwrap()
        .iter()
        .filter(|hit| hit["command_index"] == command)
        .try_fold(ExactFraction::new(0, 1).unwrap(), |sum, hit| {
            sum.add(
                serde_json::from_value::<ExactFraction>(hit["damage"].clone())
                    .map_err(|err| err.to_string())?,
            )
        })
        .unwrap()
}

#[test]
fn daffodil_resonance_spends_the_pool_on_one_skill_and_keeps_damage_and_gauge_exact() {
    // Lv1, ATK1000, DEF factor1/2. Ordinary sum3.001; Echoes6*.348+.911=2.999.
    // Ordinary raw gauge2*.164+5*.135+.199=1.202; Echoes6*.139+.365=1.199.
    for (a1, supports, expected_damage, expected_loss, packets) in [
        (false, 0, (3001, 2), (601, 500), 8),
        (true, 0, (3001, 2), (601, 500), 8),
        (false, 1, (9003, 4), (5409, 2000), 8),
        (true, 1, (3001, 1), (4207, 1000), 8),
        (false, 2, (2999, 1), (8393, 2000), 7),
        (true, 2, (8997, 2), (3597, 500), 7),
    ] {
        let mut req = request();
        req.relative_duration_us = 22_000_000;
        req.actors[0].initial_resources.resonance = Some(Ratio {
            numerator: supports,
            denominator: 1,
        });
        req.actors[0].awakening =
            ntesim_data::AwakeningSelection::selected(if a1 { vec![1] } else { vec![] }).unwrap();
        req.targets[0].hp_current = 10_000_000;
        req.targets[0].break_profile = Some(GameTargetBreakProfileConfig {
            capacity: Ratio {
                numerator: 100,
                denominator: 1,
            },
            current_gauge: Ratio {
                numerator: 100,
                denominator: 1,
            },
            broken_duration_us: 1_000_000,
            discord_fraction: None,
        });
        req.actions = vec![skill(0), skill(20_000_000)];
        let report = run(&req);
        for (command, expected, count) in [(0, expected_damage, packets), (1, (3001, 2), 8)] {
            assert_eq!(
                damage(&report, command),
                ExactFraction::new(expected.0, expected.1).unwrap()
            );
            assert_eq!(
                report["hit_receipts"]
                    .as_array()
                    .unwrap()
                    .iter()
                    .filter(|hit| hit["command_index"] == command)
                    .count(),
                count
            );
        }
        let loss = ExactFraction::new(expected_loss.0, expected_loss.1)
            .unwrap()
            .add(ExactFraction::new(601, 500).unwrap())
            .unwrap();
        let gauge = ExactFraction::new(100, 1).unwrap().sub(loss).unwrap();
        assert_eq!(
            report["final_target_states"][0]["break_state"]["gauge"],
            serde_json::to_value(gauge).unwrap(),
            "a1={a1}, supports={supports}"
        );
        assert_eq!(report["final_actor_states"][0]["energy_conserved"], true);
    }
}

#[test]
fn daffodil_resonance_later_support_does_not_rewrite_pending_skill_capture() {
    let mut req = request();
    req.action_timing = crate::simulation::GameActionTiming::Source;
    req.relative_duration_us = 24_000_000;
    req.actors[0].initial_resources.resonance = Some(Ratio::one());
    req.actors[0].cycle_gain_efficiency = Ratio {
        numerator: 100,
        denominator: 1,
    };
    support_partner(&mut req, "character:1042", 0);
    req.actions = vec![
        skill(0),
        switch(288_606, 1),
        switch(2_000_000, 0),
        skill(20_000_000),
        switch(20_288_606, 1),
        switch(22_000_000, 0),
        skill(22_000_000),
    ];

    let report = run_game_scenario(&req, &ExecutionLimits::default()).unwrap();
    assert_eq!(report["rejected_action"]["command_index"], 6);
    assert_eq!(damage(&report, 0), ExactFraction::new(9003, 4).unwrap());
    assert_eq!(damage(&report, 3), ExactFraction::new(9003, 4).unwrap());
    assert_eq!(damage(&report, 6), ExactFraction::new(0, 1).unwrap());
    assert_eq!(
        report["final_actor_states"][0]["resources"]["daffodil.resonance"]["current"],
        1
    );
    let grants: Vec<_> = report["trace"]
        .as_array()
        .unwrap()
        .iter()
        .filter(|event| event["event_kind"] == "daffodil_resonance_granted")
        .map(|event| event["time_us"].as_u64().unwrap())
        .collect();
    assert_eq!(grants, [288_606, 20_288_606]);
}

#[test]
fn daffodil_resonance_teammate_support_is_admission_scoped_and_survives_field_changes() {
    for cycle in [99, 100] {
        let mut req = request();
        req.actors[0].initial_cycle = cycle;
        support_partner(&mut req, "character:1042", 0);
        let mut target = req.targets[0].clone();
        target.target_index = 1;
        req.targets.push(target);
        req.actions = vec![switch(0, 1), switch(2_000_000, 0), skill(2_000_000)];
        let report = run(&req);
        let expected = if cycle == 100 { (9003, 2) } else { (3001, 1) };
        assert_eq!(
            damage(&report, 2),
            ExactFraction::new(expected.0, expected.1).unwrap()
        );
        assert_eq!(
            report["final_actor_states"][0]["resources"]["daffodil.resonance"]["current"],
            0
        );
        assert_eq!(
            report["trace"]
                .as_array()
                .unwrap()
                .iter()
                .filter(|event| event["event_kind"] == "daffodil_resonance_granted")
                .count(),
            usize::from(cycle == 100)
        );
    }
}

#[test]
fn daffodil_resonance_requires_native_support_identity_but_not_a_connected_hit() {
    let mut fake = research_request();
    fake.stochastic_crit = None;
    fake.actors[0].character_id = "character:1054".into();
    fake.actions.truncate(1);
    fake.action_metadata.retain(|index, _| *index == 0);
    let metadata = fake.action_metadata.get_mut(&0).unwrap();
    metadata.action_gameplay_tags = Some(vec!["Owner.QTE".into()]);
    metadata.input_action_role = Some(crate::simulation::metadata::InputActionRole::Qte);
    let report = run_game_scenario(&fake, &ExecutionLimits::default()).unwrap();
    assert_eq!(
        report["execution_completed"], true,
        "{} {}",
        report["halt_diagnostic"], report["rejected_action"]
    );
    assert_eq!(
        report["final_actor_states"][0]["resources"]["daffodil.resonance"]["current"],
        0
    );

    let mut missed = request();
    support_partner(&mut missed, "character:1042", 100);
    missed.active_actor_index = 1;
    missed.actions = vec![switch(0, 0)];
    missed.targets[0].resistance = Ratio::one();
    let report = run_game_scenario(&missed, &ExecutionLimits::default()).unwrap();
    assert_eq!(
        report["execution_completed"], true,
        "{} {}",
        report["halt_diagnostic"], report["rejected_action"]
    );
    assert_eq!(report["hit_receipts"][0]["applied_hp_loss"], 0);
    assert_eq!(
        report["final_actor_states"][0]["resources"]["daffodil.resonance"]["current"],
        1
    );
}
