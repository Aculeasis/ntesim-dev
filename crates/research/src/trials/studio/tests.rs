mod admissions;
mod identity;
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
    let tail = if options == "stop=victory" {
        ""
    } else {
        "wait(.duration);"
    };
    PreparedSourceScenario::new(
        &format!("options duration=10 iteration=2 seed=42 crit=fixed {options}; mint char lvl=80/80 awakening=0 talent=1 start_energy=0; target hp=100000000 def=0 resist%=0; active mint; {rotation} {tail}"),
        Default::default(), &Default::default(),
    ).unwrap()
}

#[test]
fn timepiece_charge_is_separate_from_recovery_in_detailed_and_batch_energy() {
    use ntesim_content::simulation::GameEnergySource::{HotoriTimepiece, ReactionCharge};

    let program = PreparedSourceScenario::new(
        "options strict=false duration=9 swap_delay=200ms;
         shinku char lvl=80/80 start_cycle=100 awakening=[] talent=8;
         iroi char lvl=80/80 start_cycle=100 awakening=[] talent=8;
         hathor char lvl=80/80 awakening=[1] talent=8;
         hotori char lvl=80/80 start_energy=75 awakening=[] talent=8;
         target lvl=80 hp=1000000000 resist%=0.2 boss=true;
         active iroi;
         shinku swap; hathor swap; hotori swap; hotori attack:5; wait(.duration);",
        Default::default(),
        &Default::default(),
    )
    .unwrap();
    let run = program.run(42).unwrap();
    let detailed = observe(&run.request, &run.report, true).unwrap();
    let batch = observe_batch(completed_batch(&program, 42));
    assert_eq!(detailed.energy, batch.energy);
    // One off-field grant, then 114.699076 → 120 and three full overflows.
    // Whole pool units include the sixth unit completed by that first direct grant.
    for (source, kind, expected) in [
        (
            ReactionCharge,
            "shinku_passive1_back_charge",
            (10., 10., 0.),
        ),
        (ReactionCharge, "hotori_timepiece_charge", (40., 6., 34.)),
        (
            HotoriTimepiece,
            "hotori_timepiece_recovery",
            (54., 29., 25.),
        ),
    ] {
        assert_eq!(
            detailed.energy.get(&(3, source, kind.into())),
            Some(&expected)
        );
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
    let mut second = next.report.clone();
    second.trace.retain(|e| e.energy_grants().is_empty());
    assert!(collector.add(&second).is_err());
    assert_eq!(collector.completed(), 1);
    let mut invalid_ledger = next.report.clone();
    invalid_ledger.final_actor_states[0].overflow_energy = u64::MAX;
    invalid_ledger.state_timeline.last_mut().unwrap().actors = invalid_ledger
        .final_actor_states
        .iter()
        .map(GameActorStateDelta::from_summary)
        .collect();
    assert!(collector.add(&invalid_ledger).is_err());
    assert_eq!(collector.completed(), 1);
    assert_eq!(
        collector.snapshot(1000.).unwrap().metrics.damage.mean,
        damage
    );
    collector.add(&next.report).unwrap();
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
    let source = "options duration=10 iteration=2 seed=42 crit=fixed; iroi char lvl=80/80 awakening=0 talent=1 start_hp%=0.99; target hp=100000000 def=0 resist%=0; active iroi; iroi skill; wait(.duration);";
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
        "options stop=victory iteration=64000 seed=42 crit=fixed;
         mint char lvl=80/80 awakening=0 talent=1;
         mint add stats atk=600000000004;
         target hp=1000000000000 def=0 resist%=0; active mint; mint attack;",
        Default::default(),
        &Default::default(),
    )
    .unwrap();
    // Every seed reuses this single fixed-crit attack. Sum the integer
    // settlements independently of the observation and both accumulators.
    let detailed = program.run(42).unwrap();
    let expected = detailed
        .report
        .hit_receipts
        .iter()
        .map(|hit| u128::from(hit.rounded_damage))
        .sum::<u128>();
    assert!(expected > 0);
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
    assert_eq!(actor.action_damage["attack"], expected as f64);
    assert_eq!(actor.metrics["damage"].mean, expected as f64);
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
        let mut full = Collector::new(program.request().clone(), 3).unwrap();
        let mut lean = Collector::new(program.export().request, 3).unwrap();
        for seed in program.seed()..program.seed() + 3 {
            let mut sample = program.run(seed).unwrap();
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
            if seed == program.seed() {
                sample.report.state_timeline.clear();
                assert!(sample.report.validate_state_timeline().is_err());
            }
        }
        assert_eq!(
            serde_json::to_value(full.snapshot(0.).unwrap()).unwrap(),
            serde_json::to_value(lean.snapshot(0.).unwrap()).unwrap()
        );
    }
}

#[test]
fn mental_dps_includes_direct_hits_and_nova_across_grouped_trials() {
    let source = include_str!("../../../../../presets/studio/aurelia-nova.nte");
    let program =
        PreparedSourceScenario::new(source, Default::default(), &Default::default()).unwrap();
    let mut collector = Collector::new(program.request().clone(), 3).unwrap();
    let mut direct = 0;
    let mut nova = 0;
    let mut expected = vec![[0.; 2]; program.request().actors.len()];
    for (offset, batch) in program.run_batches(program.seed(), 3).enumerate() {
        let SourceTrialOutcome::Completed(trial) = batch.unwrap() else {
            panic!("expected successful batch")
        };
        let row = observe_batch(trial);
        let report = program.run(program.seed() + offset as u64).unwrap().report;
        let mut mental = vec![0_u128; expected.len()];
        for hit in &report.hit_receipts {
            let packet = &report.hit_metadata(hit).unwrap().packet;
            if packet.damage_kind == ntesim_core::combat::DamageKind::Mental {
                mental[hit.actor_index] += u128::from(hit.rounded_damage);
                if packet.damage_effect_id == "ntesim.reaction.nova" {
                    nova += hit.rounded_damage;
                } else {
                    direct += hit.rounded_damage;
                }
            }
        }
        let detailed = observe(program.request(), &report, true).unwrap();
        for (i, amount) in mental.into_iter().enumerate() {
            assert_eq!(row.actors[i]["mental_damage"], amount as f64);
            assert_eq!(detailed.actors[i]["mental_damage"], amount as f64);
            expected[i][0] += amount as f64 / row.sample.relative_seconds();
            expected[i][1] += amount as f64 / row.sample.absolute_seconds();
        }
        collector.add_observation(row).unwrap();
    }
    assert!(direct > 0 && nova > 0);
    for (actor, rates) in collector.snapshot(0.).unwrap().actors.iter().zip(expected) {
        assert!((actor.mental_dps.relative.as_ref().unwrap().mean - rates[0] / 3.).abs() < 1e-8);
        assert!((actor.mental_dps.absolute.as_ref().unwrap().mean - rates[1] / 3.).abs() < 1e-8);
    }
}

#[test]
fn failed_admission_keeps_detailed_evidence_at_every_offset() {
    let program = program("", "mint burst;");
    for offset in [0, 1] {
        let ObservedTrial::Failed(failure) = execute_trials(&program, offset, 2)
            .unwrap()
            .next()
            .unwrap()
            .unwrap()
        else {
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
}

#[test]
fn streaming_offsets_retain_only_the_first_replay_and_attribute_support_and_arc() {
    let insight = PreparedSourceScenario::new(
        include_str!("../../../../../presets/studio/zankou-insight.nte"),
        Default::default(),
        &Default::default(),
    )
    .unwrap();
    let full = insight.run(insight.seed()).unwrap();
    let mut trials = execute_trials(&insight, 0, 3).unwrap();
    let ObservedTrial::Sample(sample) = trials.next().unwrap().unwrap() else {
        panic!("offset zero must retain the replay");
    };
    assert_eq!(sample.report.seed, insight.seed());
    let ObservedTrial::Batch(row) = trials.next().unwrap().unwrap() else {
        panic!("subsequent successful trials must be compact");
    };
    assert_eq!(row.sample.seed, insight.seed() + 1);
    let ObservedTrial::Batch(next) = trials.next().unwrap().unwrap() else {
        panic!("missing compact sibling")
    };
    assert_eq!(
        serde_json::to_value(&next).unwrap(),
        serde_json::to_value(observe_batch(completed_batch(&insight, insight.seed() + 2))).unwrap()
    );
    assert!(trials.next().is_none());
    assert!(matches!(execute_trials(&insight, u64::MAX, 1), Err(e) if e == "seed overflow"));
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
        .filter(|((_, ability, _), _)| ability.as_ref() == "weapon:fork_BlackBook:arc")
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
        "options stop=victory iteration=2 seed=42 crit=fixed;
         mint char lvl=80/80 awakening=0 talent=1 start_energy=0;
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
        "options stop=victory iteration=2 seed=42 crit=fixed;
         zero char lvl=80/80 awakening=0 talent=1 start_cycle=100;
         mint char lvl=80/80 awakening=0 talent=1 start_cycle=0;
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

#[test]
fn source_columns_keep_zeroes_when_ordered_keys_diverge_between_trials() {
    let program = program("", "mint attack;");
    let mut collector = Collector::new(program.export().request, 3).unwrap();
    for (seed, effects) in [(42, ["a", "c"]), (43, ["a", "b"]), (44, ["b", "c"])] {
        let mut row = observe_batch(completed_batch(&program, seed));
        row.sources = effects
            .into_iter()
            .map(|id| {
                (
                    (0, "test".into(), id.into()),
                    (row.sample.damage / 2., (seed - 40) as f64),
                )
            })
            .collect();
        collector.add_observation(row).unwrap();
    }
    let snapshot = collector.snapshot(1.).unwrap();
    let hits: Vec<_> = snapshot
        .sources
        .iter()
        .map(|s| (s.effect_id.as_str(), s.hits.min, s.hits.mean))
        .collect();
    assert_eq!(
        hits,
        [("a", 0., 5. / 3.), ("b", 0., 7. / 3.), ("c", 0., 2.)]
    );
}

#[test]
fn mental_statistics_include_zero_trials_before_and_after_first_hit() {
    let program = program("", "mint attack;");
    let mut collector = Collector::new(program.export().request, 3).unwrap();
    let first = observe_batch(completed_batch(&program, 42));
    collector.add_observation(first.clone()).unwrap();
    let initial = collector.snapshot(0.).unwrap();
    assert_eq!(
        initial.actors[0].metrics["mental_damage"],
        Statistics::constant(1, 0.)
    );
    assert_eq!(
        collector.columns.actors[0].metrics["mental_damage"].capacity(),
        0
    );

    let mut second = first.clone();
    second.sample.seed = 43;
    second.actors[0].insert("mental_damage".into(), 30.);
    let mut third = first;
    third.sample.seed = 44;
    collector.add_observations(vec![second, third]).unwrap();
    let snapshot = collector.snapshot(0.).unwrap();
    let actor = &snapshot.actors[0];
    assert_eq!(
        actor.metrics["mental_damage"],
        summarize(&mut [0., 30., 0.])
    );
    assert_eq!(actor.mental_dps.relative.as_ref().unwrap().mean, 1.);
}

#[test]
fn rejected_chunks_leave_sparse_columns_and_repeated_snapshots_intact() {
    use ntesim_content::simulation::GameEnergySource;

    let program = program("", "mint attack;");
    let mut collector = Collector::new(program.export().request, 3).unwrap();
    let mut first = observe_batch(completed_batch(&program, 42));
    first.energy.clear();
    let mut second = first.clone();
    second.sample.seed = 43;
    second.actions[0].insert("special".into(), 6.);
    second.energy.insert(
        (0, GameEnergySource::MintHit, "bonus".into()),
        (12., 9., 3.),
    );
    let mut last = first.clone();
    last.sample.seed = 44;
    collector.add_observation(first).unwrap();
    let snapshot = |c: &Collector| serde_json::to_value(c.snapshot(0.).unwrap()).unwrap();
    let before = snapshot(&collector);
    for mut bad in [second.clone(), last.clone()] {
        if bad.sample.seed == 44 {
            bad.actors.clear();
        }
        assert!(
            collector
                .add_observations(vec![second.clone(), bad])
                .is_err()
        );
        assert_eq!(snapshot(&collector), before);
    }

    collector.add_observations(vec![second, last]).unwrap();
    let aggregate = collector.snapshot(0.).unwrap();
    let action = &aggregate.actors[0].actions["special"];
    assert_eq!((action.count, action.mean, action.p50), (3, 2., 0.));
    let energy = &aggregate.energy_sources[0];
    assert_eq!(
        (
            energy.energy.mean,
            energy.effective.mean,
            energy.overflow.mean
        ),
        (4., 3., 1.)
    );
    assert_eq!(
        snapshot(&collector),
        serde_json::to_value(aggregate).unwrap()
    );
}

fn crit_overcap_program() -> PreparedSourceScenario {
    PreparedSourceScenario::new(
        "options duration=4 iteration=3 strict=false seed=42;
        mint char lvl=80/80 awakening=[4] talent=1;
        mint add stats cr%=0.9;
        target hp=100000000 def=0 resist%=0; active mint; mint skill; wait(4);",
        Default::default(),
        &Default::default(),
    )
    .unwrap()
}

#[test]
fn crit_overcap_rejects_impossible_chunks_without_committing_the_prefix() {
    use ntesim_content::simulation::ExactFraction;
    let program = crit_overcap_program();
    let mut collector = Collector::new(program.export().request, 3).unwrap();
    let first = observe_batch(completed_batch(&program, 42));
    let second = observe_batch(completed_batch(&program, 43));
    let stats = second.crit_overcap[0].stats;
    assert_eq!(stats.over_hits, 2);
    assert_eq!(second.actors[0]["hits"], 2.);
    assert!(stats.over_damage > 0);
    for (hits, min, max, total) in [(1, 1, 3, 2), (2, 1, 3, 2), (2, 1, 3, 5), (2, 3, 1, 4)] {
        let mut bad = second.clone();
        let row = &mut bad.crit_overcap[0].stats;
        row.over_hits = hits;
        row.min_excess = ExactFraction::new(min, 20).unwrap();
        row.max_excess = ExactFraction::new(max, 20).unwrap();
        row.total_excess = ExactFraction::new(total, 20).unwrap();
        assert!(
            collector
                .add_observations(vec![first.clone(), bad])
                .is_err()
        );
        assert_eq!(collector.completed(), 0);
    }
    let mut bad = second.clone();
    bad.crit_overcap[0].stats.over_damage = 0;
    assert!(
        collector
            .add_observations(vec![first.clone(), bad])
            .is_err()
    );
    assert_eq!(collector.completed(), 0);
    collector.add_observations(vec![first, second]).unwrap();
    let result = collector.snapshot(0.).unwrap();
    assert_eq!(result.actors[0].crit_overcap.as_ref().unwrap().over_hits, 4);
}

#[test]
fn crit_overcap_reconciles_wide_damage_per_actor_and_against_bins() {
    let program = PreparedSourceScenario::new(
        "options duration=5 iteration=1 strict=false seed=42;
        mint char lvl=80/80 awakening=0 talent=1; mint add stats cr%=1.05 atk=4000000000000001;
        zero char lvl=80/80 awakening=0 talent=1;
        target hp=9007199254740991 def=0 resist%=0;
        active zero; zero skill; wait(2); mint skill; wait(5);",
        Default::default(),
        &Default::default(),
    )
    .unwrap();
    let mut collector = Collector::new(program.export().request, 1).unwrap();
    let row = observe_batch(completed_batch(&program, 42));
    let mint = row.crit_overcap[0];
    assert_eq!(mint.actor_damage, mint.stats.over_damage);
    assert!(row.crit_overcap[1].actor_damage > 1);
    let forged = mint.actor_damage + 1;
    assert_eq!(mint.actor_damage as f64, forged as f64);
    assert!(forged < row.bins.iter().sum::<u128>());
    let mut bad = row.clone();
    bad.crit_overcap[0].stats.over_damage = forged;
    assert!(collector.add_observation(bad.clone()).is_err());
    // Changing the matching actor total as well still contradicts the exact bins.
    bad.crit_overcap[0].actor_damage = forged;
    assert!(collector.add_observation(bad).is_err());
    collector.add_observation(row).unwrap();
    assert_eq!(
        collector.snapshot(0.).unwrap().actors[0]
            .crit_overcap
            .as_ref()
            .unwrap()
            .damage_share,
        1.
    );
}

#[test]
fn crit_overcap_reconciles_detailed_receipts() {
    let program = crit_overcap_program();
    let mut collector = Collector::new(program.export().request, 3).unwrap();
    let mut report = program.run(42).unwrap().report;
    let stats = report.crit_overcap[0];
    report.crit_overcap[0] = Default::default();
    assert!(collector.add(&report).is_err());
    report.crit_overcap[0] = stats;
    report.crit_overcap[0].over_damage -= 1;
    assert!(collector.add(&report).is_err());
    report.crit_overcap[0] = stats;
    report.crit_overcap[0].min_excess = stats.total_excess;
    report.crit_overcap[0].max_excess = stats.total_excess;
    report.crit_overcap[0].total_excess = stats.total_excess.add(stats.total_excess).unwrap();
    assert!(collector.add(&report).is_err());
    report.crit_overcap[0] = stats;
    collector.add(&report).unwrap();
}

#[test]
fn crit_overcap_pools_detailed_and_compact_hits() {
    let program = crit_overcap_program();
    let mut collector = Collector::new(program.export().request, 3).unwrap();
    let first = program.run(42).unwrap();
    let stats = first.report.crit_overcap[0];
    assert!(stats.over_hits > 0);
    collector.add(&first.report).unwrap();
    let mut row = observe_batch(completed_batch(&program, 43));
    assert_eq!(row.crit_overcap[0].stats, stats);
    collector.add_observation(row.clone()).unwrap();
    let summary = collector.snapshot(10.).unwrap();
    let excess = summary.actors[0].crit_overcap.as_ref().unwrap();
    assert_eq!(excess.over_hits, 2 * stats.over_hits);
    assert_eq!(excess.mean_excess, stats.min_excess.to_f64());
    assert_eq!(excess.damage_share, 1.);
    // Include a trial with no excess in both denominators.
    row.sample.seed = 44;
    row.crit_overcap[0].stats = ntesim_content::simulation::CritOvercap {
        eligible_hits: stats.eligible_hits,
        ..Default::default()
    };
    collector.add_observation(row).unwrap();
    let summary = collector.snapshot(10.).unwrap();
    let excess = summary.actors[0].crit_overcap.as_ref().unwrap();
    assert_eq!(excess.over_hits, 2 * stats.over_hits);
    assert_eq!(excess.eligible_hits, 3 * stats.eligible_hits);
    assert_eq!(excess.damage_share, 2. / 3.);
    assert_eq!(excess.min_excess, stats.min_excess.to_f64());
}

#[test]
fn relaxed_aggregate_counts_trials_once_and_caps_lines() {
    let program = program("strict=false", &"mint burst;\n".repeat(7));
    let mut collector = Collector::new(program.export().request, 2).unwrap();
    let first = program.run(42).unwrap();
    collector.add(&first.report).unwrap();
    let row = observe_batch(completed_batch(&program, 43));
    assert_eq!(row.rotation_warnings, first.report.rotation_warnings);
    collector.add_observation(row).unwrap();
    let result = collector.snapshot(50.).unwrap();
    assert_eq!(result.rotation_warnings.len(), 1);
    let warning = &result.rotation_warnings[0];
    assert_eq!(warning.affected_trials, 2);
    let actor = &warning.actors[0];
    assert_eq!(actor.skipped, 14);
    assert_eq!(actor.lines, [1, 2, 3, 4, 5]);
    assert!(actor.more_lines);
}
