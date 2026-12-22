use super::*;

pub(super) fn source(rotation: &str) -> String {
    format!(
        "options duration=10 crit=fixed; mint char lvl=80/80 awakening=0 talent=1,1,1 qte=1 start_energy=0; target hp=100000000 def=0 resist%=0; active mint; {rotation} wait(.duration);"
    )
}

pub(super) fn request() -> Request {
    Request {
        schema_version: 1,
        seeds: vec![42, 43],
        max_events_per_run: 1000,
        max_total_events: 10000,
        max_receipt_bytes: 8 * 1024 * 1024,
    }
}

#[test]
fn relative_rates_and_zero_timer_kills_keep_raw_completion_separate_from_comparison() {
    let source = "options duration=120 crit=fixed; hotori char lvl=80/80 awakening=0 talent=1,1,1 qte=1 start_energy=120; target hp=1000000000 def=0 resist%=0; active hotori; hotori burst; wait(140);";
    let normal = batch(source, &request()).unwrap();
    assert!(normal.complete);
    assert_eq!(
        normal.mean_dps.unwrap(),
        normal
            .mean_damage
            .unwrap()
            .div(ExactFraction::new(120, 1).unwrap())
            .unwrap()
    );
    for run in &normal.runs {
        let execution = run.execution.as_ref().unwrap();
        assert_eq!(execution.report.absolute_elapsed_us, 134_183_333);
        assert_eq!(execution.report.relative_elapsed_us, 120_000_000);
    }
    let early = source.replace("hp=1000000000", "hp=1");
    let undefined = batch(&early, &request()).unwrap();
    assert!(!undefined.complete && undefined.mean_dps.is_none());
    for run in &undefined.runs {
        let execution = run.execution.as_ref().unwrap();
        assert!(execution.report.success && execution.report.execution_completed);
        assert_eq!(execution.report.relative_elapsed_us, 0);
        assert_eq!(execution.report.absolute_elapsed_us, 2_316_080);
        assert!(execution.report.total_damage_dealt > 0.);
        assert!(dps(execution).unwrap_err().contains("zero relative"));
    }
    let comparison = compare(&early, &early, &request()).unwrap();
    assert!(comparison.mean_dps_delta.is_none());
}

#[test]
fn batch_keeps_exact_native_seed_trials_and_never_averages_a_failed_prefix() {
    let source = source("mint attack;");
    let request = request();
    let report = batch(&source, &request).unwrap();
    assert!(report.complete);
    assert_eq!(report.eligible_runs, 2);
    assert_eq!(
        report.mean_dps.unwrap(),
        report
            .mean_damage
            .unwrap()
            .div(ExactFraction::new(10, 1).unwrap())
            .unwrap()
    );
    for row in &report.runs {
        let expected = request.prepare(&source).unwrap().run(row.seed).unwrap();
        assert_eq!(
            encode(row.execution.as_ref().unwrap()).unwrap(),
            encode(&expected).unwrap()
        );
    }
    let failed = batch(&source.replace("mint attack;", "mint burst;"), &request).unwrap();
    assert!(!failed.complete && failed.mean_damage.is_none());
    assert_eq!(failed.runs.len(), 2);
    assert!(
        failed.runs[0]
            .execution
            .as_ref()
            .unwrap()
            .diagnostic
            .is_some()
    );
    for batch in [&report, &failed] {
        let bytes = batch
            .runs
            .iter()
            .map(|row| encode(row).unwrap().len())
            .sum::<usize>();
        assert_eq!(batch.retained_receipt_bytes, bytes);
    }
    let mut limited = request.clone();
    limited.max_receipt_bytes = encode(&report.runs[0]).unwrap().len();
    let truncated = batch(&source, &limited).unwrap();
    assert_eq!(truncated.eligible_runs, 1);
    assert!(!truncated.complete && truncated.mean_damage.is_none() && truncated.mean_dps.is_none());
    assert_eq!(
        truncated.halt_diagnostic.as_deref(),
        Some("retained receipt budget exhausted")
    );
    limited = request.clone();
    limited.max_events_per_run = 1;
    let report = batch(&source, &limited).unwrap();
    assert!(!report.complete && report.mean_dps.is_none());
    assert!(
        report.runs[0]
            .execution
            .as_ref()
            .unwrap()
            .report
            .limit_reached
            .is_some()
    );
    limited.max_receipt_bytes = 1;
    assert!(batch(&source, &limited).unwrap().runs.is_empty());
    limited = request.clone();
    limited.max_total_events = limited.max_events_per_run;
    let report = batch(&source, &limited).unwrap();
    assert_eq!(report.runs.len(), 1);
    assert!(!report.complete && report.mean_damage.is_none());
    for source in [
        source
            .replace("duration=10", "stop=victory")
            .replace("mint attack;", "mint attack; wait(.duration + 1);"),
        source.replace("mint attack;", "while 1==1 { let x=1; }"),
    ] {
        let failed = batch(&source, &request).unwrap();
        assert!(!failed.complete && failed.eligible_runs == 0 && failed.mean_dps.is_none());
    }
    assert!(
        batch(
            &source.replace("crit=fixed", "crit=fixed mode=strict"),
            &request
        )
        .is_err()
    );
}

#[test]
fn comparisons_pair_exact_signed_deltas_and_reject_context_changes() {
    let left = source("mint attack;");
    let right = source("mint attack:2;");
    let request = request();
    let key = |script: &str| comparison_context_sha256(&request.prepare(script).unwrap()).unwrap();
    assert_eq!(key(&left), key(&right));
    assert_ne!(key(&left), key(&right.replace("def=0", "def=1")));
    let comparison = compare(&left, &right, &request).unwrap();
    assert!(comparison.complete);
    let positive = comparison.mean_damage_delta.unwrap();
    assert!(!positive.numerator.starts_with('-'));
    let reverse = compare(&right, &left, &request).unwrap();
    let negative = reverse.mean_damage_delta.unwrap();
    assert_eq!(negative.numerator, format!("-{}", positive.numerator));
    assert_eq!(negative.denominator, positive.denominator);
    assert_eq!(
        SignedFraction::difference(
            ExactFraction::new(u128::MAX, 1).unwrap(),
            ExactFraction::new(0, 1).unwrap()
        )
        .unwrap()
        .numerator,
        u128::MAX.to_string()
    );
    assert!(
        compare(&left, &right.replace("def=0", "def=1"), &request)
            .unwrap_err()
            .contains("contexts differ")
    );
    let failed = compare(&left, &source("mint burst;"), &request).unwrap();
    assert!(!failed.complete && failed.mean_damage_delta.is_none());
    assert!(failed.pairs.iter().all(|pair| pair.damage_delta.is_none()));
    let mut duplicate = request;
    duplicate.seeds = vec![42, 42];
    assert!(batch(&left, &duplicate).is_err());
}

const VICTORY: &str = include_str!("../../../tests/fixtures/source-mean-overflow.nte");

fn victory_request() -> Request {
    serde_json::from_str(include_str!(
        "../../../tests/fixtures/source-mean-overflow.json"
    ))
    .unwrap()
}

#[test]
fn exact_mean_distinguishes_final_division_from_sum_overflow() {
    let report = batch(&source("mint attack;"), &request()).unwrap();
    // The sum 1/u128::MAX fits, but halving it requires a wider denominator.
    let error = exact_mean(&report.runs, "mean_damage", |run| {
        ExactFraction::new(u128::from(run.report.seed == 42), u128::MAX)
    })
    .unwrap_err();
    assert!(error.contains("mean_damage division"));
}

#[test]
fn batch_retains_eligible_runs_and_damage_when_the_exact_dps_mean_overflows() {
    let report = batch(VICTORY, &victory_request()).unwrap();
    // Independently reduced with Python Fraction(166_000_000, relative_elapsed_us).
    // Their mean is 4518586212788469817460593129008216100000 /
    // 424584869844506678693579097877697342037. Both terms exceed u128.
    let rates = [
        (41, 83_000_000, 7_801_691),
        (42, 33_200_000, 3_120_159),
        (43, 20_750_000, 1_950_771),
        (44, 20_750_000, 1_948_781),
        (45, 166_000_000, 15_595_621),
        (46, 166_000_000, 15_592_039),
    ];
    assert_eq!(report.runs.len(), rates.len());
    assert_eq!(report.eligible_runs, rates.len());
    for (run, (seed, numerator, denominator)) in report.runs.iter().zip(rates) {
        assert!(run.eligible);
        assert_eq!(run.seed, seed);
        let rate = dps(run.execution.as_ref().unwrap()).unwrap();
        assert_eq!((rate.numerator, rate.denominator), (numerator, denominator));
    }
    assert_eq!(
        report.mean_damage,
        Some(ExactFraction::new(166, 1).unwrap())
    );
    assert!(report.mean_dps.is_none());
    assert!(!report.complete);
    assert!(
        report
            .halt_diagnostic
            .unwrap()
            .contains("mean_dps sum at seed 46")
    );
}

#[test]
fn missing_arm_means_preserve_independent_and_per_seed_deltas() {
    let request = victory_request();
    let report = compare(VICTORY, VICTORY, &request).unwrap();
    assert!(!report.complete && !report.baseline.complete && !report.candidate.complete);
    let zero = Some(SignedFraction {
        numerator: "0".into(),
        denominator: "1".into(),
    });
    assert_eq!(report.mean_damage_delta, zero);
    assert_eq!(report.mean_dps_delta, None);
    assert_eq!(report.pairs.len(), request.seeds.len());
    for (pair, seed) in report.pairs.iter().zip(&request.seeds) {
        assert_eq!(pair.seed, *seed);
        assert!(pair.eligible);
        assert_eq!(pair.damage_delta, zero);
        assert_eq!(pair.dps_delta, zero);
    }
    assert_eq!(
        report.halt_diagnostic.as_deref(),
        Some("missing baseline and candidate mean_dps operands")
    );

    let fixed = VICTORY.replace("1s + .mint.hp * 199us", "1s");
    let one_sided = compare(&fixed, VICTORY, &request).unwrap();
    assert!(one_sided.baseline.complete && !one_sided.candidate.complete);
    assert!(!one_sided.complete && one_sided.mean_dps_delta.is_none());
    assert_eq!(one_sided.mean_damage_delta, zero);
    assert_eq!(
        one_sided.halt_diagnostic.as_deref(),
        Some("missing candidate mean_dps operand")
    );
}

#[test]
fn comparisons_retain_completed_runs_when_exact_mean_delta_overflows() {
    let scenario = |wait, scale| {
        VICTORY.replace(
            "1s + .mint.hp * 199us",
            &format!("{wait}s + .mint.hp * {scale}us"),
        )
    };
    let mut request = victory_request();
    request.seeds.truncate(3);
    let report = compare(&scenario(99, 199), &scenario(111, 237), &request).unwrap();
    assert!(!report.complete);
    assert!(report.baseline.complete && report.candidate.complete);
    assert!(report.baseline.mean_dps.is_some() && report.candidate.mean_dps.is_some());
    assert_eq!(report.pairs.len(), request.seeds.len());
    assert!(
        report
            .pairs
            .iter()
            .all(|pair| pair.eligible && pair.dps_delta.is_some())
    );
    assert!(report.mean_damage_delta.is_some() && report.mean_dps_delta.is_none());
    assert!(
        report
            .halt_diagnostic
            .unwrap()
            .contains("exact comparison delta for mean_dps exceeded")
    );
}

#[test]
fn comparisons_bind_authored_incoming_laws_even_when_the_initial_samples_match() {
    let script = source("mint attack;").replace(
        "active mint;",
        "hurt every interval=20s,30s amount=1,5; active mint;",
    );
    let changed = script.replace("30s", "40s");
    let request = request();
    for source in [&script, &changed] {
        assert!(
            request
                .prepare(source)
                .unwrap()
                .export()
                .request
                .incoming_damage_events
                .is_empty()
        );
    }
    assert!(
        compare(&script, &changed, &request)
            .unwrap_err()
            .contains("contexts differ")
    );
    let other_seed = script.replace("duration=10", "duration=10 seed=999");
    assert!(compare(&script, &other_seed, &request).unwrap().complete);
}

#[test]
fn comparison_reserves_each_trial_once_against_the_remaining_budget() {
    let left = source("mint attack:8;");
    let right = source("mint attack;");
    let mut request = request();
    request.seeds = vec![42];
    let baseline = batch(&left, &request).unwrap();
    let candidate = batch(&right, &request).unwrap();
    assert!(baseline.retained_receipt_bytes > candidate.retained_receipt_bytes);
    request.max_total_events = baseline.events_charged + request.max_events_per_run;
    request.max_receipt_bytes = baseline.retained_receipt_bytes + candidate.retained_receipt_bytes;
    let paired = compare(&left, &right, &request).unwrap();
    assert!(paired.complete && paired.pairs[0].eligible);
    assert_eq!(
        paired.candidate.request.max_total_events,
        request.max_events_per_run
    );
    assert_eq!(
        paired.candidate.request.max_receipt_bytes,
        candidate.retained_receipt_bytes
    );

    request.max_total_events -= 1;
    let partial = compare(&left, &right, &request).unwrap();
    assert!(partial.baseline.complete);
    assert!(!partial.complete && partial.candidate.runs.is_empty());
    assert_eq!(partial.candidate.events_charged, 0);
    assert!(!partial.pairs[0].eligible && partial.mean_damage_delta.is_none());

    request.max_total_events += 1;
    request.max_receipt_bytes = baseline.retained_receipt_bytes;
    let exhausted = compare(&left, &right, &request).unwrap();
    assert!(exhausted.baseline.complete);
    assert_eq!(exhausted.candidate.request.max_receipt_bytes, 0);
    assert_eq!(exhausted.candidate.events_charged, candidate.events_charged);
    assert!(exhausted.candidate.runs.is_empty() && !exhausted.complete);
    assert!(exhausted.candidate.halt_diagnostic.is_some());
}

#[test]
fn a_positive_budget_too_small_for_either_arm_is_an_incomplete_comparison() {
    let script = source("mint attack;");
    let mut request = request();
    request.max_total_events = 1;
    request.max_receipt_bytes = 1;
    let partial = compare(&script, &script, &request).unwrap();
    assert!(
        !partial.complete && partial.baseline.runs.is_empty() && partial.candidate.runs.is_empty()
    );
    request.max_total_events = 0;
    assert!(compare(&script, &script, &request).is_err());
}
