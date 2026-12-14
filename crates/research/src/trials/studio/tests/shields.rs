use super::*;

#[test]
fn shield_statistics_count_each_delivery_but_exclude_other_prevention() {
    use ntesim_content::simulation::{GameActorDamageReceipt, GameShieldAbsorptionReceipt};
    let mut root = GameActorDamageReceipt {
        defense_mitigation: None,
        event_index: 0,
        time_us: 0,
        actor_index: 0,
        delivered_damage: 1000,
        redirected: vec![],
        prevented_hp_loss: 200,
        absorbed_by_shields: vec![GameShieldAbsorptionReceipt {
            shield: "first".into(),
            amount: 300,
        }],
        absorbed_by_effects: vec![],
        hp_before: 1000,
        actual_hp_loss: 500,
        overflow: 0,
        hp_after: 500,
        defeated: false,
    };
    let mut child = root.clone();
    child.actor_index = 1;
    child.absorbed_by_shields[0].amount = 70;
    root.redirected.push(child);
    assert_eq!(
        ntesim_content::simulation::analysis::accumulate_shield_absorption(0., &[root]),
        370.
    );
    assert_eq!(
        ntesim_content::simulation::analysis::accumulate_shield_absorption(0., &[]),
        0.
    );

    let source = include_str!("../../../../../../examples/incoming-shield-cycles.nte");
    let program =
        PreparedSourceScenario::new(source, Default::default(), &Default::default()).unwrap();
    let execution = program.run(42).unwrap();
    let mut collector = Collector::new(program.export().request, 1).unwrap();
    collector.add(&execution.report).unwrap();
    let snapshot = collector.snapshot(0.).unwrap();
    // This fixture delivers 8,000 damage without immunity, redirection or overkill.
    let hp_loss = execution
        .report
        .incoming_damage_receipts
        .iter()
        .map(|receipt| receipt.actual_hp_loss)
        .sum::<u64>();
    let absorbed = 8000. - hp_loss as f64;
    assert!(absorbed > 0.);
    assert_eq!(snapshot.metrics.shield_absorbed.mean, absorbed);
    assert!(snapshot.metrics.shp.relative.as_ref().unwrap().mean > 0.);
    assert_eq!(
        collector.samples()[0].shp.relative.unwrap(),
        snapshot.metrics.shp.relative.as_ref().unwrap().mean
    );

    // Adler produces positive SHP without any incoming damage events.
    let adler_source = include_str!("../../../../../../examples/adler-continuing-energy.nte");
    let adler_program =
        PreparedSourceScenario::new(adler_source, Default::default(), &Default::default()).unwrap();
    let adler_execution = adler_program.run(42).unwrap();
    assert!(adler_execution.report.incoming_damage_receipts.is_empty());
    let mut adler_collector = Collector::new(adler_program.export().request, 1).unwrap();
    adler_collector.add(&adler_execution.report).unwrap();
    let adler_snapshot = adler_collector.snapshot(0.).unwrap();
    assert_eq!(adler_snapshot.metrics.shield_absorbed.mean, 0.);
    let adler_shp = adler_snapshot.metrics.shp.relative.as_ref().unwrap().mean;
    assert!(adler_shp > 0.);
    assert_eq!(
        adler_collector.samples()[0].shp.relative.unwrap(),
        adler_shp
    );
    assert_eq!(
        adler_snapshot.metrics.shp.relative.as_ref().unwrap().min,
        adler_shp
    );
    assert_eq!(
        adler_snapshot.metrics.shp.relative.as_ref().unwrap().max,
        adler_shp
    );
    assert_eq!(
        adler_snapshot.metrics.shp.relative.as_ref().unwrap().std,
        0.
    );
}

fn shield_fixture() -> (
    GameScenarioRequest,
    GameScenarioReport,
    GameActorStateSummary,
) {
    let p = program("", "wait(1);");
    let base_req = p.export().request;
    let base_rep = p.run(42).unwrap().report;
    let base_actor = base_rep.final_actor_states[0].clone();
    (base_req, base_rep, base_actor)
}

fn make_actor(
    base: &GameActorStateSummary,
    slot: usize,
    hp: u64,
    shields: Vec<GameActorShieldSummary>,
) -> GameActorStateDelta {
    let mut a = base.clone();
    a.slot = slot;
    a.hp = hp;
    a.active_shields = shields;
    GameActorStateDelta::from_summary(&a)
}

fn make_frame(
    time_us: u64,
    boundary: GameStateBoundary,
    active_actor: usize,
    actors: Vec<GameActorStateDelta>,
) -> GameStateFrame {
    GameStateFrame {
        time_us,
        boundary,
        active_actor_index: active_actor,
        actors,
        inspection: vec![],
        initial_cycle: vec![],
        targets: vec![],
        buffs: None,
        buff_diff: None,
        stamina: None,
        timers: Some(Vec::new()),
        hits_end: 0,
        healing_end: 0,
        trace_end: 0,
    }
}

#[test]
fn available_shield_hp_half_uptime_idle_expiry_and_early_completion() {
    let (base_req, base_rep, base_actor) = shield_fixture();
    let mut req = base_req.clone();
    req.actors = vec![req.actors[0].clone()];
    let mut rep = base_rep.clone();

    // 1. 5000 HP half-uptime: 10,000 HP shield for 5s of a 10s trial
    rep.absolute_elapsed_us = 10_000_000;
    rep.relative_elapsed_us = 10_000_000;
    let s1 = GameActorShieldSummary {
        clock_basis: ntesim_core::kernel::timing::ClockDomain::World,
        id: "s1".into(),
        source: "test".into(),
        remaining_hp: 10_000,
        max_hp: 10_000,
        expires_at_us: 5_000_000,
    };
    rep.state_timeline = vec![
        make_frame(
            0,
            GameStateBoundary::Initial,
            0,
            vec![make_actor(&base_actor, 0, 5000, vec![s1.clone()])],
        ),
        make_frame(
            5_000_000,
            GameStateBoundary::Event { ordinal: 1 },
            0,
            vec![make_actor(&base_actor, 0, 5000, vec![])],
        ),
        make_frame(
            10_000_000,
            GameStateBoundary::Final,
            0,
            vec![make_actor(&base_actor, 0, 5000, vec![])],
        ),
    ];
    let shp = super::observe::calculate_available_shield_hp(&req, &rep).unwrap();
    assert_eq!(shp.relative, Some(5000.0));
    assert_eq!(shp.absolute, Some(5000.0));

    // 2. 3000 HP idle-expiry: 10,000 HP shield starting at 2s, expires at 5s, next event at 9s in 10s trial
    let s_idle = GameActorShieldSummary {
        clock_basis: ntesim_core::kernel::timing::ClockDomain::World,
        id: "s_idle".into(),
        source: "test".into(),
        remaining_hp: 10_000,
        max_hp: 10_000,
        expires_at_us: 5_000_000,
    };
    rep.state_timeline = vec![
        make_frame(
            0,
            GameStateBoundary::Initial,
            0,
            vec![make_actor(&base_actor, 0, 5000, vec![])],
        ),
        make_frame(
            2_000_000,
            GameStateBoundary::Event { ordinal: 1 },
            0,
            vec![make_actor(&base_actor, 0, 5000, vec![s_idle])],
        ),
        make_frame(
            9_000_000,
            GameStateBoundary::Event { ordinal: 2 },
            0,
            vec![make_actor(&base_actor, 0, 5000, vec![])],
        ),
        make_frame(
            10_000_000,
            GameStateBoundary::Final,
            0,
            vec![make_actor(&base_actor, 0, 5000, vec![])],
        ),
    ];
    let shp = super::observe::calculate_available_shield_hp(&req, &rep).unwrap();
    assert_eq!(shp.relative, Some(3000.0));
    assert_eq!(shp.absolute, Some(3000.0));

    // 3. Early completion: 6s elapsed, shield expires at 10s -> clips at 6s
    rep.absolute_elapsed_us = 6_000_000;
    rep.relative_elapsed_us = 6_000_000;
    let s_early = GameActorShieldSummary {
        clock_basis: ntesim_core::kernel::timing::ClockDomain::World,
        id: "s1".into(),
        source: "test".into(),
        remaining_hp: 10_000,
        max_hp: 10_000,
        expires_at_us: 10_000_000,
    };
    rep.state_timeline = vec![
        make_frame(
            0,
            GameStateBoundary::Initial,
            0,
            vec![make_actor(&base_actor, 0, 5000, vec![s_early.clone()])],
        ),
        make_frame(
            6_000_000,
            GameStateBoundary::Final,
            0,
            vec![make_actor(&base_actor, 0, 5000, vec![s_early])],
        ),
    ];
    let shp = super::observe::calculate_available_shield_hp(&req, &rep).unwrap();
    assert_eq!(shp.relative, Some(10_000.0));
    assert_eq!(shp.absolute, Some(10_000.0));

    // 4. Zero activity: no shields anywhere
    rep.absolute_elapsed_us = 10_000_000;
    rep.relative_elapsed_us = 10_000_000;
    rep.state_timeline = vec![
        make_frame(
            0,
            GameStateBoundary::Initial,
            0,
            vec![make_actor(&base_actor, 0, 5000, vec![])],
        ),
        make_frame(
            10_000_000,
            GameStateBoundary::Final,
            0,
            vec![make_actor(&base_actor, 0, 5000, vec![])],
        ),
    ];
    let shp = super::observe::calculate_available_shield_hp(&req, &rep).unwrap();
    assert_eq!(shp.relative, Some(0.0));
    assert_eq!(shp.absolute, Some(0.0));
    assert!(!shp.relative.unwrap().is_sign_negative());
    assert!(!shp.absolute.unwrap().is_sign_negative());
}

#[test]
fn available_shield_hp_actor_switches_and_additive_replacement() {
    let (base_req, base_rep, base_actor) = shield_fixture();

    // 1. Actor switch: Actor 0 has 10,000 HP shield active for first 4s of 10s trial, then unshielded Actor 1 for 6s
    let mut req_2 = base_req.clone();
    let mut a0_def = req_2.actors[0].clone();
    a0_def.slot = 0;
    let mut a1_def = req_2.actors[0].clone();
    a1_def.slot = 1;
    a1_def.character_id = "second".into();
    req_2.actors = vec![a0_def, a1_def];
    let s_switch = GameActorShieldSummary {
        clock_basis: ntesim_core::kernel::timing::ClockDomain::World,
        id: "s_switch".into(),
        source: "test".into(),
        remaining_hp: 10_000,
        max_hp: 10_000,
        expires_at_us: 10_000_000,
    };
    let a0_shielded = make_actor(&base_actor, 0, 5000, vec![s_switch]);
    let a1_unshielded = make_actor(&base_actor, 1, 5000, vec![]);
    let mut rep_switch = base_rep.clone();
    rep_switch.absolute_elapsed_us = 10_000_000;
    rep_switch.relative_elapsed_us = 10_000_000;
    rep_switch.state_timeline = vec![
        make_frame(
            0,
            GameStateBoundary::Initial,
            0,
            vec![a0_shielded.clone(), a1_unshielded.clone()],
        ),
        make_frame(
            4_000_000,
            GameStateBoundary::Event { ordinal: 1 },
            1,
            vec![],
        ),
        make_frame(
            10_000_000,
            GameStateBoundary::Final,
            1,
            vec![a0_shielded, a1_unshielded],
        ),
    ];
    let shp = super::observe::calculate_available_shield_hp(&req_2, &rep_switch).unwrap();
    assert_eq!(shp.relative, Some(4000.0));
    assert_eq!(shp.absolute, Some(4000.0));

    // 2. Additive and replaced shields: 3000 + 2000 = 5000 for 5s, replaced 4000 + 2000 = 6000 for 5s
    let mut req = base_req.clone();
    req.actors = vec![req.actors[0].clone()];
    let mut rep = base_rep.clone();
    rep.absolute_elapsed_us = 10_000_000;
    rep.relative_elapsed_us = 10_000_000;
    let s_add1 = GameActorShieldSummary {
        clock_basis: ntesim_core::kernel::timing::ClockDomain::World,
        id: "s1".into(),
        source: "test".into(),
        remaining_hp: 3000,
        max_hp: 3000,
        expires_at_us: 10_000_000,
    };
    let s_add2 = GameActorShieldSummary {
        clock_basis: ntesim_core::kernel::timing::ClockDomain::World,
        id: "s2".into(),
        source: "test".into(),
        remaining_hp: 2000,
        max_hp: 2000,
        expires_at_us: 10_000_000,
    };
    let s_add1_replaced = GameActorShieldSummary {
        clock_basis: ntesim_core::kernel::timing::ClockDomain::World,
        id: "s1".into(),
        source: "test".into(),
        remaining_hp: 4000,
        max_hp: 4000,
        expires_at_us: 10_000_000,
    };
    rep.state_timeline = vec![
        make_frame(
            0,
            GameStateBoundary::Initial,
            0,
            vec![make_actor(
                &base_actor,
                0,
                5000,
                vec![s_add1, s_add2.clone()],
            )],
        ),
        make_frame(
            5_000_000,
            GameStateBoundary::Event { ordinal: 1 },
            0,
            vec![make_actor(
                &base_actor,
                0,
                5000,
                vec![s_add1_replaced, s_add2],
            )],
        ),
        make_frame(
            10_000_000,
            GameStateBoundary::Final,
            0,
            vec![make_actor(&base_actor, 0, 5000, vec![])],
        ),
    ];
    let shp = super::observe::calculate_available_shield_hp(&req, &rep).unwrap();
    assert_eq!(shp.relative, Some(5500.0));
    assert_eq!(shp.absolute, Some(5500.0));
}

#[test]
fn available_shield_hp_depletion_defeat_and_equal_time() {
    let (base_req, base_rep, base_actor) = shield_fixture();
    let mut req = base_req.clone();
    req.actors = vec![req.actors[0].clone()];
    let mut rep = base_rep.clone();
    rep.absolute_elapsed_us = 10_000_000;
    rep.relative_elapsed_us = 10_000_000;

    // 1. Depletion and defeat: 6000 HP for 2s (12,000 HP*s), 2000 HP for 4s (8,000 HP*s), defeat at 6s (0 for 4s)
    let s_init = GameActorShieldSummary {
        clock_basis: ntesim_core::kernel::timing::ClockDomain::World,
        id: "s1".into(),
        source: "test".into(),
        remaining_hp: 6000,
        max_hp: 6000,
        expires_at_us: 10_000_000,
    };
    let s_depleted = GameActorShieldSummary {
        clock_basis: ntesim_core::kernel::timing::ClockDomain::World,
        id: "s1".into(),
        source: "test".into(),
        remaining_hp: 2000,
        max_hp: 6000,
        expires_at_us: 10_000_000,
    };
    rep.state_timeline = vec![
        make_frame(
            0,
            GameStateBoundary::Initial,
            0,
            vec![make_actor(&base_actor, 0, 5000, vec![s_init])],
        ),
        make_frame(
            2_000_000,
            GameStateBoundary::Event { ordinal: 1 },
            0,
            vec![make_actor(&base_actor, 0, 3000, vec![s_depleted.clone()])],
        ),
        make_frame(
            6_000_000,
            GameStateBoundary::Event { ordinal: 2 },
            0,
            vec![make_actor(&base_actor, 0, 0, vec![s_depleted])],
        ),
        make_frame(
            10_000_000,
            GameStateBoundary::Final,
            0,
            vec![make_actor(&base_actor, 0, 0, vec![])],
        ),
    ];
    let shp = super::observe::calculate_available_shield_hp(&req, &rep).unwrap();
    assert_eq!(shp.relative, Some(2000.0));
    assert_eq!(shp.absolute, Some(2000.0));

    // 2. Equal-time boundaries: frame at 2s updated immediately by another frame at 2s
    let s1 = GameActorShieldSummary {
        clock_basis: ntesim_core::kernel::timing::ClockDomain::World,
        id: "s1".into(),
        source: "test".into(),
        remaining_hp: 10_000,
        max_hp: 10_000,
        expires_at_us: 5_000_000,
    };
    let s_eq1 = GameActorShieldSummary {
        clock_basis: ntesim_core::kernel::timing::ClockDomain::World,
        id: "s1".into(),
        source: "test".into(),
        remaining_hp: 4000,
        max_hp: 10_000,
        expires_at_us: 10_000_000,
    };
    let s_eq2 = GameActorShieldSummary {
        clock_basis: ntesim_core::kernel::timing::ClockDomain::World,
        id: "s1".into(),
        source: "test".into(),
        remaining_hp: 2000,
        max_hp: 10_000,
        expires_at_us: 10_000_000,
    };
    rep.state_timeline = vec![
        make_frame(
            0,
            GameStateBoundary::Initial,
            0,
            vec![make_actor(&base_actor, 0, 5000, vec![s1])],
        ),
        make_frame(
            2_000_000,
            GameStateBoundary::Event { ordinal: 1 },
            0,
            vec![make_actor(&base_actor, 0, 5000, vec![s_eq1])],
        ),
        make_frame(
            2_000_000,
            GameStateBoundary::Event { ordinal: 2 },
            0,
            vec![make_actor(&base_actor, 0, 5000, vec![s_eq2])],
        ),
        make_frame(
            10_000_000,
            GameStateBoundary::Final,
            0,
            vec![make_actor(&base_actor, 0, 5000, vec![])],
        ),
    ];
    let shp = super::observe::calculate_available_shield_hp(&req, &rep).unwrap();
    assert_eq!(shp.relative, Some(3600.0));
    assert_eq!(shp.absolute, Some(3600.0));
}

fn make_pause(
    start_absolute_us: u64,
    end_absolute_us: u64,
) -> ntesim_core::kernel::timing::OwnedModePause {
    ntesim_core::kernel::timing::OwnedModePause {
        owner: ntesim_core::kernel::timing::PauseOwner {
            owner: 0,
            generation: 0,
        },
        kind: ntesim_core::kernel::timing::ModePauseKind::Cinematic,
        start_absolute_us,
        end_absolute_us,
    }
}

#[test]
fn available_shield_hp_oracle_handles_pauses_mutations_and_zero_relative() {
    let (base_req, base_rep, base_actor) = shield_fixture();
    let mut req = base_req.clone();
    req.actors = vec![req.actors[0].clone()];

    // 1. Pause-only capacity: 20s absolute trial, 10s pause ([5s, 15s]).
    // Shield 10,000 HP exists from 5s to 15s (only during the pause).
    // Absolute: 10,000 HP * 10s = 100,000 HP*s / 20s = 5,000 HP.
    // Relative: 0 unpaused seconds = 0 HP.
    let mut rep = base_rep.clone();
    rep.absolute_elapsed_us = 20_000_000;
    rep.relative_elapsed_us = 10_000_000;
    rep.timer_pauses = Some(vec![make_pause(5_000_000, 15_000_000)]);
    let s_paused = GameActorShieldSummary {
        clock_basis: ntesim_core::kernel::timing::ClockDomain::World,
        id: "s_paused".into(),
        source: "test".into(),
        remaining_hp: 10_000,
        max_hp: 10_000,
        expires_at_us: 15_000_000,
    };
    rep.state_timeline = vec![
        make_frame(
            0,
            GameStateBoundary::Initial,
            0,
            vec![make_actor(&base_actor, 0, 5000, vec![])],
        ),
        make_frame(
            5_000_000,
            GameStateBoundary::Event { ordinal: 1 },
            0,
            vec![make_actor(&base_actor, 0, 5000, vec![s_paused])],
        ),
        make_frame(
            15_000_000,
            GameStateBoundary::Event { ordinal: 2 },
            0,
            vec![make_actor(&base_actor, 0, 5000, vec![])],
        ),
        make_frame(
            20_000_000,
            GameStateBoundary::Final,
            0,
            vec![make_actor(&base_actor, 0, 5000, vec![])],
        ),
    ];
    let shp = super::observe::calculate_available_shield_hp(&req, &rep).unwrap();
    assert_eq!(shp.absolute, Some(5000.0));
    assert_eq!(shp.relative, Some(0.0));

    // 2. Capacity mutation during pause:
    // From 5s to 10s: 10,000 HP. From 10s to 15s: 6,000 HP. From 15s to 18s (unpaused): 6,000 HP.
    // Absolute: 10,000 * 5s + 6,000 * 5s + 6,000 * 3s = 50,000 + 30,000 + 18,000 = 98,000 HP*s / 20s = 4,900 HP.
    // Relative: unpaused portion is only 15s..18s (3s) with 6,000 HP -> 18,000 HP*s / 10s = 1,800 HP.
    let s_mut1 = GameActorShieldSummary {
        clock_basis: ntesim_core::kernel::timing::ClockDomain::World,
        id: "s_mut".into(),
        source: "test".into(),
        remaining_hp: 10_000,
        max_hp: 10_000,
        expires_at_us: 18_000_000,
    };
    let s_mut2 = GameActorShieldSummary {
        clock_basis: ntesim_core::kernel::timing::ClockDomain::World,
        id: "s_mut".into(),
        source: "test".into(),
        remaining_hp: 6_000,
        max_hp: 10_000,
        expires_at_us: 18_000_000,
    };
    rep.state_timeline = vec![
        make_frame(
            0,
            GameStateBoundary::Initial,
            0,
            vec![make_actor(&base_actor, 0, 5000, vec![])],
        ),
        make_frame(
            5_000_000,
            GameStateBoundary::Event { ordinal: 1 },
            0,
            vec![make_actor(&base_actor, 0, 5000, vec![s_mut1])],
        ),
        make_frame(
            10_000_000,
            GameStateBoundary::Event { ordinal: 2 },
            0,
            vec![make_actor(&base_actor, 0, 5000, vec![s_mut2])],
        ),
        make_frame(
            18_000_000,
            GameStateBoundary::Event { ordinal: 3 },
            0,
            vec![make_actor(&base_actor, 0, 5000, vec![])],
        ),
        make_frame(
            20_000_000,
            GameStateBoundary::Final,
            0,
            vec![make_actor(&base_actor, 0, 5000, vec![])],
        ),
    ];
    let shp = super::observe::calculate_available_shield_hp(&req, &rep).unwrap();
    assert_eq!(shp.absolute, Some(4900.0));
    assert_eq!(shp.relative, Some(1800.0));

    // 3. Overlapping pauses: [4s, 8s] and [6s, 10s] -> union is [4s, 10s] (6s paused, 14s unpaused in 20s absolute trial).
    // Shield 10,000 HP from 0s to 12s.
    // Overlap with [4s, 10s] is [4s, 10s] (6s paused).
    // Absolute: 10,000 * 12s = 120,000 HP*s / 20s = 6,000 HP.
    // Relative active time: 12s - 6s = 6s unpaused.
    // Relative elapsed: 20s - 6s = 14s.
    // Relative: 10,000 * 6s = 60,000 HP*s / 14s = 60,000 / 14.
    rep.relative_elapsed_us = 14_000_000;
    rep.timer_pauses = Some(vec![
        make_pause(4_000_000, 8_000_000),
        make_pause(6_000_000, 10_000_000),
    ]);
    let s_overlap = GameActorShieldSummary {
        clock_basis: ntesim_core::kernel::timing::ClockDomain::World,
        id: "s_overlap".into(),
        source: "test".into(),
        remaining_hp: 10_000,
        max_hp: 10_000,
        expires_at_us: 12_000_000,
    };
    rep.state_timeline = vec![
        make_frame(
            0,
            GameStateBoundary::Initial,
            0,
            vec![make_actor(&base_actor, 0, 5000, vec![s_overlap])],
        ),
        make_frame(
            12_000_000,
            GameStateBoundary::Event { ordinal: 1 },
            0,
            vec![make_actor(&base_actor, 0, 5000, vec![])],
        ),
        make_frame(
            20_000_000,
            GameStateBoundary::Final,
            0,
            vec![make_actor(&base_actor, 0, 5000, vec![])],
        ),
    ];
    let shp = super::observe::calculate_available_shield_hp(&req, &rep).unwrap();
    assert_eq!(shp.absolute, Some(6000.0));
    assert_eq!(shp.relative, Some(60_000.0 / 14.0));

    // 4. Switches during pause:
    let mut req_2 = base_req.clone();
    let mut a0_def = req_2.actors[0].clone();
    a0_def.slot = 0;
    let mut a1_def = req_2.actors[0].clone();
    a1_def.slot = 1;
    a1_def.character_id = "second".into();
    req_2.actors = vec![a0_def, a1_def];
    let s_sw = GameActorShieldSummary {
        clock_basis: ntesim_core::kernel::timing::ClockDomain::World,
        id: "s_sw".into(),
        source: "test".into(),
        remaining_hp: 10_000,
        max_hp: 10_000,
        expires_at_us: 20_000_000,
    };
    let a0_sw = make_actor(&base_actor, 0, 5000, vec![s_sw]);
    let a1_sw = make_actor(&base_actor, 1, 5000, vec![]);
    let mut rep_sw = base_rep.clone();
    rep_sw.absolute_elapsed_us = 20_000_000;
    rep_sw.relative_elapsed_us = 10_000_000;
    rep_sw.timer_pauses = Some(vec![make_pause(5_000_000, 15_000_000)]);
    rep_sw.state_timeline = vec![
        make_frame(
            0,
            GameStateBoundary::Initial,
            0,
            vec![a0_sw.clone(), a1_sw.clone()],
        ),
        make_frame(
            7_000_000,
            GameStateBoundary::Event { ordinal: 1 },
            1,
            vec![],
        ),
        make_frame(20_000_000, GameStateBoundary::Final, 1, vec![a0_sw, a1_sw]),
    ];
    let shp = super::observe::calculate_available_shield_hp(&req_2, &rep_sw).unwrap();
    // Actor 0 was active 0..7s:
    // 0..5s unpaused: 5s * 10,000 = 50,000
    // 5..7s paused: 2s * 10,000 = 20,000
    // Total absolute: 70,000 / 20 = 3500
    // Total relative: 50,000 / 10 = 5000
    assert_eq!(shp.absolute, Some(3500.0));
    assert_eq!(shp.relative, Some(5000.0));

    // 5. Early / zero-relative completion: relative_elapsed_us == 0, absolute_elapsed_us == 5s.
    rep.absolute_elapsed_us = 5_000_000;
    rep.relative_elapsed_us = 0;
    rep.timer_pauses = Some(vec![make_pause(0, 5_000_000)]);
    let s_zero = GameActorShieldSummary {
        clock_basis: ntesim_core::kernel::timing::ClockDomain::World,
        id: "s_zero".into(),
        source: "test".into(),
        remaining_hp: 10_000,
        max_hp: 10_000,
        expires_at_us: 5_000_000,
    };
    rep.state_timeline = vec![
        make_frame(
            0,
            GameStateBoundary::Initial,
            0,
            vec![make_actor(&base_actor, 0, 5000, vec![s_zero])],
        ),
        make_frame(
            5_000_000,
            GameStateBoundary::Final,
            0,
            vec![make_actor(&base_actor, 0, 5000, vec![])],
        ),
    ];
    let shp = super::observe::calculate_available_shield_hp(&req, &rep).unwrap();
    assert_eq!(shp.absolute, Some(10_000.0));
    assert_eq!(shp.relative, None);
}

#[test]
fn available_shield_hp_rejects_invalid_observations() {
    let (base_req, base_rep, base_actor) = shield_fixture();
    let mut req = base_req.clone();
    req.actors = vec![req.actors[0].clone()];
    let mut rep = base_rep.clone();
    rep.absolute_elapsed_us = 10_000_000;

    // Duplicate shield id
    let s_dup = GameActorShieldSummary {
        clock_basis: ntesim_core::kernel::timing::ClockDomain::World,
        id: "dup".into(),
        source: "test".into(),
        remaining_hp: 1000,
        max_hp: 1000,
        expires_at_us: 10_000_000,
    };
    rep.state_timeline = vec![
        make_frame(
            0,
            GameStateBoundary::Initial,
            0,
            vec![make_actor(&base_actor, 0, 5000, vec![s_dup.clone(), s_dup])],
        ),
        make_frame(
            10_000_000,
            GameStateBoundary::Final,
            0,
            vec![make_actor(&base_actor, 0, 5000, vec![])],
        ),
    ];
    assert!(super::observe::calculate_available_shield_hp(&req, &rep).is_err());

    // Remaining HP exceeds max HP
    let s_over = GameActorShieldSummary {
        clock_basis: ntesim_core::kernel::timing::ClockDomain::World,
        id: "over".into(),
        source: "test".into(),
        remaining_hp: 2000,
        max_hp: 1000,
        expires_at_us: 10_000_000,
    };
    rep.state_timeline = vec![
        make_frame(
            0,
            GameStateBoundary::Initial,
            0,
            vec![make_actor(&base_actor, 0, 5000, vec![s_over])],
        ),
        make_frame(
            10_000_000,
            GameStateBoundary::Final,
            0,
            vec![make_actor(&base_actor, 0, 5000, vec![])],
        ),
    ];
    assert!(super::observe::calculate_available_shield_hp(&req, &rep).is_err());

    // Active actor out of bounds
    rep.state_timeline = vec![
        make_frame(
            0,
            GameStateBoundary::Initial,
            99,
            vec![make_actor(&base_actor, 0, 5000, vec![])],
        ),
        make_frame(
            10_000_000,
            GameStateBoundary::Final,
            99,
            vec![make_actor(&base_actor, 0, 5000, vec![])],
        ),
    ];
    assert!(super::observe::calculate_available_shield_hp(&req, &rep).is_err());

    // Actor slot out of bounds
    rep.state_timeline = vec![
        make_frame(
            0,
            GameStateBoundary::Initial,
            0,
            vec![make_actor(&base_actor, 99, 5000, vec![])],
        ),
        make_frame(
            10_000_000,
            GameStateBoundary::Final,
            0,
            vec![make_actor(&base_actor, 0, 5000, vec![])],
        ),
    ];
    assert!(super::observe::calculate_available_shield_hp(&req, &rep).is_err());

    // Timeline decreasing
    rep.state_timeline = vec![
        make_frame(
            0,
            GameStateBoundary::Initial,
            0,
            vec![make_actor(&base_actor, 0, 5000, vec![])],
        ),
        make_frame(
            5_000_000,
            GameStateBoundary::Event { ordinal: 1 },
            0,
            vec![],
        ),
        make_frame(
            4_000_000,
            GameStateBoundary::Event { ordinal: 2 },
            0,
            vec![],
        ),
        make_frame(
            10_000_000,
            GameStateBoundary::Final,
            0,
            vec![make_actor(&base_actor, 0, 5000, vec![])],
        ),
    ];
    assert!(super::observe::calculate_available_shield_hp(&req, &rep).is_err());
}

#[test]
fn accumulated_shield_hp_matches_timeline_calculated_shield_hp() {
    for source in [
        include_str!("../../../../../../examples/incoming-shield-cycles.nte"),
        include_str!("../../../../../../examples/adler-continuing-energy.nte"),
    ] {
        let program =
            PreparedSourceScenario::new(source, Default::default(), &Default::default()).unwrap();
        let execution = program.run(42).unwrap();
        let timeline_shp = super::observe::calculate_available_shield_hp(
            &program.export().request,
            &execution.report,
        )
        .unwrap();
        let state_shp = execution.report.available_shield_hp;
        assert_eq!(timeline_shp, state_shp);
        let batch = completed_batch(&program, 42);
        assert_eq!(batch.available_shield_hp, timeline_shp);
    }
}
