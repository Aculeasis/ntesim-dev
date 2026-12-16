use crate::dsl::compiler::CompileLimits;
use crate::execution::ExecutionLimits;
use crate::simulation::{PreparedSourceScenario, SourceOccurrenceKind, SourceScenarioReport};

const PREFIX: &str = "options stop=victory iteration=1 crit=fixed; mint char lvl=80/80 awakening=0 talent=1,1,1 qte=1 start_energy=0; target hp=100000000 def=0 resist%=0; active mint;";

fn run(rotation: &str) -> SourceScenarioReport {
    run_script(&format!("{PREFIX}{rotation}"))
}

fn run_script(source: &str) -> SourceScenarioReport {
    PreparedSourceScenario::new(
        source,
        CompileLimits::default(),
        &ExecutionLimits::default(),
    )
    .unwrap()
    .run(42)
    .unwrap()
}

#[test]
fn source_input_delay_offsets_each_press_without_losing_followup_timing() {
    fn times(result: &SourceScenarioReport) -> Vec<u64> {
        assert!(
            result.report.success && result.report.execution_completed,
            "{:?}",
            result.diagnostic
        );
        super::assert_native_replay(result);
        result
            .request
            .actions
            .iter()
            .map(|command| command.timestamp_us())
            .collect()
    }

    let baseline = times(&run("mint attack:3;"));
    let shifted = vec![baseline[0], baseline[1] + 20_000, baseline[2] + 40_000];
    for rotation in [
        "mint attack; delay(20ms); mint attack; delay(20000us); mint attack;",
        "repeat 2 {mint attack; delay(0.02s);} mint attack;",
        "mint attack; delay(20ms); if .time<2 {mint attack;} else {mint skill;} delay(20ms); mint attack;",
        "mint attack; if .time<2 {delay(20ms); mint attack;} delay(20ms); mint attack;",
        "mint attack; if .time<2 {delay(20ms);} mint attack; delay(20ms); mint attack;",
    ] {
        assert_eq!(times(&run(rotation)), shifted, "{rotation}");
    }
    let configured = PREFIX.replace("stop=victory", "stop=victory input_delay=20ms");
    for rotation in [
        "mint attack; mint attack; mint attack;",
        "mint attack, attack, attack;",
        "mint attack:3;",
    ] {
        assert_eq!(
            times(&run_script(&format!("{configured}{rotation}"))),
            shifted
        );
    }
    let stacked = run_script(&format!(
        "{configured} mint attack; delay(15ms); delay(15ms); mint attack:2;"
    ));
    assert_eq!(
        times(&stacked),
        [baseline[0], baseline[1] + 50_000, baseline[2] + 70_000]
    );
    let explicit_zero = PREFIX.replace("stop=victory", "stop=victory input_delay=0ms");
    super::assert_same_combat(
        &run("mint attack:3;").report,
        &run_script(&format!("{explicit_zero} mint attack:3;")).report,
    );

    let switch = PREFIX.replace(
        "target hp",
        "zero char lvl=80/80 awakening=0 talent=1,1,1 qte=1; target hp",
    );
    let baseline = times(&run_script(&format!("{switch} mint attack; zero attack;")));
    let input_only = switch.replace("stop=victory", "stop=victory input_delay=20ms");
    assert_eq!(
        times(&run_script(&format!(
            "{input_only} mint attack; zero attack;"
        ))),
        [baseline[0], baseline[1], baseline[2] + 20_000]
    );
    let configured = input_only.replace("stop=victory", "stop=victory swap_delay=60ms");
    for rotation in [
        "mint attack; delay(5ms); zero attack;",
        "mint attack; delay(5ms); zero swap; zero attack;",
    ] {
        assert_eq!(
            times(&run_script(&format!("{configured} {rotation}"))),
            [baseline[0], baseline[1] + 65_000, baseline[2] + 85_000]
        );
    }

    let first_switch = times(&run_script(&format!("{switch} zero attack;")));
    for rotation in ["zero attack;", "zero swap; zero attack;"] {
        assert_eq!(
            times(&run_script(&format!("{configured} delay(5ms); {rotation}"))),
            [first_switch[0] + 5_000, first_switch[1] + 25_000]
        );
    }
}

#[test]
fn source_delayed_press_uses_settled_state_and_stops_before_admission() {
    let prefix = PREFIX.replace("start_energy=0", "start_energy=0 start_hp=1000");
    let source = prefix.replace(
        "active mint",
        "incoming mint at=6.18 damage=100; active mint",
    );
    let result = run_script(&format!(
        "{source} mint skill; wait_until(6.175); if .mint.hp==1000 {{delay(20ms); mint skill;}} else {{mint attack;}}
        if .mint.hp!=900 {{let assertion_failure=1/0;}}"
    ));
    assert!(
        result.report.success && result.report.execution_completed,
        "{:?}",
        result.diagnostic
    );
    let Some(crate::simulation::GameActionCommand::InvokeAbility {
        timestamp_us,
        ability_id,
        ..
    }) = result.request.actions.last()
    else {
        panic!("expected the previously selected Skill");
    };
    assert_eq!(
        (*timestamp_us, ability_id.as_str()),
        (6_195_000, "GA_Mint019_Skill")
    );
    super::assert_native_replay(&result);

    let horizon = PREFIX.replace("stop=victory", "duration=10ms");
    let result = run_script(&format!("{horizon} delay(20ms); mint attack;"));
    assert!(result.report.success && result.report.execution_completed);
    assert_eq!(result.report.absolute_elapsed_us, 10_000);
    assert!(result.request.actions.is_empty());
    assert_eq!(
        result.report.input_time.intervals[0].cause,
        crate::simulation::GameTimeCause::InputDelay
    );
    super::assert_native_replay(&result);
}

#[test]
fn source_delay_requires_a_following_input_and_wait_keeps_its_idle_tail() {
    for suffix in [
        "",
        "wait(1);",
        "let x=.time; mint attack;",
        "for let i=0; i<1; i=i+1 {mint attack;}",
        "repeat floor(.time) {} mint attack;",
        "for i in 0..floor(.time) {} mint attack;",
        "for i in floor(.time)..0 {} mint attack;",
        "if .time>0 {} mint attack;",
        "if .time>0 {if 0 {mint attack;}} mint attack;",
        "if .time<0 {repeat 1 {break;}} mint attack;",
        "if .time<0 {for i in 0..9007199254740991 {if i<0 {mint attack;}}} mint attack;",
        "while .time<0 {} mint attack;",
        "if .time<0 {wait(1);} mint attack;",
    ] {
        let result = run(&format!("mint attack; delay(20ms); {suffix}"));
        assert!(!result.report.execution_completed, "{suffix}");
        let diagnostic = result.diagnostic.as_ref().unwrap();
        assert_eq!(diagnostic.loc, result.occurrences[1].loc);
        assert!(
            diagnostic
                .message
                .contains("requires a following player input")
        );
        super::assert_native_replay(&result);
    }
    for ending in ["", "continue;"] {
        let result = run(&format!(
            "let x=0; for let i=0; x<1; x=x+1 {{delay(20ms); {ending}}} mint attack;"
        ));
        assert!(!result.report.execution_completed);
        assert!(result.request.actions.is_empty());
        assert_eq!(
            result.diagnostic.as_ref().unwrap().loc,
            result.occurrences[0].loc
        );
        super::assert_native_replay(&result);
    }
    for pass in [
        "delay(20ms); repeat (0 && .time) {}",
        "delay(20ms); for i in 0..(0 && .time) {}",
        "delay(20ms); if 0 && .time {wait(1);}",
        "delay(20ms); if .time<0 {mint attack;}",
        "for let i=0; i<1; i=i+1 {delay(20ms); break;}",
    ] {
        let result = run(&format!("{pass} mint attack;"));
        assert!(result.report.execution_completed, "{pass}");
        assert_eq!(result.request.actions[0].timestamp_us(), 20_000);
        super::assert_native_replay(&result);
    }
    let baseline = run("mint attack;");
    let waited = run("mint attack; wait(2s);");
    assert_eq!(
        waited.report.absolute_elapsed_us,
        baseline.report.absolute_elapsed_us + 2_000_000
    );
    super::assert_native_replay(&waited);
}

#[test]
fn live_field_diagnostics_identify_the_unsupported_path_in_editor_coordinates() {
    for field in [".not_a_field", ".mint.no_such_resource"] {
        let source = format!("# 🧪\r\n{PREFIX}\r\nwait({field});");
        let result = run_script(&source);
        let diagnostic = result.diagnostic.as_ref().unwrap();
        assert!(diagnostic.message.contains(field));
        assert_eq!((diagnostic.loc.line, diagnostic.loc.column), (3, 6));
        let offset = source.find(field).unwrap();
        assert_eq!(
            diagnostic.loc.offset,
            source[..offset].encode_utf16().count()
        );
        assert_eq!(diagnostic.loc.length, field.len());
        super::assert_native_replay(&result);
    }
}

#[test]
fn source_loops_use_native_recovery_and_keep_continuing_combat_state() {
    let result = run(
        "let n=0; repeat 2 {mint attack:5; n=n+1; wait(1);} if n==2 && 0.1+0.2==0.3 {mint skill;}",
    );
    assert!(result.report.success, "{:?}", result.diagnostic);
    assert_eq!(
        result
            .occurrences
            .iter()
            .filter(|o| o.kind == SourceOccurrenceKind::Action)
            .count(),
        11
    );
    assert_eq!(result.action_locations.len(), result.request.actions.len());
    let direct =
        crate::simulation::run_game_scenario_report(&result.request, &ExecutionLimits::default())
            .unwrap();
    let actual = serde_json::to_value(&result.report).unwrap();
    let replay = serde_json::to_value(direct).unwrap();
    for (key, value) in actual.as_object().unwrap() {
        assert!(value == &replay[key], "replay field {key} differs");
    }
}

#[test]
fn source_live_time_branch_and_energy_gate_compose_in_one_trial() {
    let result = run(
        "repeat 2 {mint attack; wait_for_energy(1); if .time>0 && .actor.energy>=1 {wait(0.1+0.2);} else {wait(9);} }",
    );
    assert!(
        result.report.success && result.report.execution_completed,
        "{:?}",
        result.diagnostic
    );
    assert_eq!(result.occurrences.len(), 6);
    assert_eq!(
        result.occurrences[2].completed_us.unwrap() - result.occurrences[2].started_us,
        300_000
    );
    assert_eq!(
        result.occurrences[5].completed_us.unwrap() - result.occurrences[5].started_us,
        300_000
    );
}

#[test]
fn source_sparse_waits_do_not_create_polls_and_empty_live_loops_fail() {
    let result = run("wait_until(19); if .time==19 {wait(0); wait(1);}");
    assert!(result.report.success && result.report.execution_completed);
    assert_eq!(result.report.total_events_processed, 0);
    use crate::simulation::GameTimeCause;
    let intervals = &result.report.input_time.intervals;
    assert_eq!(intervals.len(), 2);
    assert_eq!(intervals[0].cause, GameTimeCause::WaitUntil);
    assert_eq!(intervals[0].duration_us, 19_000_000);
    assert_eq!(intervals[1].cause, GameTimeCause::AuthoredWait);
    assert_eq!(intervals[1].duration_us, 1_000_000);
    result.report.input_time.validate(20_000_000).unwrap();
    crate::simulation::tests::assert_native_replay(&result);
    let result = run("while .time<1 {}");
    assert!(!result.report.success && !result.report.execution_completed);
    crate::simulation::tests::assert_native_replay(&result);
    let diagnostic = result.diagnostic.unwrap();
    assert_eq!(
        diagnostic.code,
        crate::dsl::validation::DiagnosticCode::WorkLimit
    );
    assert_eq!(result.failure_context.unwrap().occurrence_index, 0);
    assert!(diagnostic.message.contains("budget"));
    assert!(diagnostic.message.contains("limit 60000 operations"));
    assert!(
        diagnostic
            .message
            .contains("independent of simulated combat time")
    );
    assert!(diagnostic.loc.length > 0);
}

#[test]
fn source_failure_export_stops_continuing_effects_and_rejects_invalid_boundaries() {
    let source = "options duration=30 crit=random; # 😀\n\
        jiuyuan char lvl=80/80 awakening=0 talent=1,1,1 qte=1;\
        target hp=100000000 def=0 resist%=0; active jiuyuan;\
        jiuyuan skill; let n=1/(.actor.energy-.actor.energy);";
    let result = PreparedSourceScenario::new(source, Default::default(), &Default::default())
        .unwrap()
        .run(42)
        .unwrap();
    assert!(!result.report.success && !result.report.execution_completed);
    assert!(result.report.pending_events > 0);
    assert!(result.report.absolute_elapsed_us < 30_000_000);
    crate::simulation::tests::assert_native_replay(&result);
    let halt = result.request.source_halt.as_ref().unwrap();
    assert_eq!(Some(&halt.diagnostic), result.diagnostic.as_ref());
    assert_eq!(Some(&halt.context), result.failure_context.as_ref());
    for variant in 0..6 {
        let mut request = result.request.clone();
        let halt = request.source_halt.as_mut().unwrap();
        match variant {
            0 => request.source_exhausted = true,
            1 => halt.time_us = request.relative_duration_us + 1,
            2 => halt.kind = crate::simulation::GameSourceHaltKind::Pending,
            3 => halt.context.command_index = Some(0),
            4 => halt.diagnostic.loc.length = 0,
            _ => halt.time_us = 0,
        }
        assert!(
            crate::simulation::run_game_scenario_report(&request, &Default::default()).is_err(),
            "variant {variant}"
        );
    }
}

#[test]
fn unresolved_energy_wait_remains_incomplete() {
    let result = run_script(&format!(
        "{} wait_for_energy(100); mint burst;",
        PREFIX.replace("stop=victory", "duration=20")
    ));
    assert!(result.report.success);
    assert!(!result.report.execution_completed);
    let message = &result.diagnostic.as_ref().unwrap().message;
    assert!(
        message.contains("mint reached the time limit at 20s"),
        "{message}"
    );
    assert!(
        message.contains("0 energy, 100 required (100 missing)"),
        "{message}"
    );
    assert!(result.report.hit_receipts.is_empty());
    assert_eq!(result.occurrences.len(), 1);
    assert_eq!(result.occurrences[0].completed_us, None);
    crate::simulation::tests::assert_native_replay(&result);
    assert_eq!(
        result.diagnostic.unwrap().code,
        crate::dsl::validation::DiagnosticCode::EnergyGate
    );
    assert_eq!(result.failure_context.unwrap().occurrence_index, 0);
    result.report.input_time.validate(20_000_000).unwrap();
}

#[test]
fn source_short_circuits_and_live_arithmetic_failure_retains_source() {
    let result = run(
        "# 😀\r\nif 0 && .missing {mint burst;} if 1 || .missing {mint attack;} let n=1/(.actor.energy-.actor.energy); mint skill;",
    );
    assert!(!result.report.success);
    crate::simulation::tests::assert_native_replay(&result);
    assert_eq!(result.occurrences.len(), 1);
    let diagnostic = result.diagnostic.unwrap();
    assert_eq!(
        diagnostic.code,
        crate::dsl::validation::DiagnosticCode::Arithmetic
    );
    assert_eq!(result.failure_context.unwrap().occurrence_index, 1);
    let slash = result.source.find("1/(").unwrap() + 1;
    assert_eq!(
        diagnostic.loc.offset,
        result.source[..slash].encode_utf16().count()
    );
    assert_eq!(diagnostic.loc.length, 1);
    assert_eq!(diagnostic.loc.line, 2);
    let line_start = result.source[..slash].rfind('\n').unwrap() + 1;
    assert_eq!(
        diagnostic.loc.column,
        result.source[line_start..slash].encode_utf16().count() + 1
    );
    assert!(diagnostic.message.contains("zero"));
    assert!(diagnostic.loc.offset > PREFIX.len());
    assert_eq!(
        result.source,
        format!(
            "{PREFIX}# 😀\r\nif 0 && .missing {{mint burst;}} if 1 || .missing {{mint attack;}} let n=1/(.actor.energy-.actor.energy); mint skill;"
        )
    );
}

#[test]
fn source_seed_branches_read_settled_hits_without_consuming_randomness() {
    let prefix = PREFIX.replace("crit=fixed", "crit=random") + "mint add stats cr%=0.45;";
    let probe = PreparedSourceScenario::new(
        &(prefix.clone() + "mint attack;"),
        Default::default(),
        &ExecutionLimits::default(),
    )
    .unwrap();
    let samples = (0..8)
        .map(|seed| {
            let result = probe.run(seed).unwrap();
            (
                seed,
                result.report.final_target_states[0].hp_current,
                result.report.rng,
            )
        })
        .collect::<Vec<_>>();
    let min = samples.iter().min_by_key(|(_, hp, _)| hp).unwrap();
    let max = samples.iter().max_by_key(|(_, hp, _)| hp).unwrap();
    assert!(min.1 < max.1);
    let threshold = min.1 + (max.1 - min.1) / 2 + 1;
    let source = format!(
        "{prefix}mint attack; if .target.hp<{threshold} {{wait(0.1);}} else {{wait(0.2);}}"
    );
    let program =
        PreparedSourceScenario::new(&source, Default::default(), &ExecutionLimits::default())
            .unwrap();
    for (sample, delay) in [(min, 100_000), (max, 200_000)] {
        let result = program.run(sample.0).unwrap();
        assert!(result.report.success);
        let branch = &result.occurrences[1];
        assert_eq!(branch.completed_us.unwrap() - branch.started_us, delay);
        assert_eq!(result.report.rng, sample.2);
    }
}

#[test]
fn source_admission_failure_keeps_the_repeated_occurrence_and_stops() {
    let result = run("repeat 2 {mint skill;} mint attack;");
    assert!(!result.report.success && !result.report.execution_completed);
    crate::simulation::tests::assert_native_replay(&result);
    assert_eq!(result.occurrences.len(), 2);
    assert_eq!(result.occurrences[0].loc, result.occurrences[1].loc);
    assert_eq!(result.occurrences[1].index, 1);
    assert_eq!(result.occurrences[1].completed_us, None);
    let diagnostic = result.diagnostic.unwrap();
    assert_eq!(diagnostic.loc, result.occurrences[1].loc);
    assert_eq!(
        diagnostic.code,
        crate::dsl::validation::DiagnosticCode::Admission
    );
    let context = result.failure_context.unwrap();
    assert_eq!(
        (context.occurrence_index, context.command_index),
        (1, Some(1))
    );
    assert!(matches!(
        result.report.rejected_action.as_ref().unwrap().reason,
        crate::simulation::GameAdmissionReason::Cooldown { .. }
    ));
    assert_eq!(result.report.rejected_action.unwrap().command_index, 1);
    let empty = run("mint burst;");
    crate::simulation::tests::assert_native_replay(&empty);
    assert_eq!(
        empty.diagnostic.unwrap().code,
        crate::dsl::validation::DiagnosticCode::Admission
    );
    assert!(matches!(
        empty.report.rejected_action.unwrap().reason,
        crate::simulation::GameAdmissionReason::Energy { available: 0, .. }
    ));
    assert_eq!(empty.report.absolute_elapsed_us, 0);
    assert!(empty.report.input_time.intervals.is_empty());
}

#[test]
fn source_native_plunge_deadlines_preserve_profiles_and_continuing_resources() {
    let source = "options stop=victory crit=fixed;
        chaos char lvl=80/80 awakening=0 talent=1,1,1 qte=1 start_energy=0;
        target hp=1000000 def=1080 resist%=0; active chaos;
        chaos plunge[airtime=600ms,height_bonus%=1/2]:2;";
    let result =
        PreparedSourceScenario::new(source, Default::default(), &ExecutionLimits::default())
            .unwrap()
            .run(42)
            .unwrap();
    assert!(
        result.report.success && result.report.execution_completed,
        "{:?}",
        result.diagnostic
    );
    assert_eq!(result.report.hits_settled, 2);
    assert_eq!(result.request.plunge_inputs.len(), 2);
    assert_eq!(result.report.final_actor_states[0].energy, 4);
    assert!(result.occurrences[1].started_us > 600_000);
}

#[test]
fn source_implicit_switches_use_native_support_and_retain_occurrence_ownership() {
    let source = "options stop=victory crit=fixed;
        mint char lvl=80/80 awakening=0 talent=1,1,1 qte=1 start_energy=0 start_cycle=100;
        zero char lvl=80/80 awakening=0 talent=1,1,1 qte=1 start_energy=0 start_cycle=100;
        target hp=100000000 def=1080 resist%=0; active mint;
        repeat 2 {mint attack; zero attack; wait(2);}";
    let result =
        PreparedSourceScenario::new(source, Default::default(), &ExecutionLimits::default())
            .unwrap()
            .run(42)
            .unwrap();
    assert!(
        result.report.success && result.report.execution_completed,
        "{:?}",
        result.diagnostic
    );
    assert_eq!(
        result
            .request
            .actions
            .iter()
            .filter(|command| matches!(
                command,
                crate::simulation::GameActionCommand::SwitchActor { .. }
            ))
            .count(),
        3
    );
    assert!(result.report.hit_receipts.iter().any(|hit| {
        result
            .report
            .hit_metadata(hit)
            .unwrap()
            .action
            .ability_id
            .ends_with("QTE")
    }));
    for occurrence in &result.occurrences {
        for index in &occurrence.command_indices {
            assert_eq!(result.action_locations[*index], occurrence.loc);
        }
    }
}

#[test]
fn source_action_and_native_event_limits_retain_the_completed_prefix() {
    let source = format!("{PREFIX}while 1 {{mint attack;}}");
    let program = PreparedSourceScenario::new(
        &source,
        CompileLimits {
            max_steps: 1000,
            max_actions: 2,
        },
        &ExecutionLimits::default(),
    )
    .unwrap();
    let result = program.run(42).unwrap();
    assert!(!result.report.success && !result.report.execution_completed);
    crate::simulation::tests::assert_native_replay(&result);
    assert_eq!(result.occurrences.len(), 2);
    assert!(
        result
            .occurrences
            .iter()
            .all(|occurrence| occurrence.completed_us.is_some())
    );
    let diagnostic = result.diagnostic.unwrap();
    assert_eq!(
        diagnostic.code,
        crate::dsl::validation::DiagnosticCode::ActionLimit
    );
    assert!(diagnostic.message.contains("limit 2 inputs"));
    assert_eq!(result.failure_context.unwrap().occurrence_index, 2);
    let source = format!("{PREFIX}mint attack;");
    let program = PreparedSourceScenario::new(
        &source,
        Default::default(),
        &ExecutionLimits {
            max_events: 1,
            ..Default::default()
        },
    )
    .unwrap();
    let result = program.run(42).unwrap();
    assert!(!result.report.success && !result.report.execution_completed);
    assert_eq!(result.report.total_events_processed, 1);
    crate::simulation::tests::assert_native_replay(&result);
    assert_eq!(result.occurrences[0].completed_us, None);
    let diagnostic = result.diagnostic.unwrap();
    assert_eq!(
        diagnostic.code,
        crate::dsl::validation::DiagnosticCode::EventLimit
    );
    assert!(diagnostic.message.contains("limit 1 events processed"));
    assert_eq!(result.failure_context.unwrap().occurrence_index, 0);
    assert_eq!(
        result.report.limit_reached,
        Some(crate::simulation::GameExecutionLimit::EventCount { limit: 1 })
    );
    let mut corrupted = result.request.clone();
    corrupted.source_halt.as_mut().unwrap().kind =
        crate::simulation::GameSourceHaltKind::EventLimit { limit: 2 };
    assert!(crate::simulation::run_game_scenario_report(&corrupted, &Default::default()).is_err());

    // An event budget can also stop autonomous work during a final wait.
    let source = "options duration=30; jiuyuan char lvl=80/80 awakening=0 talent=1,1,1 qte=1; target hp=100000000 def=0 resist%=0; active jiuyuan; jiuyuan skill;";
    let prefix = PreparedSourceScenario::new(
        &format!("{source} let n=1/(.actor.energy-.actor.energy);"),
        Default::default(),
        &Default::default(),
    )
    .unwrap()
    .run(42)
    .unwrap();
    let limit = prefix.report.total_events_processed as u64 + 1;
    // Choose a budget after the cast completes but before all continuing ticks.
    let result = PreparedSourceScenario::new(
        &format!("{source} wait(30);"),
        Default::default(),
        &ExecutionLimits {
            max_events: limit,
            ..Default::default()
        },
    )
    .unwrap()
    .run(42)
    .unwrap();
    assert!(matches!(
        result.report.limit_reached,
        Some(crate::simulation::GameExecutionLimit::EventCount { .. })
    ));
    assert!(!result.report.success);
    crate::simulation::tests::assert_native_replay(&result);
}

#[test]
fn source_gap_length_does_not_increase_scheduler_work() {
    let counts = [1, 599].map(|gap| {
        let source = format!("options stop=victory; mint char lvl=80/80 awakening=0 talent=1,1,1 qte=1; target hp=1000 def=0 resist%=0; active mint; wait_until({gap}); if .time=={gap} {{wait(0);}}");
        let result = PreparedSourceScenario::new(&source, Default::default(), &ExecutionLimits::default()).unwrap().run(42).unwrap();
        assert!(result.report.success && result.report.execution_completed);
        result.report.total_events_processed
    });
    assert_eq!(counts, [0, 0]);
}

#[test]
fn source_command_budget_retains_an_admitted_implicit_switch_prefix() {
    let source =
        format!("{PREFIX}zero char lvl=80/80 awakening=0 talent=1,1,1 qte=1; zero attack;");
    let program = PreparedSourceScenario::new(
        &source,
        CompileLimits {
            max_actions: 1,
            ..Default::default()
        },
        &Default::default(),
    )
    .unwrap();
    let result = program.run(42).unwrap();
    crate::simulation::tests::assert_native_replay(&result);
    assert!(!result.report.success && !result.report.execution_completed);
    let diagnostic = result.diagnostic.unwrap();
    assert_eq!(
        diagnostic.code,
        crate::dsl::validation::DiagnosticCode::ActionLimit
    );
    assert!(diagnostic.message.contains("limit 1 native commands"));
    let context = result.failure_context.unwrap();
    assert_eq!((context.occurrence_index, context.command_index), (0, None));
    assert_eq!(result.occurrences[0].command_indices, [0]);
    assert_eq!(result.request.actions.len(), 1);
    assert!(matches!(
        result.request.actions[0],
        crate::simulation::GameActionCommand::SwitchActor { .. }
    ));
    assert_eq!(result.report.final_buff_state.active_actor_index, 1);
    assert!(result.report.rejected_action.is_none());
}

#[test]
fn source_idle_warnings_use_contiguous_time_and_coalesce_source_occurrences() {
    use crate::simulation::GameTimeCause;
    for (rotation, expected) in [
        ("wait(4.999999);", None),
        ("repeat 2 {wait(2.5);}", Some(5_000_000)),
        ("repeat 4 {wait(2.5); mint attack;}", None),
    ] {
        let result = run(rotation);
        assert!(result.report.success && result.report.execution_completed);
        let warnings = &result.report.input_time.warnings;
        let wait = warnings
            .iter()
            .find(|warning| warning.cause == GameTimeCause::AuthoredWait);
        assert_eq!(wait.map(|warning| warning.total_duration_us), expected);
        if let Some(wait) = wait {
            assert_eq!(
                (wait.episodes, wait.longest_duration_us, wait.first_start_us),
                (1, 5_000_000, 0)
            );
        }
        assert!(warnings.len() <= 2);
        crate::simulation::tests::assert_native_replay(&result);
    }
}

#[test]
fn compile_rejects_invalid_constant_hold_and_tracks_reseeded_incoming_locations() {
    for bad in [
        "options duration=1; aurelia char lvl=80/80 awakening=0 talent=1,1,1 qte=1; target hp=1000000 def=0 resist%=0; active aurelia; aurelia attack[hold=-1];",
        "options duration=1; aurelia char lvl=80/80 awakening=0 talent=1,1,1 qte=1; target hp=1000000 def=0 resist%=0; active aurelia; aurelia attack[hold=true];",
    ] {
        assert!(
            crate::simulation::PreparedSourceScenario::new(
                bad,
                Default::default(),
                &Default::default()
            )
            .is_err()
        );
    }

    let source = "options duration=1 seed=1;
        mint char lvl=80/80 awakening=0 talent=1,1,1 qte=1;
        target hp=10000000 def=0 resist%=0;
        active mint;
        incoming mint at=500ms damage=10;
        hurt every interval=200ms,800ms amount=1;
        wait(1);";
    let program = crate::simulation::PreparedSourceScenario::new(
        source,
        Default::default(),
        &Default::default(),
    )
    .unwrap();
    for seed in [1, 2, 7, 42] {
        let rep = program.run(seed).unwrap();
        assert_eq!(
            rep.incoming_damage_locations.len(),
            rep.request.incoming_damage_events.len()
        );
        for (i, ev) in rep.request.incoming_damage_events.iter().enumerate() {
            let expected_line = if ev.delivered_damage == 10 { 5 } else { 6 };
            assert_eq!(rep.incoming_damage_locations[i].line, expected_line);
        }
    }
}

#[test]
fn timed_rotation_exhaustion_preserves_the_prefix_and_excludes_the_seed() {
    use crate::dsl::validation::DiagnosticCode;
    use crate::simulation::SourceTrialOutcome;

    for options in ["duration=20", "stop=time duration=20"] {
        let source = format!(
            "{}\nwait(19.999999);",
            PREFIX.replace("stop=victory", options)
        );
        let program =
            PreparedSourceScenario::new(&source, Default::default(), &Default::default()).unwrap();
        let SourceTrialOutcome::Failed(result) = program.run_batch(42).unwrap() else {
            panic!("an early rotation must not contribute to statistics")
        };
        let report = &result.report;
        assert!(!report.success && !report.execution_completed);
        assert!(result.request.source_exhausted && report.rejected_action.is_none());
        assert_eq!(report.absolute_elapsed_us, 19_999_999);
        let diagnostic = result.diagnostic.as_ref().unwrap();
        assert_eq!(diagnostic.code, DiagnosticCode::RotationEnded);
        assert_eq!(diagnostic.loc.line, 2);
        assert!(diagnostic.message.contains("19.999999s of 20s"));
        assert!(diagnostic.message.contains("0.000001s remaining"));
        assert_eq!(result.failure_context.as_ref().unwrap().occurrence_index, 1);
        super::assert_native_replay(&result);
    }
    let timed = |rotation: &str| {
        run_script(&format!(
            "{}{rotation}",
            PREFIX.replace("stop=victory", "duration=20")
        ))
    };
    let empty = timed("if .mint.burst.ready {mint burst;}");
    assert_eq!(
        empty.diagnostic.unwrap().code,
        DiagnosticCode::RotationEnded
    );
    assert_eq!(empty.report.absolute_elapsed_us, 0);
    for rotation in ["wait(20);", "wait(21);", "wait(19.9); mint attack;"] {
        let result = timed(rotation);
        assert!(result.report.success && result.report.execution_completed);
        assert_eq!(result.report.relative_elapsed_us, 20_000_000);
        super::assert_native_replay(&result);
    }
}

#[test]
fn rejected_inputs_explain_timing_and_resource_deficits() {
    let cooldown = run("mint skill, skill;");
    let message = &cooldown.diagnostic.as_ref().unwrap().message;
    assert!(
        message.contains("mint skill failed at 0.967323s"),
        "{message}"
    );
    assert!(message.contains("5.215468s"), "{message}");
    super::assert_native_replay(&cooldown);

    let energy = run_script(&format!(
        "{} mint burst;",
        PREFIX.replace("start_energy=0", "start_energy=83")
    ));
    let message = energy.diagnostic.unwrap().message;
    assert!(message.contains("mint burst failed at 0s"), "{message}");
    assert!(
        message.contains("83 available, 100 required (17 missing)"),
        "{message}"
    );

    let stamina = run_script(&format!("{} mint dash;", PREFIX.replace("stop=victory",
        "duration=20 stamina_capacity=100 initial_stamina=5 stamina_use_efficiency%=1 stamina_recovery_rate=0")));
    let message = stamina.diagnostic.unwrap().message;
    assert!(
        message.contains("5 available, 15 required (10 missing)"),
        "{message}"
    );
}
