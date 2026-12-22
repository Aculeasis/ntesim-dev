use super::*;

#[test]
fn instantaneous_completions_keep_receipts_without_rates() {
    for action in ["wait(0);", "lacrimosa skill;"] {
        let source = format!(
            "options stop=victory iteration=2 seed=42 crit=fixed;
             lacrimosa char lvl=80/80 awakening=0 talent=8,8,8 qte=8;
             target hp=1 def=0 resist%=0; active lacrimosa; {action}"
        );
        let program =
            PreparedSourceScenario::new(&source, Default::default(), &Default::default()).unwrap();
        let request = program.export().request;
        let execution = program.run_sample(42).unwrap();
        assert!(crate::trials::source::completed(&execution));
        assert!(!crate::trials::source::eligible(&execution));
        assert_eq!(execution.report.absolute_elapsed_us, 0);
        assert_eq!(
            execution.report.total_damage_dealt > 0.,
            action == "lacrimosa skill;"
        );
        let detailed = observe(&request, &execution.report, true).unwrap();
        let compact = observe_batch(completed_batch(&program, 42));
        assert_eq!(
            serde_json::to_value(&detailed).unwrap(),
            serde_json::to_value(&compact).unwrap()
        );
        assert_eq!(
            compact.bins,
            [execution.report.total_damage_exact.numerator]
        );
        let mut collector = Collector::new(request, 2).unwrap();
        collector.add_observation(detailed).unwrap();
        collector
            .add_observation(observe_batch(completed_batch(&program, 43)))
            .unwrap();
        let aggregate = collector.snapshot(0.).unwrap();
        assert!(aggregate.timeline.is_empty());
        assert!(!aggregate.game_dps_computed);
        assert_eq!(
            aggregate.metrics.damage.mean,
            execution.report.total_damage_dealt
        );
        for pair in [
            aggregate.metrics.dps,
            aggregate.metrics.eps,
            aggregate.metrics.granted_eps,
            aggregate.metrics.hps,
            aggregate.metrics.shp,
        ] {
            assert!(pair.relative.is_none() && pair.absolute.is_none());
        }
    }
}

#[test]
fn mixed_durations_include_instant_damage_in_the_first_bucket() {
    let source = "options stop=victory iteration=2 seed=44 crit=random;
        lacrimosa char lvl=80/80 awakening=0 talent=8,8,8 qte=8;
        lacrimosa add stats cr%=0.45;
        mint char lvl=80/80 awakening=0 talent=8,8,8 qte=8;
        target hp=4000 def=0 resist%=0; active lacrimosa;
        lacrimosa skill; mint swap; wait(0.1);";
    let program =
        PreparedSourceScenario::new(source, Default::default(), &Default::default()).unwrap();
    let mut collector = Collector::new(program.export().request, 2).unwrap();
    let positive = program.run_sample(44).unwrap();
    let instant = completed_batch(&program, 45);
    // Only the critical Skill defeats the target at commitment. The other
    // trial ends after the swap and before the first Nightmare tick.
    assert!(positive.report.absolute_elapsed_us > 0);
    assert_eq!(instant.absolute_elapsed_us, 0);
    let mean = (positive.report.total_damage_dealt + instant.total_damage as f64) / 2.;
    collector.add(&positive.report).unwrap();
    collector.add_observation(observe_batch(instant)).unwrap();
    let summary = collector.snapshot(0.).unwrap();
    assert!(summary.metrics.dps.relative.is_none());
    assert!(summary.metrics.dps.absolute.is_none());
    assert_eq!(summary.metrics.damage.mean, mean);
    assert_eq!(summary.timeline[0].cumulative.mean, mean);
    assert_eq!(summary.timeline.last().unwrap().cumulative.mean, mean);
}

#[test]
fn timeline_closes_only_the_longest_trial_endpoint() {
    // Seed 43 clears the opening damage threshold. Seed 44 adds a cinematic.
    // Align the fourth volley with the endpoint: 0.683165 s to Support,
    // 8 s to launch and 0.5 s of flight.
    // At 240 s the second trial also forces the grid to double in width.
    for (duration, width) in [(10_u64, 1_u64), (240, 2)] {
        let source = format!(
            "options duration={duration} iteration=2 seed=43;
             zero char lvl=80/80 start_cycle=100 awakening=0 talent=8,8,8 qte=8;
             jiuyuan char lvl=80/80 awakening=0 talent=8,8,8 qte=8;
             jiuyuan add stats cr%=0.4 cd%=1;
             target hp=10000000 def=1080 resist%=0.2; active zero;
             wait_until(.duration-9.183165); jiuyuan swap; jiuyuan skill;
             wait_until(.duration-3.5);
             if .target.hp > 9981000 {{ jiuyuan burst; }} wait(20);"
        );
        let program =
            PreparedSourceScenario::new(&source, Default::default(), &Default::default()).unwrap();
        let short = program.run_sample(43).unwrap().report;
        let long = program.run_sample(44).unwrap().report;
        let boundary = duration * 1_000_000;
        assert_eq!(short.absolute_elapsed_us, boundary);
        assert!(long.absolute_elapsed_us > boundary);
        assert!(short.hit_receipts.iter().any(|h| h.time_us == boundary));
        let request = program.export().request;
        let mut collector = Collector::new(request.clone(), 2).unwrap();
        let compact = observe_batch(completed_batch(&program, 43));
        assert_eq!(compact.bins, observe(&request, &short, true).unwrap().bins);
        collector.add_observation(compact).unwrap();
        let initial = collector.snapshot(0.).unwrap();
        assert_eq!(initial.timeline.len(), duration as usize);
        assert_eq!(
            initial.timeline.last().unwrap().cumulative.mean,
            short.total_damage_dealt
        );
        collector.add(&long).unwrap();
        let updated = collector.snapshot(0.).unwrap();
        assert_eq!(updated.bucket_seconds, width as f64);
        let hits = short.hit_receipts.iter().chain(&long.hit_receipts);
        let before: u64 = hits
            .clone()
            .filter(|h| h.time_us < boundary)
            .map(|h| h.rounded_damage)
            .sum();
        let next: u64 = hits
            .filter(|h| (boundary..boundary + width * 1_000_000).contains(&h.time_us))
            .map(|h| h.rounded_damage)
            .sum();
        let i = (duration / width) as usize;
        assert_eq!(updated.timeline[i - 1].cumulative.mean, before as f64 / 2.);
        assert_eq!(
            updated.timeline[i].dps.mean,
            next as f64 / (2 * width) as f64
        );
    }
}

#[test]
fn relative_damage_rates_keep_absolute_support_and_undefined_seeds_unavailable() {
    let source = "options duration=120 iteration=2 seed=42 crit=fixed; hotori char lvl=80/80 awakening=0 talent=1,1,1 qte=1 start_energy=120; target hp=1000000000 def=0 resist%=0; active hotori; hotori burst; wait(140);";
    let program =
        PreparedSourceScenario::new(source, Default::default(), &Default::default()).unwrap();
    let first = program.run_sample(42).unwrap();
    let mut collector = Collector::new(program.export().request, 2).unwrap();
    collector.add(&first.report).unwrap();
    let aggregate = collector.snapshot(0.).unwrap();
    assert_eq!(aggregate.metrics.duration.mean, 120.);
    assert_eq!(aggregate.metrics.absolute_duration.mean, 134.183333);
    assert_eq!(
        aggregate.metrics.dps.relative.unwrap().mean,
        first.report.total_damage_dealt / 120.
    );
    assert_eq!(
        aggregate.metrics.dps.absolute.unwrap().mean,
        first.report.total_damage_dealt / 134.183333
    );
    assert_eq!(
        aggregate.actors[0].field.relative.as_ref().unwrap().mean,
        120.
    );
    assert_eq!(
        aggregate.actors[0].field.absolute.as_ref().unwrap().mean,
        134.183333
    );

    let mut row = observe_batch(completed_batch(&program, 43));
    // Independent scalar oracle: 120000 / 120 relative seconds = 1000 DPS,
    // despite a 140-second absolute run. Different seed rates aggregate first.
    row.sample.damage = 120000.;
    row.sample.dps = ntesim_contracts::TimeBasisPair {
        relative: Some(1000.),
        absolute: Some(120000. / 140.),
    };
    row.sample.absolute_elapsed_us = 140_000_000;
    row.field_times[0].absolute = Some(140_000_000);
    row.bins.resize(
        damage_bin_count(row.sample.absolute_elapsed_us, row.bucket_us),
        0,
    );
    row.bins.fill(0);
    row.bins[135] = 120000;
    row.actors[0].insert("damage".into(), 120000.);
    row.action_damage[0] = Values::from([("attack".into(), 120000.)]);
    row.targets[0] = 120000.;
    collector.add_observation(row).unwrap();
    let aggregate = collector.snapshot(0.).unwrap();
    assert_eq!(
        aggregate.metrics.dps.relative.unwrap().mean,
        (first.report.total_damage_dealt / 120. + 1000.) / 2.
    );
    assert_eq!(
        aggregate.metrics.dps.absolute.unwrap().mean,
        (first.report.total_damage_dealt / 134.183333 + 120000. / 140.) / 2.
    );
    assert_eq!(aggregate.timeline.last().unwrap().time, 140.);
    assert!(
        aggregate
            .timeline
            .iter()
            .any(|bin| bin.time == 136. && bin.dps.mean >= 60000.)
    );
    assert!(
        (aggregate.timeline.last().unwrap().cumulative.mean - aggregate.metrics.damage.mean).abs()
            < 1e-8
    );

    let early = source.replace("hp=1000000000", "hp=1");
    let early =
        PreparedSourceScenario::new(&early, Default::default(), &Default::default()).unwrap();
    let zero = early.run_sample(42).unwrap();
    assert!(zero.report.success && zero.report.execution_completed);
    assert!(crate::trials::source::completed(&zero));
    assert!(!crate::trials::source::eligible(&zero));
    let mut collector = Collector::new(early.export().request, 2).unwrap();
    collector.add(&zero.report).unwrap();
    let mut positive = observe(
        &early.export().request,
        &early.run_sample(43).unwrap().report,
        false,
    )
    .unwrap();
    positive.sample.relative_elapsed_us = 1;
    positive.field_times[0].relative = Some(1);
    positive.sample.dps = ntesim_contracts::TimeBasisPair {
        relative: Some(positive.sample.damage / 0.000001),
        absolute: Some(positive.sample.damage / positive.sample.absolute_seconds()),
    };
    collector.add_observation(positive).unwrap();
    let aggregate = collector.snapshot(0.).unwrap();
    assert_eq!(aggregate.completed, 2);
    assert!(!aggregate.game_dps_computed);
    assert!(aggregate.metrics.dps.relative.is_none());
    assert!(aggregate.metrics.dps.absolute.is_some());
    assert!(
        aggregate.actors[0].dps.relative.is_none() && aggregate.targets[0].dps.relative.is_none()
    );
    assert!(
        aggregate
            .sources
            .iter()
            .all(|source| source.dps.relative.is_none())
    );
    assert!(
        aggregate.actors[0].dps.absolute.is_some() && aggregate.targets[0].dps.absolute.is_some()
    );
    assert!(
        aggregate
            .sources
            .iter()
            .all(|source| source.dps.absolute.is_some())
    );
    assert_eq!(aggregate.metrics.duration.min, 0.);
    assert!(aggregate.metrics.absolute_duration.mean > 0.);
}

#[test]
fn absolute_buckets_promote_on_aligned_dyadic_grids_and_preserve_shorter_totals() {
    let program = program("", "");
    let mut request = program.export().request;
    request.relative_duration_us = 120_000_000;
    let base = observe(
        &program.export().request,
        &program.run(42).unwrap().report,
        false,
    )
    .unwrap();
    use ntesim_content::simulation::analysis::{damage_bucket_us, merge_damage_bins};
    assert_eq!(damage_bucket_us(240_000_000).unwrap(), 1_000_000);
    assert_eq!(damage_bucket_us(240_000_001).unwrap(), 2_000_000);
    let mut wide = vec![(1_u128 << 53) + 1, 2, 7];
    merge_damage_bins(&mut wide).unwrap();
    assert_eq!(wide, [(1_u128 << 53) + 3, 7]);
    assert!(merge_damage_bins(&mut vec![u128::MAX, 1]).is_err());
    let make = |seed, end_us: u64, second: usize, damage| {
        let mut row = base.clone();
        row.sample.seed = seed;
        row.sample.absolute_elapsed_us = end_us;
        row.sample.relative_elapsed_us = 120_000_000;
        row.field_times[0] = ntesim_contracts::TimeBasisPair {
            relative: Some(120_000_000),
            absolute: Some(end_us),
        };
        row.sample.damage = damage;
        row.sample.dps = ntesim_contracts::TimeBasisPair {
            relative: Some(damage / 120.),
            absolute: Some(damage / (end_us as f64 / 1e6)),
        };
        row.bucket_us = 1_000_000;
        while end_us.div_ceil(row.bucket_us) > 240 {
            row.bucket_us *= 2;
        }
        row.bins = vec![0; damage_bin_count(end_us, row.bucket_us)];
        row.bins[second / (row.bucket_us as usize / 1_000_000)] = damage as u128;
        row.actors[0].insert("damage".into(), damage);
        row.action_damage[0] = Values::from([("attack".into(), damage)]);
        row.targets[0] = damage;
        row
    };
    let mut collector = Collector::new(request, 3).unwrap();
    let mut rows = vec![
        make(42, 140_000_000, 135, 120000.),
        make(43, 260_000_000, 250, 240000.),
        make(44, 600_000_000, 550, 360000.),
    ];
    for row in &rows {
        collector.add_observation(row.clone()).unwrap();
    }
    let aggregate = collector.snapshot(0.).unwrap();
    assert_eq!(aggregate.bucket_seconds, 4.);
    assert_eq!(aggregate.timeline.len(), 150);
    assert_eq!(aggregate.timeline.last().unwrap().time, 600.);
    assert_eq!(aggregate.timeline.last().unwrap().cumulative.mean, 240000.);
    assert_eq!(aggregate.metrics.dps.relative.as_ref().unwrap().mean, 2000.);
    assert_eq!(aggregate.metrics.absolute_duration.max, 600.);
    // Loading an already coarsened chunk must reproduce the incremental grid.
    for row in &mut rows {
        while row.bucket_us < 4_000_000 {
            merge_damage_bins(&mut row.bins).unwrap();
            row.bucket_us *= 2;
        }
    }
    let mut restored = Collector::new(collector.request.clone(), 3).unwrap();
    restored.add_observations(rows).unwrap();
    assert_eq!(
        serde_json::to_value(aggregate).unwrap(),
        serde_json::to_value(restored.snapshot(0.).unwrap()).unwrap()
    );
}

#[test]
fn timeline_intervals_cover_fractional_and_long_horizons_without_zero_width_bins() {
    let source = program("", "mint attack;").export().input.source;
    for (duration, bins) in [("0.1", 1), ("20.5", 21), ("260", 130)] {
        let source = source.replace("duration=10", &format!("duration={duration}"));
        let source = if duration == "0.1" {
            source.replace("mint attack;", "wait(0.01);")
        } else {
            source
        };
        let program =
            PreparedSourceScenario::new(&source, Default::default(), &Default::default()).unwrap();
        let execution = program.run(42).unwrap();
        let mut collector = Collector::new(program.export().request, 2).unwrap();
        collector.add(&execution.report).unwrap();
        let a = collector.snapshot(0.).unwrap();
        assert_eq!(a.timeline.len(), bins);
        let mut previous = 0.;
        let mut damage = 0.;
        for bin in a.timeline {
            assert!(bin.time > previous);
            damage += bin.dps.mean * (bin.time - previous);
            previous = bin.time;
        }
        assert_eq!(previous, duration.parse::<f64>().unwrap());
        assert!((damage - execution.report.total_damage_dealt).abs() < 1e-7);
    }
}

#[test]
fn victory_timeline_bounds_to_elapsed_duration_without_full_horizon_padding() {
    let source = "options stop=victory crit=fixed; mint char lvl=80/80 awakening=0 talent=1,1,1 qte=1; target hp=1000 def=0 resist%=0; active mint; while .time < .duration { mint attack; }";
    let program =
        PreparedSourceScenario::new(source, Default::default(), &Default::default()).unwrap();
    let execution = program.run(42).unwrap();
    let mut collector = Collector::new(program.export().request, 1).unwrap();
    collector.add(&execution.report).unwrap();
    let a = collector.snapshot(0.).unwrap();
    let elapsed = execution.report.absolute_elapsed_us as f64 / 1e6;
    assert!(elapsed < 100.0);
    let last_bin_time = a.timeline.last().unwrap().time;
    assert_eq!(last_bin_time, elapsed);
    assert!(a.timeline.len() < 240);
}

#[test]
fn field_time_accounting_records_exact_durations_for_two_characters_pauses_and_switches() {
    let source = "options duration=10 iteration=2 seed=42 crit=fixed;
         sakiri char lvl=80/80 awakening=0 talent=1,1,1 qte=1 start_energy=120;
         mint char lvl=80/80 awakening=0 talent=1,1,1 qte=1;
         target hp=100000000 def=0 resist%=0; active sakiri; wait(2); sakiri burst; mint swap; wait(3); wait(.duration);";
    let program =
        PreparedSourceScenario::new(source, Default::default(), &Default::default()).unwrap();
    let sample = program.run_sample(42).unwrap();
    let batch42 = completed_batch(&program, 42);
    assert_eq!(sample.report.field_times, batch42.field_times);
    assert_eq!(sample.report.field_times.len(), 2);

    let pauses = sample.report.timer_pauses.as_ref().unwrap();
    let pause_us: u64 = pauses
        .iter()
        .map(|p| p.end_absolute_us - p.start_absolute_us)
        .sum();
    assert!(
        pause_us > 0,
        "Sakiri burst must produce an Ultimate cinematic pause"
    );

    // Independently calculated times:
    // Sakiri: active from start (0) to wait(2) = 2,000,000 relative us.
    // Sakiri burst produces a cinematic pause of pause_us, credited to Sakiri.
    // Mint swap executes at relative 2,000,000 us (absolute 2,000,000 + pause_us).
    // Mint is active until the 10s duration horizon = 8,000,000 relative us and 8,000,000 absolute us.
    let sakiri_rel = sample.report.field_times[0].relative.unwrap();
    let sakiri_abs = sample.report.field_times[0].absolute.unwrap();
    let mint_rel = sample.report.field_times[1].relative.unwrap();
    let mint_abs = sample.report.field_times[1].absolute.unwrap();

    assert_eq!(sakiri_rel, 2_000_000);
    assert_eq!(sakiri_abs, 2_000_000 + pause_us);
    assert_eq!(mint_rel, 8_000_000);
    assert_eq!(mint_abs, 8_000_000);

    // Both sets reconcile with trial elapsed totals
    assert_eq!(sakiri_rel + mint_rel, sample.report.relative_elapsed_us);
    assert_eq!(sakiri_abs + mint_abs, sample.report.absolute_elapsed_us);

    let mut collector = Collector::new(program.export().request, 2).unwrap();
    let batch43 = completed_batch(&program, 43);
    assert_eq!(batch43.field_times, sample.report.field_times);
    collector.add(&sample.report).unwrap();
    collector.add_observation(observe_batch(batch43)).unwrap();
    let a = collector.snapshot(0.).unwrap();
    assert_eq!(a.actors[0].field.relative.as_ref().unwrap().mean, 2.0);
    assert_eq!(
        a.actors[0].field.absolute.as_ref().unwrap().mean,
        (2_000_000 + pause_us) as f64 / 1e6
    );
    assert_eq!(a.actors[1].field.relative.as_ref().unwrap().mean, 8.0);
    assert_eq!(a.actors[1].field.absolute.as_ref().unwrap().mean, 8.0);
    assert_eq!(
        a.actors[0].field.relative.as_ref().unwrap().mean
            + a.actors[1].field.relative.as_ref().unwrap().mean,
        a.metrics.duration.mean
    );
    assert_eq!(
        a.actors[0].field.absolute.as_ref().unwrap().mean
            + a.actors[1].field.absolute.as_ref().unwrap().mean,
        a.metrics.absolute_duration.mean
    );
}

#[test]
fn compact_observations_carry_field_times_and_validate_boundary_and_zero_relative_aggregates() {
    let source = "options duration=10 iteration=2 seed=42 crit=fixed;
         mint char lvl=80/80 awakening=0 talent=1,1,1 qte=1;
         sakiri char lvl=80/80 awakening=0 talent=1,1,1 qte=1;
         target hp=100000000 def=0 resist%=0; active mint; wait(4); sakiri swap; wait(6);";
    let program =
        PreparedSourceScenario::new(source, Default::default(), &Default::default()).unwrap();
    let sample = program.run_sample(42).unwrap();
    let batch = completed_batch(&program, 42);
    let mut collector = Collector::new(program.export().request.clone(), 3).unwrap();
    let base_row = observe_batch(batch);

    // 1. Rejection of malformed field-time pairs at observation boundary:
    // Actor count mismatch
    let mut bad_row = base_row.clone();
    bad_row.field_times.pop();
    assert!(collector.add_observation(bad_row).is_err());

    // Non-null requirement
    let mut bad_row = base_row.clone();
    bad_row.field_times[0].relative = None;
    assert!(collector.add_observation(bad_row).is_err());

    let mut bad_row = base_row.clone();
    bad_row.field_times[0].absolute = None;
    assert!(collector.add_observation(bad_row).is_err());

    // Clock ordering: relative > absolute
    let mut bad_row = base_row.clone();
    bad_row.field_times[0].relative = Some(bad_row.field_times[0].absolute.unwrap() + 1);
    assert!(collector.add_observation(bad_row).is_err());

    // Sum mismatch: relative sum != sample.relative_elapsed_us
    let mut bad_row = base_row.clone();
    bad_row.field_times[0].relative = Some(bad_row.field_times[0].relative.unwrap() + 100);
    assert!(collector.add_observation(bad_row).is_err());

    // Sum mismatch: absolute sum != sample.absolute_elapsed_us
    let mut bad_row = base_row.clone();
    bad_row.field_times[0].absolute = Some(bad_row.field_times[0].absolute.unwrap() + 100);
    assert!(collector.add_observation(bad_row).is_err());

    // 2. Parity between sample and batch observations
    let sample_row = observe(&program.export().request, &sample.report, true).unwrap();
    assert_eq!(sample_row.field_times, base_row.field_times);

    // 3. Zero-relative duration coverage and mixed seeds aggregation
    let mut zero_row = base_row.clone();
    zero_row.sample.seed = 42;
    zero_row.sample.relative_elapsed_us = 0;
    zero_row.sample.dps.relative = None;
    zero_row.sample.eps.relative = None;
    zero_row.sample.granted_eps.relative = None;
    zero_row.sample.hps.relative = None;
    zero_row.sample.shp.relative = None;
    zero_row.field_times[0].relative = Some(0);
    zero_row.field_times[1].relative = Some(0);
    collector.add_observation(zero_row).unwrap();

    let mut pos_row = base_row.clone();
    pos_row.sample.seed = 43;
    collector.add_observation(pos_row).unwrap();

    let a = collector.snapshot(0.).unwrap();
    // Mixed seeds: relative DPS unavailable
    assert!(a.metrics.dps.relative.is_none());
    assert!(a.metrics.dps.absolute.is_some());
    // Both actor field statistics are present and correctly aggregated over both seeds
    assert!(a.actors[0].field.relative.is_some());
    assert!(a.actors[0].field.absolute.is_some());
    assert!(a.actors[1].field.relative.is_some());
    assert!(a.actors[1].field.absolute.is_some());

    let actor0_rel_expected = (0.0 + 4.0) / 2.0;
    let actor0_abs_expected = (4.0 + 4.0) / 2.0;
    let actor1_rel_expected = (0.0 + 6.0) / 2.0;
    let actor1_abs_expected = (6.0 + 6.0) / 2.0;
    assert_eq!(
        a.actors[0].field.relative.as_ref().unwrap().mean,
        actor0_rel_expected
    );
    assert_eq!(
        a.actors[0].field.absolute.as_ref().unwrap().mean,
        actor0_abs_expected
    );
    assert_eq!(
        a.actors[1].field.relative.as_ref().unwrap().mean,
        actor1_rel_expected
    );
    assert_eq!(
        a.actors[1].field.absolute.as_ref().unwrap().mean,
        actor1_abs_expected
    );
}
