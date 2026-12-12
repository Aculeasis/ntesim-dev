mod admissions;
mod shields;
mod time;

use super::*;
use ntesim_content::simulation::{
    CompletedSourceTrial, GameActorShieldSummary, GameActorStateDelta, GameActorStateSummary,
    GameStateBoundary, GameStateFrame, PreparedSourceScenario, SourceTrialOutcome,
};

fn completed_batch(program: &PreparedSourceScenario, seed: u64) -> CompletedSourceTrial {
    match program.run_batch(seed).unwrap() {
        SourceTrialOutcome::Completed(trial) => trial,
        SourceTrialOutcome::Failed(execution) => panic!(
            "batch seed {seed} failed: {:?}; {:?}",
            execution.diagnostic, execution.report.halt_diagnostic
        ),
    }
}

fn program(options: &str, rotation: &str) -> PreparedSourceScenario {
    PreparedSourceScenario::new(
        &format!("options duration=10 iteration=2 seed=42 crit=fixed {options}; mint char lvl=80/80 awakening=0 talent=1,1,1 qte=1 start_energy=0; target hp=100000000 def=0 resist%=0; active mint; {rotation}"),
        Default::default(), &Default::default(),
    ).unwrap()
}

#[test]
fn detailed_trial_identity_checks_incoming_schedule_and_stochastic_policy() {
    let rotation = "mint attack; wait_until(9); mint attack;";
    let fixed = program("", rotation);
    let explicit = program("", &format!("incoming mint at=5s damage=100; {rotation}"));
    let stochastic = program(
        "",
        &format!("hurt every interval=4s,6s amount=100,200 actor=mint; {rotation}"),
    );
    let other_policy = program(
        "",
        &format!("hurt every interval=4s,6s amount=200,300 actor=mint; {rotation}"),
    );
    let first = stochastic.run(42).unwrap();
    let next = stochastic.run(43).unwrap();
    assert_ne!(
        serde_json::to_value(&first.request.incoming_damage_events).unwrap(),
        serde_json::to_value(&next.request.incoming_damage_events).unwrap()
    );
    let mut fixed_collector = Collector::new(fixed.export().request, 2).unwrap();
    fixed_collector.add(&fixed.run(42).unwrap().report).unwrap();
    assert!(
        fixed_collector
            .add(&explicit.run(43).unwrap().report)
            .unwrap_err()
            .starts_with("Report identity differs")
    );
    fixed_collector.add(&fixed.run(43).unwrap().report).unwrap();

    let mut stochastic_collector = Collector::new(stochastic.export().request, 2).unwrap();
    stochastic_collector.add(&first.report).unwrap();
    assert!(
        stochastic_collector
            .add(&other_policy.run(43).unwrap().report)
            .unwrap_err()
            .starts_with("Report identity differs")
    );
    let mut edited = next.request.clone();
    edited.incoming_damage_events[0].delivered_damage += 1;
    let replay = ntesim_content::simulation::run_game_scenario_report;
    assert!(
        stochastic_collector
            .add(&replay(&edited, &Default::default()).unwrap())
            .unwrap_err()
            .starts_with("Report identity differs")
    );
    let replayed = replay(&next.request, &Default::default()).unwrap();
    assert_eq!(
        serde_json::to_value(&replayed).unwrap(),
        serde_json::to_value(&next.report).unwrap()
    );
    stochastic_collector.add(&replayed).unwrap();
    assert_eq!(stochastic_collector.completed(), 2);
}

#[test]
fn detailed_trial_identity_checks_authored_inputs_before_aggregation() {
    let blackbird = "options duration=15 seed=42 crit=fixed stamina_capacity=30 initial_stamina=30
        stamina_use_efficiency%=1 stamina_recovery_rate=0;
        blackbird char lvl=80/80 awakening=0 talent=1,1,1 qte=1 start_malice=20;
        blackbird add weapon=fork_twinbirds refine=1;
        target hp=100000000 def=0 resist%=0; active blackbird;
        blackbird dash; wait_until(5);
        if .blackbird.res.malice >= 50 { blackbird burst; }
        wait_until(10); blackbird attack;";
    let transition = blackbird.replace(
        "blackbird dash;",
        "combat blackbird at=1s leaving=true; combat blackbird at=3s leaving=false; blackbird dash;",
    );
    let parry = blackbird.replace("blackbird dash;", "blackbird dash[parry=true];");
    let baicang = "options duration=15 seed=42 crit=fixed;
        baicang char lvl=80/80 awakening=0 talent=1,1,1 qte=1;
        baicang add weapon=fork_dustbin refine=1;
        target hp=100000000 def=0 resist%=0; active baicang;
        baicang attack; wait_until(5); baicang attack;";
    let interrupt = baicang.replace(
        "active baicang;",
        "active baicang; interrupt baicang at=100ms;",
    );
    let prepare = |source: &str| {
        PreparedSourceScenario::new(source, Default::default(), &Default::default()).unwrap()
    };

    for (source, changed) in [
        (blackbird, transition),
        (blackbird, parry),
        (baicang, interrupt),
    ] {
        let program = prepare(source);
        let request = program.export().request;
        let first = program.run(42).unwrap();
        let next = prepare(&source.replace("seed=42", "seed=43"))
            .run(43)
            .unwrap();
        let wrong = prepare(&changed).run(43).unwrap();
        assert!(wrong.report.game_dps_computed);
        assert_ne!(
            wrong.report.total_damage_exact,
            next.report.total_damage_exact
        );

        let mut collector = Collector::new(request.clone(), 2).unwrap();
        let empty =
            ntesim_content::simulation::run_game_scenario_report(&request, &Default::default())
                .unwrap();
        assert!(
            collector
                .add(&empty)
                .unwrap_err()
                .starts_with("Report identity differs")
        );
        collector.add(&first.report).unwrap();
        assert!(
            collector
                .add(&wrong.report)
                .unwrap_err()
                .starts_with("Report identity differs")
        );
        collector.add(&next.report).unwrap();
        assert_eq!(collector.completed(), 2);
    }
}

#[test]
fn live_observations_reconcile_damage_energy_actions_time_and_transactional_failure() {
    let program = program("", "repeat 2 { mint attack; wait(1); }");
    let mut collector = Collector::new(program.export().request, 2).unwrap();
    let first = program.run(42).unwrap();
    collector.add(&first.report).unwrap();
    let a = collector.snapshot(1000.).unwrap();
    let damage = first.report.total_damage_dealt;
    assert_eq!(a.quality, first.report.quality);
    let mut transported = Collector::new(program.export().request, 2).unwrap();
    let row = observe(&program.export().request, &first.report, true).unwrap();
    transported.add_observation(row).unwrap();
    assert_eq!(
        serde_json::to_value(transported.snapshot(1000.).unwrap()).unwrap(),
        serde_json::to_value(&a).unwrap()
    );
    let next = program.run(43).unwrap();
    let row = observe(&program.export().request, &next.report, false).unwrap();
    let mut inconsistent = row.clone();
    inconsistent.quality = Quality::Incomplete;
    assert!(transported.add_observation(inconsistent).is_err());
    assert_eq!(transported.completed(), 1);
    transported.add_observation(row).unwrap();
    assert!(a.game_dps_computed);
    assert_eq!(a.metrics.duration.mean, 10.);
    assert_eq!(a.metrics.dps.relative.unwrap().mean, damage / 10.);
    assert_eq!(a.metrics.dps.absolute.unwrap().mean, damage / 10.);
    assert_eq!(a.metrics.hps.relative.unwrap().mean, 0.);
    assert_eq!(a.metrics.hps.absolute.unwrap().mean, 0.);
    assert_eq!(a.metrics.shp.relative.unwrap().mean, 0.);
    assert_eq!(a.metrics.shp.absolute.unwrap().mean, 0.);
    assert!(
        !collector.samples()[0]
            .shp
            .relative
            .unwrap()
            .is_sign_negative()
    );
    assert!(
        !collector.samples()[0]
            .shp
            .absolute
            .unwrap()
            .is_sign_negative()
    );
    assert_eq!(a.actors[0].field.relative.as_ref().unwrap().mean, 10.);
    assert_eq!(a.actors[0].field.absolute.as_ref().unwrap().mean, 10.);
    assert_eq!(a.actors[0].actions["attack"].mean, 2.);
    assert_eq!(a.actors[0].action_damage["attack"], damage);
    assert!((a.sources.iter().map(|s| s.damage.mean).sum::<f64>() - damage).abs() < 1e-8);
    assert!((a.timeline.last().unwrap().cumulative.mean - damage).abs() < 1e-8);
    assert_eq!(
        a.energy_sources.iter().map(|s| s.energy.mean).sum::<f64>(),
        first.report.final_actor_states[0].granted_energy as f64
    );
    let mut second = program.run(43).unwrap();
    second.report.trace.retain(|e| e.energy_grants().is_empty());
    assert!(collector.add(&second.report).is_err());
    assert_eq!(collector.completed(), 1);
    let mut invalid_ledger = program.run(43).unwrap();
    invalid_ledger.report.final_actor_states[0].overflow_energy = u64::MAX;
    invalid_ledger
        .report
        .state_timeline
        .last_mut()
        .unwrap()
        .actors = invalid_ledger
        .report
        .final_actor_states
        .iter()
        .map(GameActorStateDelta::from_summary)
        .collect();
    assert!(collector.add(&invalid_ledger.report).is_err());
    assert_eq!(collector.completed(), 1);
    assert_eq!(
        collector.snapshot(1000.).unwrap().metrics.damage.mean,
        damage
    );
    collector.add(&program.run(43).unwrap().report).unwrap();
    assert_eq!(
        collector
            .snapshot(1000.)
            .unwrap()
            .metrics
            .dps
            .relative
            .unwrap()
            .std,
        0.
    );
    assert_eq!(
        collector
            .snapshot(1000.)
            .unwrap()
            .metrics
            .dps
            .absolute
            .unwrap()
            .std,
        0.
    );
    assert!(collector.add(&first.report).is_err());
}

#[test]
fn support_statistics_use_canonical_heals_actual_duration_and_zero_activity() {
    let source = "options duration=10 iteration=2 seed=42 crit=fixed; iroi char lvl=80/80 awakening=0 talent=1,1,1 qte=1 start_hp%=0.99; target hp=100000000 def=0 resist%=0; active iroi; iroi skill;";
    let program =
        PreparedSourceScenario::new(source, Default::default(), &Default::default()).unwrap();
    let mut collector = Collector::new(program.export().request.clone(), 2).unwrap();
    let first = program.run(42).unwrap();
    assert!(first.report.execution_completed);
    let missing_hp = program.export().request.actors[0].static_stats.hp
        - program.export().request.actors[0].initial_hp;
    assert!(missing_hp > 0);
    assert_eq!(first.report.healing_receipts.len(), 1);
    let heal = &first.report.healing_receipts[0];
    assert_eq!(heal.applied, missing_hp);
    assert!(heal.excess > 0);
    collector.add(&first.report).unwrap();
    let snapshot = collector.snapshot(0.).unwrap();
    assert_eq!(snapshot.metrics.healing.mean, missing_hp as f64);
    assert_eq!(snapshot.metrics.gross_healing.mean, heal.gross as f64);
    assert_eq!(
        snapshot.metrics.excess_healing.mean,
        (heal.gross - missing_hp) as f64
    );
    assert_eq!(
        snapshot.metrics.hps.relative.unwrap().mean,
        heal.gross as f64 / 10.
    );
    assert_eq!(
        snapshot.metrics.hps.absolute.unwrap().mean,
        heal.gross as f64 / 10.
    );
    assert_eq!(
        collector.samples()[0].hps.relative.unwrap(),
        heal.gross as f64 / 10.
    );
    assert_eq!(
        collector.samples()[0].hps.absolute.unwrap(),
        heal.gross as f64 / 10.
    );
    assert_eq!(snapshot.metrics.shp.relative.unwrap().mean, 0.);
    assert_eq!(snapshot.metrics.shp.absolute.unwrap().mean, 0.);

    // Full-health overheal: gross healing contributes to HPS even with zero applied healing.
    let full_source = source.replace("start_hp%=0.99", "start_hp%=1.0");
    let full_program =
        PreparedSourceScenario::new(&full_source, Default::default(), &Default::default()).unwrap();
    let mut full_collector = Collector::new(full_program.export().request, 2).unwrap();
    let full_run = full_program.run(42).unwrap();
    assert_eq!(full_run.report.healing_receipts.len(), 1);
    let full_heal = &full_run.report.healing_receipts[0];
    assert_eq!(full_heal.applied, 0);
    assert_eq!(full_heal.excess, full_heal.gross);
    full_collector.add(&full_run.report).unwrap();
    let full_snapshot = full_collector.snapshot(0.).unwrap();
    assert_eq!(full_snapshot.metrics.healing.mean, 0.);
    assert_eq!(
        full_snapshot.metrics.excess_healing.mean,
        full_heal.gross as f64
    );
    assert_eq!(
        full_snapshot.metrics.gross_healing.mean,
        full_heal.gross as f64
    );
    assert_eq!(
        full_snapshot.metrics.hps.relative.unwrap().mean,
        full_heal.gross as f64 / 10.
    );
    assert_eq!(
        full_snapshot.metrics.hps.absolute.unwrap().mean,
        full_heal.gross as f64 / 10.
    );
    assert_eq!(
        full_collector.samples()[0].hps.relative.unwrap(),
        full_heal.gross as f64 / 10.
    );
    assert_eq!(
        full_collector.samples()[0].hps.absolute.unwrap(),
        full_heal.gross as f64 / 10.
    );

    // A separate no-healing program must still supply all support metrics as actual zeros.
    let no_heal = PreparedSourceScenario::new(
        &source.replace("iroi skill;", "wait(1);"),
        Default::default(),
        &Default::default(),
    )
    .unwrap();
    let mut collector = Collector::new(no_heal.export().request, 2).unwrap();
    collector.add(&no_heal.run(42).unwrap().report).unwrap();
    let snapshot = collector.snapshot(0.).unwrap();
    assert_eq!(snapshot.metrics.hps.relative.as_ref().unwrap().mean, 0.);
    assert_eq!(snapshot.metrics.hps.relative.as_ref().unwrap().min, 0.);
    assert_eq!(snapshot.metrics.hps.absolute.as_ref().unwrap().mean, 0.);
    assert_eq!(snapshot.metrics.gross_healing.mean, 0.);

    let shorter = PreparedSourceScenario::new(
        &source.replace("duration=10", "duration=5"),
        Default::default(),
        &Default::default(),
    )
    .unwrap();
    let mut collector = Collector::new(shorter.export().request, 2).unwrap();
    collector.add(&shorter.run(42).unwrap().report).unwrap();
    assert_eq!(
        collector
            .snapshot(0.)
            .unwrap()
            .metrics
            .hps
            .relative
            .as_ref()
            .unwrap()
            .mean,
        heal.gross as f64 / 5.
    );
    assert_eq!(
        collector
            .snapshot(0.)
            .unwrap()
            .metrics
            .hps
            .absolute
            .as_ref()
            .unwrap()
            .mean,
        heal.gross as f64 / 5.
    );
}

#[test]
fn victory_uses_real_elapsed_duration_and_failed_runs_never_enter_statistics() {
    let program = program("stop=victory", "mint attack;");
    let mut input = program.export();
    input.input.source = input.input.source.replace("hp=100000000", "hp=1");
    let program =
        PreparedSourceScenario::new(&input.input.source, Default::default(), &Default::default())
            .unwrap();
    let execution = program.run(42).unwrap();
    assert!(execution.report.absolute_elapsed_us < execution.report.relative_duration_us);
    let mut collector = Collector::new(program.export().request, 2).unwrap();
    collector.add(&execution.report).unwrap();
    let a = collector.snapshot(0.).unwrap();
    assert_eq!(
        a.metrics.duration.mean,
        execution.report.absolute_elapsed_us as f64 / 1e6
    );
    let dps_mean = a.metrics.dps.relative.as_ref().unwrap().mean;
    assert_eq!(
        dps_mean,
        execution.report.total_damage_dealt / a.metrics.duration.mean
    );
    assert_eq!(a.actors[0].dps.relative.as_ref().unwrap().mean, dps_mean);
    assert_eq!(a.targets[0].dps.relative.as_ref().unwrap().mean, dps_mean);
    assert!(
        (a.sources
            .iter()
            .map(|s| s.dps.relative.as_ref().unwrap().mean)
            .sum::<f64>()
            - dps_mean)
            .abs()
            < 1e-8
    );
    let failed = super::tests::program("", "mint burst;");
    let mut collector = Collector::new(failed.export().request, 2).unwrap();
    assert!(collector.add(&failed.run(42).unwrap().report).is_err());
    assert_eq!(collector.completed(), 0);
    assert!(collector.snapshot(0.).is_err());
}

#[test]
fn large_action_damage_means_reconcile_across_many_seeds() {
    let program = PreparedSourceScenario::new(
        "options duration=2 iteration=64000 seed=42 crit=fixed;
         mint char lvl=80/80 awakening=0 talent=1,1,1 qte=1;
         mint add stats atk=600000000004;
         target hp=1000000000000 def=0 resist%=0; active mint; mint attack;",
        Default::default(),
        &Default::default(),
    )
    .unwrap();
    let row = observe_batch(completed_batch(&program, 42));
    let trials = 64_000;
    let mut collector = Collector::new(program.export().request, trials).unwrap();
    for seed in 42..42 + trials {
        let mut row = row.clone();
        row.sample.seed = seed;
        collector.add_observation(row).unwrap();
    }
    let aggregate = collector.snapshot(0.).unwrap();
    let actor = &aggregate.actors[0];
    assert_eq!(actor.action_damage["attack"], actor.metrics["damage"].mean);
}

#[test]
fn batch_observations_preserve_full_trial_metrics_and_failure_inspection() {
    for source in [
        include_str!("../../../../../presets/native/live-control.nte"),
        include_str!("../../../../../examples/incoming-shield-cycles.nte"),
        include_str!("../../../../../examples/adler-continuing-energy.nte"),
    ] {
        let program =
            PreparedSourceScenario::new(source, Default::default(), &Default::default()).unwrap();
        let mut full = Collector::new(program.export().request.clone(), 3).unwrap();
        let mut lean = Collector::new(program.export().request, 3).unwrap();
        for seed in program.seed()..program.seed() + 3 {
            let sample = program.run(seed).unwrap();
            assert!(
                sample.report.success && sample.report.execution_completed,
                "streaming workload must complete: {:?}; {:?}",
                sample.diagnostic,
                sample.report.halt_diagnostic
            );
            let batch = completed_batch(&program, seed);
            assert!(sample.report.timer_catalog.is_some());
            sample.report.validate_state_timeline().unwrap();
            let sample_obs = super::observe(program.request(), &sample.report, true).unwrap();
            let batch_obs = observe_batch(batch);
            assert_eq!(
                serde_json::to_value(sample_obs).unwrap(),
                serde_json::to_value(&batch_obs).unwrap()
            );
            full.add(&sample.report).unwrap();
            lean.add_observation(batch_obs).unwrap();
        }
        assert_eq!(
            serde_json::to_value(full.snapshot(0.).unwrap()).unwrap(),
            serde_json::to_value(lean.snapshot(0.).unwrap()).unwrap()
        );
        let mut invalid = program.run(program.seed()).unwrap();
        invalid.report.state_timeline.clear();
        assert!(invalid.report.validate_state_timeline().is_err());
    }
    let program = program("", "mint burst;");
    for offset in [0, 1] {
        let ObservedTrial::Failed(failure) = execute_trial(&program, offset).unwrap() else {
            panic!("admission failure must remain inspectable");
        };
        assert!(failure.diagnostic.is_some());
        assert_eq!(failure.report.seed, 42 + offset);
    }
    let full = program.run(42).unwrap();
    let SourceTrialOutcome::Failed(batch) = program.run_batch(42).unwrap() else {
        panic!("failed admission must produce a detailed run");
    };
    assert!(batch.diagnostic.is_some());
    assert_eq!(
        serde_json::to_value(full).unwrap(),
        serde_json::to_value(batch).unwrap()
    );
    // Exercise both streaming paths with a full curated rotation.
    let insight = PreparedSourceScenario::new(
        include_str!("../../../../../presets/studio/zankou-insight.nte"),
        Default::default(),
        &Default::default(),
    )
    .unwrap();
    let full = insight.run(insight.seed()).unwrap();
    let ObservedTrial::Sample(sample) = execute_trial(&insight, 0).unwrap() else {
        panic!("offset zero must retain the replay");
    };
    assert_eq!(sample.report.seed, insight.seed());
    let ObservedTrial::Batch(row) = execute_trial(&insight, 1).unwrap() else {
        panic!("subsequent successful trials must be compact");
    };
    assert_eq!(row.sample.seed, insight.seed() + 1);
    assert!(matches!(execute_trial(&insight, u64::MAX), Err(e) if e == "seed overflow"));
    let batch = completed_batch(&insight, insight.seed());
    assert!(full.report.execution_completed && full.report.game_dps_computed);
    assert!(full.diagnostic.is_none());
    assert!(crate::trials::source::eligible(&full));
    let detailed = observe(insight.request(), &full.report, true).unwrap();
    assert_eq!(
        serde_json::to_value(observe_batch(batch)).unwrap(),
        serde_json::to_value(&detailed).unwrap()
    );
    admissions::assert_support_counts(&full.report, &detailed);
    assert!(
        detailed
            .action_damage
            .iter()
            .any(|damage| damage.contains_key("qte"))
    );
    let arc_damage: f64 = detailed
        .sources
        .iter()
        .filter(|((_, ability, _), _)| ability == "weapon:fork_BlackBook:arc")
        .map(|(_, (damage, _))| damage)
        .sum();
    assert!(arc_damage > 0.);
    assert_eq!(detailed.action_damage[3]["arc"], arc_damage);
    assert!(
        Collector::new(insight.export().request, 1)
            .unwrap()
            .add(&full.report)
            .is_ok()
    );
}

#[test]
fn reaction_aggregation_across_trials_and_mono_element_exclusion() {
    let mono = PreparedSourceScenario::new(
        "options duration=5 iteration=2 seed=42 crit=fixed;
         mint char lvl=80/80 awakening=0 talent=1,1,1 qte=1 start_energy=0;
         target hp=100000000 def=0 resist%=0; active mint; wait(1);",
        Default::default(),
        &Default::default(),
    )
    .unwrap();
    let mut collector = Collector::new(mono.export().request, 1).unwrap();
    let run = mono.run(42).unwrap();
    collector.add(&run.report).unwrap();
    let a = collector.snapshot(0.).unwrap();
    assert!(
        a.reactions.is_empty(),
        "mono-element party must have empty reactions"
    );

    let dual = PreparedSourceScenario::new(
        "options duration=5 iteration=2 seed=42 crit=fixed;
         zero char lvl=80/80 awakening=0 talent=1,1,1 qte=1 start_cycle=100;
         mint char lvl=80/80 awakening=0 talent=1,1,1 qte=1 start_cycle=0;
         target hp=100000000 def=0 resist%=0; active zero; mint swap; wait(3);",
        Default::default(),
        &Default::default(),
    )
    .unwrap();
    let mut dual_collector = Collector::new(dual.export().request, 2).unwrap();
    let run1 = dual.run(42).unwrap();
    let run2 = dual.run(43).unwrap();
    dual_collector.add(&run1.report).unwrap();
    dual_collector.add(&run2.report).unwrap();
    let dual_a = dual_collector.snapshot(0.).unwrap();
    assert_eq!(dual_a.reactions.len(), 1);
    assert_eq!(dual_a.reactions[0].name, "Blossom");
    assert_eq!(dual_a.reactions[0].stats.mean, 1.0);
    assert_eq!(dual_a.reactions[0].stats.min, 1.0);
    assert_eq!(dual_a.reactions[0].stats.max, 1.0);
    assert_eq!(dual_a.reactions[0].stats.std, 0.0);
}

#[test]
fn rounded_observations_sum_integer_receipts_before_conversion_for_both_rates() {
    let program = program("", "repeat 2 { mint attack; wait(1); }");
    let request = program.export().request;
    for (numerator, denominator, rounded, expected) in [(502, 5, 100, 200), (201, 2, 101, 202)] {
        let mut report = program.run(42).unwrap().report;
        assert!(report.hit_receipts.len() >= 2);
        report.hit_receipts.truncate(2);
        report.hits_settled = 2;
        for hit in &mut report.hit_receipts {
            hit.damage =
                ntesim_content::simulation::ExactFraction::new(numerator, denominator).unwrap();
            hit.rounded_damage = rounded;
        }
        report.total_damage_exact =
            ntesim_content::simulation::ExactFraction::new(expected, 1).unwrap();
        report.total_damage_dealt = expected as f64;
        let row = observe(&request, &report, false).unwrap();
        assert_eq!(row.sample.damage, expected as f64);
        assert_eq!(row.actors[0]["damage"], expected as f64);
        assert_eq!(
            row.sources.values().map(|s| s.0).sum::<f64>(),
            expected as f64
        );
        assert_eq!(row.targets.iter().sum::<f64>(), expected as f64);
        assert_eq!(row.bins.iter().sum::<u128>() as f64, expected as f64);
        assert_eq!(
            row.sample.dps.relative,
            Some(expected as f64 / row.sample.relative_seconds())
        );
        assert_eq!(
            row.sample.dps.absolute,
            Some(expected as f64 / row.sample.absolute_seconds())
        );
    }
}
