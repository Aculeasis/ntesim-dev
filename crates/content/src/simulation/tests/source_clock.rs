use super::*;

fn run(options: &str, hp: u64, rotation: &str) -> SourceScenarioReport {
    PreparedSourceScenario::new(
        &format!(
            "options iteration=1 crit=fixed {options};
            hotori char lvl=80/80 awakening=0 talent=1 start_energy=120;
            mint char lvl=80/80 awakening=0 talent=1;
            target hp={hp} def=0 resist%=0; active hotori; {rotation}"
        ),
        Default::default(),
        &Default::default(),
    )
    .unwrap()
    .run(42)
    .unwrap()
}

#[test]
fn source_clock_time_and_victory_keep_zero_relative_rate_unavailable_and_replay() {
    let time = run("duration=20 stop=time", 1, "hotori burst;");
    let victory = run("duration=20 stop=victory", 1, "hotori burst; wait(99);");
    let unbounded = run("stop=victory", 1, "hotori burst; wait(.duration);");
    assert_eq!(time.report.absolute_elapsed_us, 2_316_080);
    for result in [&time, &victory, &unbounded] {
        assert!(
            result.report.success && result.report.execution_completed,
            "{:?}",
            result.diagnostic
        );
        assert_eq!(result.report.hits_settled, 1);
        assert_eq!(result.report.relative_elapsed_us, 0);
        assert!(!result.report.game_dps_computed);
        assert_eq!(result.report.damage_analysis().unwrap().total.dps, None);
        result.report.validate_clocks().unwrap();
        assert_native_replay(result);
    }
    // The first Burst contact defeats the dummy before recovery. No suffix is evaluated.
    assert_eq!(victory.report.absolute_elapsed_us, 2_316_080);
    assert_eq!(unbounded.report.absolute_elapsed_us, 2_316_080);
    assert_eq!(victory.occurrences.len(), 1);
    assert_eq!(unbounded.occurrences.len(), 1);
    assert!(victory.report.pending_events > 0);
    // At 2.316080s the world is still paused. Object lifetime resumed at
    // 2.183333s, so a deadline of 132747us is due on that clock alone.
    use crate::simulation::{GameTimerDefinition, GameTimerRef};
    use ntesim_core::kernel::timing::ClockDomain;
    let validate = |clock_basis, expires_at_us| {
        let mut timed = victory.report.clone();
        let catalog = timed.timer_catalog.as_mut().unwrap();
        let timer_def_id = catalog.len();
        catalog.push(GameTimerDefinition {
            owner: Some(0),
            key: "test_lifetime".into(),
            clock_basis,
        });
        let last = timed.state_timeline.last_mut().unwrap();
        last.timers.as_mut().unwrap().push(GameTimerRef {
            timer_def_id,
            expires_at_us,
        });
        timed.validate_clocks()
    };
    validate(ClockDomain::World, 132_747).unwrap();
    assert!(validate(ClockDomain::ObjectLifetime, 132_747).is_err());
    validate(ClockDomain::ObjectLifetime, 132_748).unwrap();

    // A later same-time authored input is outside the victorious causal closure.
    let mut request = victory.request.clone();
    request.actions.push(GameActionCommand::SwitchActor {
        timestamp_us: 2_316_080,
        target_actor_index: 1,
        cooldown_us: 0,
    });
    let report =
        crate::simulation::run_game_scenario_report(&request, &Default::default()).unwrap();
    assert!(report.success && report.execution_completed);
    assert_eq!(report.absolute_elapsed_us, 2_316_080);
    assert_eq!(report.final_buff_state.active_actor_index, 0);
    assert!(report.rejected_action.is_none());
}

#[test]
fn source_clock_idle_tail_keeps_the_stamina_recovery_deadline_on_world_time() {
    let result = run(
        "stop=victory stamina_capacity=40 initial_stamina=30 stamina_use_efficiency%=1 stamina_recovery_rate=5",
        1_000_000_000,
        "hotori dash; hotori burst; wait(1);",
    );
    let mut report = result.report;
    report.validate_state_timeline().unwrap();
    let final_frame = report.state_timeline.last_mut().unwrap();
    let stamina = final_frame.stamina.as_mut().unwrap();
    assert!(stamina.recovery_ready_at_us > final_frame.time_us);
    // Forging both final snapshots still contradicts the preceding event.
    stamina.recovery_ready_at_us += 1;
    report.combat_stamina.as_mut().unwrap().recovery_ready_at_us += 1;
    assert!(report.validate_state_timeline().is_err());
}

#[test]
fn source_clock_idle_tail_projects_broken_and_airborne_deadlines_during_time_stop() {
    let mut request = run("stop=victory", 1_000_000_000, "hotori burst;").request;
    request.targets[0].break_profile = Some(GameTargetBreakProfileConfig {
        capacity: Ratio {
            numerator: 30,
            denominator: 1,
        },
        current_gauge: Ratio::one(),
        broken_duration_us: 3_000_000,
        discord_fraction: None,
    });
    for airborne in [0, 1] {
        request.targets[0].airborne_until_us = airborne;
        let report = run_game_scenario_report(&request, &Default::default()).unwrap();
        report.validate_state_timeline().unwrap();
        let end = report.absolute_elapsed_us;
        assert_eq!(report.relative_elapsed_us, 0);
        let frames = &report.state_timeline;
        assert!(frames[frames.len() - 2].time_us < end);
        let target = &report.final_target_states[0];
        assert_eq!(
            target.airborne_until_us,
            if airborne == 0 { 0 } else { end + 1 }
        );
        let deadline = end + 3_000_000;
        assert_eq!(
            target.break_state.as_ref().unwrap().broken_until_us,
            Some(deadline)
        );
        for invalid in [deadline - 1, deadline + 1] {
            let mut changed = report.clone();
            let state = changed.final_target_states[0].break_state.as_mut().unwrap();
            state.broken_until_us = Some(invalid);
            assert!(
                changed
                    .validate_state_timeline()
                    .unwrap_err()
                    .contains("folded timeline target state")
            );
        }
    }
}

#[test]
fn source_clock_victory_exhaustion_retains_final_recovery_and_wait() {
    for (options, rotation, elapsed_us, pending) in [
        ("duration=1 stop=victory", "hotori burst;", 4_604_238, true),
        (
            "stop=victory",
            "hotori burst; wait_until(16);",
            16_000_000,
            false,
        ),
    ] {
        let result = run(options, 100_000_000, rotation);
        assert!(result.report.success && result.report.execution_completed);
        assert_eq!(result.report.absolute_elapsed_us, elapsed_us);
        assert_eq!(result.report.hits_settled, 10);
        assert!(result.report.final_target_states[0].hp_current > 0);
        assert_eq!(result.report.pending_events > 0, pending);
        assert!(result.report.halt_diagnostic.is_none() && result.diagnostic.is_none());
        assert_native_replay(&result);
    }
}

#[test]
fn source_clock_victory_exhaustion_cuts_off_periodic_damage_after_final_swap() {
    let source = "options stop=victory crit=fixed;
        jiuyuan char lvl=80/80 awakening=0 talent=1;
        mint char lvl=80/80 awakening=0 talent=1;
        target hp=100000000 def=0 resist%=0; active jiuyuan; jiuyuan skill; wait(0); mint swap;";
    for (suffix, elapsed_us, last_hit_us) in [
        ("", 1_654_087, 1_416_646),
        (" wait_until(2.166614);", 2_166_614, 2_166_614),
    ] {
        let result = PreparedSourceScenario::new(
            &format!("{source}{suffix}"),
            Default::default(),
            &Default::default(),
        )
        .unwrap()
        .run(42)
        .unwrap();
        assert!(result.report.success && result.report.execution_completed);
        assert!(result.request.source_exhausted);
        assert_eq!(result.report.absolute_elapsed_us, elapsed_us);
        assert_eq!(
            result.occurrences.last().unwrap().completed_us,
            Some(elapsed_us)
        );
        assert_eq!(result.report.final_buff_state.active_actor_index, 1);
        assert_eq!(
            result.report.hit_receipts.last().unwrap().time_us,
            last_hit_us
        );
        assert!(result.report.pending_events > 0);
        assert_native_replay(&result);
    }
}

#[test]
fn source_clock_victory_horizon_leaves_unfinished_inputs_and_effects_incomplete() {
    for rotation in ["wait(.duration); wait(1);", "wait(.duration + 0.000001);"] {
        let result = run("stop=victory", 100_000_000, rotation);
        assert!(result.report.success && !result.report.execution_completed);
        assert_eq!(result.report.absolute_elapsed_us, 3_600_000_000);
        assert!(result.report.halt_diagnostic.as_ref().unwrap().contains(
            "absolute safety limit of 3600 seconds reached before all targets were defeated"
        ));
        assert_eq!(
            result.diagnostic.as_ref().unwrap().code,
            crate::dsl::validation::DiagnosticCode::Horizon
        );
        assert_native_replay(&result);
    }
    // The safety horizon can cut off an input before its cast finishes.
    let result = PreparedSourceScenario::new(
        "options stop=victory; hotori char lvl=80/80 awakening=0 talent=1 start_energy=120; target hp=100000000 def=0 resist%=0; active hotori; hotori burst;",
        Default::default(),
        &ExecutionLimits { max_horizon_us: 1_000_001, ..Default::default() },
    ).unwrap().run(42).unwrap();
    assert!(!result.report.execution_completed);
    assert!(
        result
            .report
            .halt_diagnostic
            .as_ref()
            .unwrap()
            .contains("absolute safety limit of 1.000001 seconds reached")
    );
    assert_native_replay(&result);
}

#[test]
fn source_clock_time_stop_clips_action_wait_and_implicit_switch_without_evaluating_suffix() {
    for rotation in [
        "hotori attack;",
        "mint attack;",
        "wait(21);",
        "wait_until(21);",
        "while 1 {hotori attack;}",
    ] {
        let result = run(
            "duration=0.1",
            100_000_000,
            &format!("{rotation} let invalid = 1 / 0;"),
        );
        assert!(
            result.report.success && result.report.execution_completed,
            "{rotation}: {:?}",
            result.diagnostic
        );
        assert!(result.diagnostic.is_none());
        assert!(result.request.source_halt.is_none());
        assert_eq!(result.report.relative_elapsed_us, 100_000);
        assert_eq!(result.report.absolute_elapsed_us, 100_000);
        assert_eq!(result.occurrences.len(), 1);
        result.report.input_time.validate(100_000).unwrap();
        assert_native_replay(&result);
    }
    let result = PreparedSourceScenario::new(
        "options duration=0.1 crit=fixed;
        mint char lvl=80/80 awakening=0 talent=1 start_cycle=100;
        zero char lvl=80/80 awakening=0 talent=1;
        target hp=100000000 def=0 resist%=0; active mint;
        zero attack; let invalid = 1 / 0;",
        Default::default(),
        &Default::default(),
    )
    .unwrap()
    .run(42)
    .unwrap();
    assert!(
        result.report.success && result.report.execution_completed,
        "{:?}",
        result.diagnostic
    );
    assert!(result.diagnostic.is_none());
    assert_eq!(result.report.relative_elapsed_us, 100_000);
    // The stop occurs during the real Support entry, before Zero's attack.
    assert_eq!(result.request.actions.len(), 1);
    assert!(matches!(
        result.request.actions[0],
        GameActionCommand::SwitchActor { .. }
    ));
    assert_native_replay(&result);
}

#[test]
fn source_clock_explicit_wait_drains_burst_and_retains_valid_time_stop_at_boundary() {
    let early = run("duration=5", 100_000_000, "hotori burst;");
    assert!(!early.report.success && !early.report.execution_completed);
    assert_eq!(early.report.absolute_elapsed_us, 4_604_238);
    assert_eq!(early.report.relative_elapsed_us, 0);
    assert!(
        early
            .diagnostic
            .as_ref()
            .unwrap()
            .message
            .contains("5s remaining")
    );
    assert_native_replay(&early);
    let result = run("duration=5", 100_000_000, "hotori burst; wait(30);");
    assert!(
        result.report.success && result.report.execution_completed,
        "{:?}",
        result.diagnostic
    );
    assert_eq!(result.report.hits_settled, 10);
    assert_eq!(result.report.absolute_elapsed_us, 19_183_333);
    assert_eq!(result.report.relative_elapsed_us, 5_000_000);
    assert!(result.report.halt_diagnostic.is_none());
    assert_native_replay(&result);
    let window = run(
        "duration=5.1",
        100_000_000,
        "hotori burst; hotori attack; wait(30);",
    );
    assert!(window.report.success && window.report.execution_completed);
    assert_eq!(window.report.relative_elapsed_us, 5_100_000);
    assert_eq!(window.report.hits_settled, 11);
    assert_native_replay(&window);
    let truncated = run("duration=1", 100_000_000, "hotori burst; wait(30);");
    assert!(truncated.report.execution_completed);
    assert_eq!(truncated.report.absolute_elapsed_us, 15_183_333);
    assert_eq!(truncated.report.relative_elapsed_us, 1_000_000);
    assert!(truncated.diagnostic.is_none());
    assert_native_replay(&truncated);
}

#[test]
fn source_clock_victory_stops_early_only_when_every_dummy_is_defeated() {
    let base = run("duration=2.316080 stop=victory", 1, "hotori burst;");
    assert!(base.report.success && base.report.execution_completed);
    assert_eq!(base.report.absolute_elapsed_us, 2_316_080);
    for hp in [1, 100_000_000] {
        let source = base.source.replace(
            "target hp=1 def=0 resist%=0;",
            &format!("target hp=1 def=0 resist%=0; target hp={hp} def=0 resist%=0;"),
        );
        let result = PreparedSourceScenario::new(&source, Default::default(), &Default::default())
            .unwrap()
            .run(42)
            .unwrap();
        assert!(result.report.success && result.report.execution_completed);
        assert_eq!(result.report.final_target_states[0].hp_current, 0);
        if hp == 1 {
            assert_eq!(result.report.final_target_states[1].hp_current, 0);
        } else {
            assert!(result.report.final_target_states[1].hp_current > 0);
            assert_eq!(result.report.absolute_elapsed_us, 4_604_238);
        }
        assert_native_replay(&result);
    }
}

#[test]
fn supported_ultimate_routes_consume_a_positive_owned_cinematic_binding() {
    for owner in [
        "adler",
        "aurelia",
        "baicang",
        "blackbird",
        "chaos",
        "chiz",
        "daffodil",
        "edgar",
        "fadia",
        "haniel",
        "hathor",
        "hotori",
        "iroi",
        "jiuyuan",
        "lacrimosa",
        "linko",
        "mint",
        "nanally",
        "sakiri",
        "shinku",
        "skia",
        "zankou",
        "zero",
    ] {
        let resource = match owner {
            "hotori" => "start_energy=120",
            "shinku" => "start_energy=60",
            _ => "",
        };
        let source = format!(
            "options duration=1 crit=fixed; {owner} char lvl=80/80 awakening=0 talent=1 {resource}; target hp=1000000000 def=0 resist%=0; active {owner}; {owner} burst; wait(30);"
        );
        let program = PreparedSourceScenario::new(&source, Default::default(), &Default::default())
            .unwrap_or_else(|error| panic!("{owner}: {error:?}"));
        let result = program
            .run(42)
            .unwrap_or_else(|error| panic!("{owner}: {error}"));
        assert!(
            result.report.success && result.report.execution_completed,
            "{owner}: {:?}",
            result.diagnostic
        );
        assert_eq!(result.report.relative_elapsed_us, 1_000_000, "{owner}");
        assert!(
            result.report.absolute_elapsed_us > result.report.relative_elapsed_us,
            "{owner}"
        );
        assert_eq!(result.report.timer_bindings.len(), 1, "{owner}");
        assert!(
            !result.report.timer_pauses.as_ref().unwrap().is_empty(),
            "{owner}"
        );
        result.report.validate_clocks().unwrap();
        assert_native_replay(&result);
    }
}

#[test]
fn cinematic_release_inherits_the_same_local_delay_as_the_first_burst_contact() {
    // Clip recovery just after a connected hit. Compare with the same chain
    // after the pause has elapsed, keeping any new pauses caused by the Burst.
    for (owner, opener, press_ms, inherited_us) in [
        ("akane", "attack:2", 390, 2_934),
        ("baicang", "attack:3", 220, 47_930),
        ("blackbird", "skill", 1010, 10_765),
        ("chaos", "skill", 700, 35_395),
        ("chiz", "attack", 220, 56_837),
        ("daffodil", "skill", 1120, 33_089),
        ("edgar", "attack:3", 510, 60_300),
        ("elyms", "attack:5", 620, 14_966),
        ("fadia", "attack:5", 1030, 198_000),
        ("hathor", "skill", 1000, 61_369),
        ("iroi", "attack:5", 760, 29_700),
        ("mint", "skill", 580, 35_070),
        ("nanally", "attack:3", 550, 87_258),
        ("zankou", "attack:2", 250, 22_233),
    ] {
        let measure = |offset: &str| {
            let result = super::support::run_source(&format!(
                "options strict=false duration=15;
                 {owner} char lvl=80/80 awakening=[] talent=8;
                 target lvl=80 hp=1000000000 resist%=0.2 boss=true; active {owner};
                 {owner} {opener}, burst{offset}, attack; wait(.duration);"
            ));
            assert!(
                result.report.execution_completed,
                "{owner}: {:?}",
                result.diagnostic
            );
            assert_native_replay(&result);
            let pause = &result.report.timer_pauses.as_ref().unwrap()[0];
            let command = pause.owner.generation as usize;
            let first = result
                .report
                .hit_receipts
                .iter()
                .find(|hit| hit.command_index == Some(command))
                .unwrap();
            assert!(result.request.actions[command + 1].timestamp_us() >= pause.end_absolute_us);
            (
                first.time_us - pause.start_absolute_us,
                pause.end_absolute_us - pause.start_absolute_us,
            )
        };
        let normal = measure("");
        let clipped = measure(&format!("[after={press_ms}ms]"));
        assert_eq!(clipped.0, normal.0 + inherited_us, "{owner} hit");
        assert_eq!(clipped.1, normal.1 + inherited_us, "{owner} release");
    }
}

#[test]
fn burst_keeps_the_pending_pause_of_a_hit_that_already_landed() {
    // The input falls between a successful hit and the onset of its slowdown.
    // A Jump can also release the Normal before the Burst starts.
    for (owner, opener, event, onset, duration) in [
        (
            "baicang",
            "attack:3, burst[after=200ms]",
            "baicang_hitstop",
            6_255,
            2_854_959 + 60_300,
        ),
        (
            "baicang",
            "attack:3, jump, burst",
            "baicang_hitstop",
            17_857,
            2_854_959 + 60_300,
        ),
        (
            "chiz",
            "attack, burst[after=210ms]",
            "chiz_avatar_hit_pause",
            7_411,
            4_250_937 + 59_400,
        ),
        (
            "chiz",
            "skill, burst[after=790ms]",
            "chiz_avatar_hit_pause",
            6_258,
            4_250_937 + 180_000,
        ),
    ] {
        let result = super::support::run_source(&format!(
            "options strict=false duration=15;
             {owner} char lvl=80/80 awakening=[] talent=8;
             target lvl=80 hp=1000000000 resist%=0.2 boss=true; active {owner};
             {owner} {opener}, attack; wait(.duration);"
        ));
        assert!(result.report.execution_completed, "{:?}", result.diagnostic);
        assert_native_replay(&result);
        let burst = &result.report.timer_pauses.as_ref().unwrap()[0];
        let start = burst.start_absolute_us;
        let pauses: Vec<_> = result
            .report
            .trace
            .iter()
            .filter(|e| {
                e.event_kind == event && (start..burst.end_absolute_us).contains(&e.time_us)
            })
            .map(|e| e.time_us - start)
            .collect();
        assert_eq!(pauses, [onset], "{owner} {opener}");
        assert_eq!(burst.end_absolute_us - start, duration, "{owner} {opener}");
    }
}

#[test]
fn live_time_freezes_across_absolute_wait_and_continuing_rotation_reaches_relative_target() {
    let result = run(
        "duration=120",
        1_000_000_000,
        "hotori burst; if .time != 0 {let assertion_failure=1/0;} wait(1); if .time != 0 {let assertion_failure=1/0;} while .time < .duration {wait(.duration-.time);}",
    );
    assert!(
        result.report.success && result.report.execution_completed,
        "{:?}",
        result.diagnostic
    );
    assert_eq!(result.report.relative_elapsed_us, 120_000_000);
    assert_eq!(result.report.absolute_elapsed_us, 134_183_333);
    assert_native_replay(&result);
    let value = serde_json::to_value(&result.request).unwrap();
    for field in [
        "clock_contract",
        "timer_policy",
        "relative_duration_us",
        "absolute_limit_us",
    ] {
        let mut obsolete = value.clone();
        obsolete.as_object_mut().unwrap().remove(field);
        assert!(
            serde_json::from_value::<GameScenarioRequest>(obsolete).is_err(),
            "{field}"
        );
    }
    let mut malformed = result.report;
    malformed.relative_elapsed_us += 1;
    assert!(malformed.validate_clocks().is_err());
    malformed.relative_elapsed_us -= 1;
    malformed.timer_pauses.as_mut().unwrap()[0].end_absolute_us = malformed.absolute_elapsed_us + 1;
    assert!(malformed.validate_clocks().is_err());
}

#[test]
fn incoming_and_ultimate_proc_guards_use_world_deadlines_through_a_burst() {
    use ntesim_core::kernel::timing::ClockDomain;
    for duration in [200_001, 20_099_999, 20_100_000, 30_199_999, 30_200_000] {
        let result = super::support::run_completed_source(&format!(
            "options duration={duration}us crit=fixed seed=2;
            haniel char lvl=80/80 awakening=0 talent=1;
            adler char lvl=80/80 awakening=0 talent=1;
            haniel add weapon=fork_nakupeda refine=1;
            adler add weapon=fork_bittercake refine=1;
            target hp=100000000 def=0 resist%=0; incoming adler at=0.1 damage=1;
            active haniel; wait(0.2); haniel burst; wait(60);"
        ));
        let report = &result.report;
        assert!(report.absolute_elapsed_us > duration);
        assert_native_replay(&result);
        let catalog = report.timer_catalog.as_ref().unwrap();
        let timers = report
            .state_timeline
            .last()
            .unwrap()
            .timers
            .as_ref()
            .unwrap();
        for (key, owner, deadline) in [
            ("proc:nakupeda", 0, 30_200_000),
            ("proc:bittercake", 1, 20_100_000),
        ] {
            let guard = timers
                .iter()
                .find(|timer| catalog[timer.timer_def_id].key == key);
            assert_eq!(guard.is_some(), duration < deadline, "{key} at {duration}");
            if let Some(timer) = guard {
                let definition = &catalog[timer.timer_def_id];
                assert_eq!(definition.owner, Some(owner));
                assert_eq!(definition.clock_basis, ClockDomain::World);
                assert_eq!(timer.expires_at_us, deadline);
            }
        }
    }
}

#[test]
fn source_clock_live_cooldown_and_modifier_queries_freeze_through_an_absolute_wait() {
    let source = "options duration=40 iteration=1 crit=fixed;
        sakiri char lvl=80/80 awakening=0 talent=1;
        mint char lvl=80/80 awakening=0 talent=1;
        hotori char lvl=80/80 awakening=0 talent=1 start_energy=120;
        target hp=1000000000 def=0 resist%=0; active sakiri;
        sakiri burst; let before=.time; let cooldown=.sakiri.burst.cd;
        let buff=.sakiri.mods.team_atk; hotori burst;
        if .time!=before || .sakiri.burst.cd!=cooldown || .sakiri.mods.team_atk!=buff {let assertion_failure=1/0;}
        wait(1);
        if .time!=before || .sakiri.burst.cd!=cooldown || .sakiri.mods.team_atk!=buff {let assertion_failure=1/0;} wait(60);";
    let result = PreparedSourceScenario::new(source, Default::default(), &Default::default())
        .unwrap()
        .run(42)
        .unwrap();
    assert!(
        result.report.success && result.report.execution_completed,
        "{:?}",
        result.diagnostic
    );
    assert_eq!(result.report.relative_elapsed_us, 40_000_000);
    assert_native_replay(&result);
    assert!(!result.report.timer_catalog.as_ref().unwrap().is_empty());
    let mut reassigned = result.report.clone();
    reassigned.field_times.swap(1, 2);
    assert!(reassigned.validate_clocks().is_err());
    let mut switched = result.report.clone();
    switched
        .state_timeline
        .last_mut()
        .unwrap()
        .active_actor_index = 1;
    switched.final_buff_state.active_actor_index = 1;
    assert!(switched.validate_state_timeline().is_err());
    let mut invalid = result.report.clone();
    invalid.timer_catalog.as_mut().unwrap()[0].clock_basis =
        ntesim_core::kernel::timing::ClockDomain::Absolute;
    assert!(invalid.validate_clocks().is_err());
    let mut missing = result.report.clone();
    missing.state_timeline.last_mut().unwrap().timers = None;
    assert!(missing.validate_clocks().is_err());
    let mut invalid = result.report.clone();
    invalid.state_timeline[0].timers = Some(vec![crate::simulation::GameTimerRef {
        timer_def_id: 0,
        expires_at_us: 0,
    }]);
    assert!(invalid.validate_clocks().is_err());
}

#[test]
fn source_clock_absolute_limit_preempts_the_next_expression_and_energy_wait() {
    let limits = ExecutionLimits {
        max_horizon_us: 1_000_000,
        ..Default::default()
    };
    for rotation in [
        "wait(0.999999); wait(0.000001);",
        "wait_until(1);",
        "wait(1.000001);",
        "delay(1); mint attack;",
        "wait_for_energy(100);",
    ] {
        let source = format!(
            "options duration=20;
            mint char lvl=80/80 awakening=0 talent=1 start_energy=0;
            target hp=100000000 def=0 resist%=0; active mint;
            {rotation} let invalid=1/0;"
        );
        let result = PreparedSourceScenario::new(&source, Default::default(), &limits)
            .unwrap()
            .run(42)
            .unwrap();
        assert_eq!(
            result.report.limit_reached,
            Some(GameExecutionLimit::AbsoluteTime {
                limit_us: 1_000_000
            }),
            "{rotation}: {:?}",
            result.diagnostic
        );
        assert!(result.report.success && !result.report.execution_completed);
        assert!(!result.request.source_exhausted);
        assert_eq!(result.report.absolute_elapsed_us, 1_000_000);
        assert_eq!(
            result.diagnostic.as_ref().unwrap().code,
            crate::dsl::validation::DiagnosticCode::Horizon
        );
        assert_native_replay(&result);
    }
}

#[test]
fn source_clock_paused_execution_keeps_absolute_event_and_operation_limits_independent() {
    let source = "options duration=20 iteration=1 crit=fixed;
        hotori char lvl=80/80 awakening=0 talent=1 start_energy=120;
        target hp=1000000000 def=0 resist%=0; active hotori; hotori burst;";
    for (limits, expected_absolute, message) in [
        (
            ExecutionLimits {
                max_horizon_us: 1_000_000,
                ..Default::default()
            },
            1_000_000,
            "absolute",
        ),
        (
            ExecutionLimits {
                max_events: 2,
                ..Default::default()
            },
            2_183_333,
            "event",
        ),
    ] {
        let result = PreparedSourceScenario::new(source, Default::default(), &limits)
            .unwrap()
            .run(42)
            .unwrap();
        assert!(!result.report.execution_completed);
        assert_eq!(result.report.relative_elapsed_us, 0);
        assert_eq!(result.report.absolute_elapsed_us, expected_absolute);
        assert!(
            result
                .report
                .halt_diagnostic
                .as_ref()
                .unwrap()
                .to_lowercase()
                .contains(message),
            "{:?}",
            result.diagnostic
        );
        assert_native_replay(&result);
    }
    for (limit, hits) in [(2_316_079, 0), (2_316_080, 1), (2_316_081, 1)] {
        let limits = ExecutionLimits {
            max_horizon_us: limit,
            ..Default::default()
        };
        let result = PreparedSourceScenario::new(source, Default::default(), &limits)
            .unwrap()
            .run(42)
            .unwrap();
        assert_eq!(result.report.hits_settled, hits);
        assert_eq!(result.report.relative_elapsed_us, 0);
        assert_eq!(
            result.report.limit_reached,
            Some(GameExecutionLimit::AbsoluteTime { limit_us: limit })
        );
        assert_native_replay(&result);
    }
    let program = PreparedSourceScenario::new(
        &format!("{source} while .time==0 {{let value=1;}}"),
        crate::dsl::compiler::CompileLimits {
            max_steps: 200,
            ..Default::default()
        },
        &Default::default(),
    )
    .unwrap();
    let result = program.run(42).unwrap();
    assert!(!result.report.success && !result.report.execution_completed);
    assert_eq!(result.report.relative_elapsed_us, 0);
    assert_eq!(result.report.absolute_elapsed_us, 4_604_238);
    assert!(
        result
            .report
            .halt_diagnostic
            .as_ref()
            .unwrap()
            .contains("limit 200 operations")
    );
    assert_native_replay(&result);

    let declarations = format!("{source} wait(40);")
        .replace(
            "target hp=",
            "hathor char lvl=80/80 awakening=0 talent=1; target hp=",
        )
        .replace(
            "active hotori;",
            "incoming hotori at=25 damage=0;
        dummy attack_start at=25 actor=hotori;
        interrupt hotori at=25; combat hathor at=26 leaving=true; active hotori;",
        );
    let result =
        PreparedSourceScenario::new(&declarations, Default::default(), &Default::default())
            .unwrap()
            .run(42)
            .unwrap();
    assert!(
        result.report.success && result.report.execution_completed,
        "{:?}",
        result.diagnostic
    );
    assert_eq!(result.report.relative_elapsed_us, 20_000_000);
    assert_eq!(result.report.absolute_elapsed_us, 34_183_333);
    assert_eq!(result.report.interrupt_receipts[0].time_us, 25_000_000);
    assert_eq!(
        result.report.combat_transition_receipts[0].time_us,
        26_000_000
    );
    assert!(result.report.incoming_damage_receipts.is_empty()); // World delay lies beyond R=20.
    assert_native_replay(&result);
    let later = declarations
        .replace("at=25", "at=4500")
        .replace("at=26", "at=4501");
    let larger = PreparedSourceScenario::new(
        &later,
        Default::default(),
        &ExecutionLimits {
            max_horizon_us: 5_000_000_000,
            ..Default::default()
        },
    )
    .unwrap();
    assert_eq!(larger.export().request.absolute_limit_us, 5_000_000_000);
    assert!(
        PreparedSourceScenario::new(
            &declarations,
            Default::default(),
            &ExecutionLimits {
                max_horizon_us: 24_000_000,
                ..Default::default()
            }
        )
        .is_err()
    );
}

#[test]
fn source_clock_queue_retains_periodic_phase_and_new_timer_inside_overlap() {
    use crate::simulation::events::{GameEventData, ScheduledGameEvent};
    use ntesim_core::kernel::timing::{ClockDomain, ModePauseKind, PauseOwner, RuntimeModeClock};
    let mut clock = RuntimeModeClock::default();
    let mut queue = crate::simulation::timer_queue::EventQueue::new();
    let event = |time_us, seq| ScheduledGameEvent {
        time_us,
        seq,
        priority: crate::execution::CausalPriority::BuffTickOrExpiry,
        data: GameEventData::ReactionRemoraEnd {
            target_index: 0,
            generation: seq,
        },
    };
    queue.push(event(250_000, 1));
    assert_eq!(queue.peek().unwrap().time_us, 250_000);
    let first = PauseOwner {
        owner: 0,
        generation: 1,
    };
    let second = PauseOwner {
        owner: 1,
        generation: 2,
    };
    clock
        .start_pause(first, ModePauseKind::ActiveStop, 0)
        .unwrap();
    queue.sync(&clock).unwrap();
    assert!(queue.peek().is_none()); // Same-timestamp pause invalidates the projected head.
    queue.push(event(0, 3)); // Already-due causal work still settles at entry.
    assert_eq!(queue.peek().unwrap().time_us, 0);
    assert_eq!(queue.pop().unwrap().seq, 3);
    assert!(queue.peek().is_none());
    clock.advance_to(5_000_000).unwrap();
    queue.sync(&clock).unwrap();
    queue.push(event(7_000_000, 2)); // A new two-second timer inside the pause.
    queue.push(ScheduledGameEvent {
        time_us: 7_000_000,
        seq: 4,
        priority: crate::execution::CausalPriority::BuffTickOrExpiry,
        data: GameEventData::Content(crate::callbacks::ContentEvent::JiuyuanPactTick {
            actor_index: 0,
            target_index: 0,
            planted_us: 5_000_000,
        }),
    });
    clock
        .start_pause(second, ModePauseKind::Cinematic, 5_000_000)
        .unwrap();
    queue.sync(&clock).unwrap();
    clock.end_pause(first, 10_000_000).unwrap();
    queue.sync(&clock).unwrap();
    assert!(queue.peek().is_none());
    clock.end_pause(second, 12_000_000).unwrap();
    queue.sync(&clock).unwrap();
    assert_eq!(queue.peek().unwrap().time_us, 12_250_000);
    assert_eq!(queue.pop().unwrap().time_us, 12_250_000);
    assert_eq!(queue.peek().unwrap().time_us, 14_000_000);
    assert_eq!(queue.pop().unwrap().time_us, 14_000_000);
    let pact = queue.pop().unwrap();
    assert_eq!(pact.time_us, 14_000_000);
    assert!(matches!(
        pact.data,
        GameEventData::Content(crate::callbacks::ContentEvent::JiuyuanPactTick {
            planted_us: 12_000_000,
            ..
        })
    ));
    assert_eq!(clock.elapsed_us(ClockDomain::World), Some(0));
    assert!(queue.is_empty());
}

#[test]
fn source_clock_finite_switch_gates_finish_through_their_own_cinematic() {
    let source = "options duration=20 iteration=1 crit=fixed;
        daffodil char lvl=80/80 awakening=0 talent=1;
        mint char lvl=80/80 awakening=0 talent=1;
        chaos char lvl=80/80 awakening=0 talent=1;
        target hp=1000000000 def=0 resist%=0; active daffodil;
        daffodil burst; mint swap; chaos burst; wait(0.029547); mint swap; wait(30);";
    let result = super::support::run_source(source);
    assert!(
        result.report.success && result.report.execution_completed,
        "{:?}",
        result.diagnostic
    );
    // Mint's return cooldown expired during Chaos's Burst. Only 142085 µs
    // of World time have elapsed since Mint left.
    assert!(result.report.trace.iter().any(|event| {
        event.event_kind == "switch_actor"
            && event.to_actor == Some(1)
            && event.time_us == 10_043_584
    }));
    assert_eq!(result.report.relative_elapsed_us, 20_000_000);
    assert_eq!(result.report.timer_bindings.len(), 2);
    assert_native_replay(&result);
}
