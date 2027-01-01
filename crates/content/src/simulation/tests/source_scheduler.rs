//! Scheduler acceptance with an explicit internal caller-timing fixture. Public
//! scripts cannot override hit delays; owner source bindings are checked apart.
use super::*;

#[test]
fn source_clock_relative_horizon_observes_twenty_seconds_of_actual_pause_without_polling() {
    let mut request = crate::simulation::tests::research_request();
    request.relative_duration_us = 120_000_000;
    request.actors[0].character_id = "character:1052".into();
    request.actions.clear();
    request.actions.push(GameActionCommand::SwitchActor {
        timestamp_us: 140_000_000,
        target_actor_index: 1,
        cooldown_us: 0,
    });
    request
        .incoming_damage_events
        .push(crate::simulation::GameActorDamageEvent {
            timestamp_us: 141_000_000,
            actor_index: 0,
            delivered_damage: 1,
        });
    request.source_exhausted = true;
    request.action_admission_order =
        crate::simulation::GameActionAdmissionOrder::AfterSettledEvents;
    let limits = ExecutionLimits::default();
    let mut execution = PreparedExecution::new(&request, 42, &[], &[]).unwrap();
    execution.state.actors[0].locked_until_us = 20_000_000;
    crate::simulation::pause::committed(
        &mut execution.state,
        &request,
        &mut execution.queue,
        &mut execution.seq,
        0,
        0,
        Some(crate::simulation::metadata::PrimaryActionSlot::Ultimate),
        "synthetic_ultimate",
        "",
    )
    .unwrap();
    execution
        .process_events(&request, &limits, &[], &[], &[])
        .unwrap();
    let report = execution.into_report(&request, 42).unwrap();
    assert!(report.success && report.execution_completed);
    assert_eq!(report.relative_elapsed_us, 120_000_000);
    assert_eq!(report.absolute_elapsed_us, 140_000_000);
    assert_eq!(report.total_events_processed, 1); // The actual release; no timer polling.
    assert_eq!(report.final_buff_state.active_actor_index, 0); // No endpoint input.
    assert_eq!(report.incoming_damage_receipts.len(), 0);
    assert!(report.pending_events >= 2); // Endpoint input and later damage.
    report.validate_clocks().unwrap();
}

fn delayed_attack(source: &str) -> PreparedSourceScenario {
    let mut program =
        PreparedSourceScenario::new(source, Default::default(), &ExecutionLimits::default())
            .unwrap();
    let descriptor = program.config.actors[0]
        .projection
        .public_actions
        .get_mut("attack")
        .unwrap();
    let GameActionCommand::InvokeAbility { hit_delay_us, .. } = &mut descriptor.command else {
        panic!("expected a single Normal contact")
    };
    *hit_delay_us = 2_000_000;
    program.request.action_timing = crate::simulation::GameActionTiming::Explicit;
    program
}

#[test]
fn source_victory_settles_delayed_contact_during_wait_and_energy_wait() {
    for wait in ["wait(10)", "wait_for_energy(120)"] {
        let source = format!(
            "options duration=5 stop=victory crit=fixed;
            sakiri char lvl=80/80 awakening=0 talent=1 start_energy=0;
            target hp=1 def=0 resist%=0; active sakiri;
            sakiri attack; {wait}; sakiri attack;"
        );
        let program = delayed_attack(&source);
        let result = program.run(42).unwrap();
        assert!(
            result.report.success && result.report.execution_completed,
            "{:?}",
            result.diagnostic
        );
        assert_eq!(result.report.absolute_elapsed_us, 2_000_000);
        assert_eq!(result.occurrences.len(), 2);
        assert_eq!(result.occurrences[1].completed_us, Some(2_000_000));
        crate::simulation::tests::assert_native_replay(&result);
    }
}

#[test]
fn source_resonance_phantom_queries_follow_native_handle_and_self_eyes_expiry() {
    let source = "options stop=victory crit=fixed;
        daffodil char lvl=80/80 awakening=0 talent=1 start_resonance=2;
        target hp=100000000 def=0 resist%=0; active daffodil;
        daffodil burst;
        if .daffodil.res.resonance!=2 || .daffodil.res.phantom_steps!=2
            || !.daffodil.phantom_handle.active || !.daffodil.eyes.active
            || .daffodil.mods.phantom_handle!=30-.time || .daffodil.mods.eyes!=30-.time {let assertion_failure=1/0;}
        while .daffodil.mods.phantom_handle>0.000001 {wait(.daffodil.mods.phantom_handle-0.000001);}
        if .daffodil.res.phantom_steps!=2 || .daffodil.mods.phantom_handle!=0.000001 {let assertion_failure=1/0;}
        wait(0.000001);
        if .daffodil.res.resonance!=2 || .daffodil.res.phantom_steps!=0
            || .daffodil.phantom_handle.active || .daffodil.eyes.active
            || .daffodil.mods.phantom_handle!=0 || .daffodil.mods.eyes!=0 {let assertion_failure=1/0;}";
    let result = PreparedSourceScenario::new(source, Default::default(), &Default::default())
        .unwrap()
        .run(42)
        .unwrap();
    assert!(
        result.report.success && result.report.execution_completed,
        "{:?}",
        result.diagnostic
    );
    crate::simulation::tests::assert_native_replay(&result);
}

#[test]
fn source_next_normal_follows_the_native_evolved_blackbird_chain() {
    let source = "options stop=victory crit=fixed;
        blackbird char lvl=80/80 awakening=0 talent=1;
        target hp=100000000 def=0 resist%=0; active blackbird;
        blackbird burst;
        if !.blackbird.transformed.active {let assertion_failure=1/0;}
        for let i=1; i<=5; i=i+1 {
            if .blackbird.normal!=i {let assertion_failure=1/0;}
            blackbird attack;
        }
        if .blackbird.normal!=1 || .blackbird.mods.skill_permission<=0 {let assertion_failure=1/0;}
        wait(21.5-.time);
        if .blackbird.transformed.active || .blackbird.mods.skill_permission!=0 {let assertion_failure=1/0;}";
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
    for (index, count) in [2, 5, 6, 1, 6].into_iter().enumerate() {
        // 20 primary packets; the initial 20 Malice also funds all 20 extras.
        for suffix in ["Damage", "Extra_Damage"] {
            let effect = format!("GE_Player_BlackBird_Evolve_Melee{}_{suffix}", index + 1);
            assert_eq!(
                result
                    .report
                    .hit_receipts
                    .iter()
                    .filter(|hit| hit.command_index == Some(index + 1)
                        && result
                            .report
                            .hit_metadata(hit)
                            .unwrap()
                            .packet
                            .damage_effect_id
                            == effect)
                    .count(),
                count,
                "{effect}"
            );
        }
    }
    let replay =
        crate::simulation::run_game_scenario_report(&result.request, &Default::default()).unwrap();
    let actual = serde_json::to_value(&result.report).unwrap();
    let replay = serde_json::to_value(replay).unwrap();
    for (key, value) in actual.as_object().unwrap() {
        assert!(
            value == &replay[key],
            "evolved Blackbird replay field {key}"
        );
    }
}

#[test]
fn source_crime_flag_settles_native_dread_echo_final_tick_before_cleanup() {
    let source = "options stop=victory crit=fixed;
        chaos char lvl=80/80 awakening=0 talent=1 start_crime=100;
        target hp=100000000 def=0 resist%=0; active chaos;
        if .chaos.dread_echo.active {let assertion_failure=1/0;}
        chaos burst;
        if !.chaos.dread_echo.active {let assertion_failure=1/0;}
        while .time<12 {wait(12-.time);}
        if .chaos.dread_echo.active || .chaos.res.crime!=1000 {let assertion_failure=1/0;}";
    let program =
        PreparedSourceScenario::new(source, Default::default(), &ExecutionLimits::default())
            .unwrap();
    let result = program.run(42).unwrap();
    assert!(
        result.report.success && result.report.execution_completed,
        "{:?}",
        result.diagnostic
    );
    let actor = serde_json::to_value(&result.report.final_actor_states[0]).unwrap();
    let pool = &actor["fractional_resources"]["chaos.crime"];
    assert_eq!(pool["granted"], serde_json::json!("1800/1"));
    assert_eq!(pool["overflow"], serde_json::json!("900/1"));
}

#[test]
fn source_energy_gate_suspends_until_delayed_grants_then_rechecks_the_branch() {
    let source = "options stop=victory crit=fixed;
        sakiri char lvl=80/80 awakening=0 talent=1 start_energy=0;
        target hp=100000000 def=0 resist%=0; active sakiri;
        sakiri attack; wait_for_energy(1); if .time==2 && .actor.energy>=1 {wait(0.3);} else {wait(9);}";
    let program = delayed_attack(source);
    let result = program.run(42).unwrap();
    assert!(
        result.report.success && result.report.execution_completed,
        "{:?}",
        result.diagnostic
    );
    let gate = &result.occurrences[1];
    assert_eq!(gate.started_us, 800_000);
    assert_eq!(gate.completed_us, Some(2_000_000));
    let branch = &result.occurrences[2];
    assert_eq!(branch.started_us, 2_000_000);
    assert_eq!(branch.completed_us, Some(2_300_000));
    assert_eq!(result.report.total_events_processed, 2);
    let interval = result
        .report
        .input_time
        .intervals
        .iter()
        .find(|interval| interval.cause == crate::simulation::GameTimeCause::EnergyGate)
        .unwrap();
    assert_eq!(
        (interval.start_us, interval.end_us, interval.duration_us),
        (800_000, 2_000_000, 1_200_000)
    );
    assert_eq!(interval.energy.as_ref().unwrap().required, 1);
    assert_eq!(interval.energy.as_ref().unwrap().available, 0);
    assert_eq!(interval.source.as_ref().unwrap().loc, gate.loc);
    crate::simulation::tests::assert_native_replay(&result);
}

#[test]
fn long_native_recovery_is_not_a_player_idle_warning() {
    let source = "options duration=6 crit=fixed;
        lacrimosa char lvl=80/80 awakening=0 talent=1;
        target hp=100000000 def=0 resist%=0; active lacrimosa; lacrimosa attack;";
    let mut program =
        PreparedSourceScenario::new(source, Default::default(), &Default::default()).unwrap();
    let descriptor = program.config.actors[0]
        .projection
        .public_actions
        .get_mut("attack")
        .unwrap();
    let GameActionCommand::InvokeAbility { recovery_us, .. } = &mut descriptor.command else {
        panic!("caller-timed fixture")
    };
    *recovery_us = 6_000_000;
    let result = program.run(42).unwrap();
    assert!(result.report.success && result.report.execution_completed);
    assert!(result.report.input_time.warnings.is_empty());
    assert_eq!(result.report.input_time.totals.len(), 1);
    assert_eq!(
        result.report.input_time.totals[0].cause,
        crate::simulation::GameTimeCause::ActionRecovery
    );
    assert_eq!(result.report.input_time.totals[0].duration_us, 6_000_000);
    crate::simulation::tests::assert_native_replay(&result);
}

#[test]
fn source_clock_world_buff_cooldown_and_proc_icd_retain_independent_remainders() {
    use ntesim_core::buffs::dispatch::{BuffRecipient, BuffStackingScope};
    use ntesim_core::kernel::timing::{ModePauseKind, PauseOwner};
    let mut request = crate::simulation::tests::research_request();
    request.actions.clear();
    let mut execution = PreparedExecution::new(&request, 42, &[], &[]).unwrap();
    let declaration = || {
        crate::simulation::state::TimedBuffDeclaration::reset(
            "test.world",
            "timer.test",
            BuffRecipient::SelfActor,
            2_000_000,
            BuffStackingScope::PerSource,
            Default::default(),
        )
    };
    execution.state.apply_buff(0, declaration()).unwrap();
    execution.state.actors[0]
        .ability_cooldowns
        .insert("before".into(), 3_000_000);
    execution.state.actors[0].equipment.moon.ready_at_us = 3_000_000;
    let pause = PauseOwner {
        owner: 1,
        generation: 123,
    };
    execution
        .state
        .mode_clock
        .start_pause(pause, ModePauseKind::ActiveStop, 0)
        .unwrap();
    execution.queue.sync(&execution.state.mode_clock).unwrap();
    execution.advance_clock(&request, 5_000_000).unwrap();
    execution.state.actors[0]
        .ability_cooldowns
        .insert("inside".into(), 7_000_000);
    execution.state.apply_buff(1, declaration()).unwrap();
    execution.advance_clock(&request, 10_000_000).unwrap();
    execution.state.expire_buffs(&mut execution.trace);
    assert_eq!(execution.state.mode_clock.relative_us(), 0);
    assert_eq!(
        execution.state.actors[0]
            .ability_cooldowns
            .remaining_us("before"),
        Some(3_000_000)
    );
    assert_eq!(
        execution.state.actors[0]
            .ability_cooldowns
            .remaining_us("inside"),
        Some(2_000_000)
    );
    assert_eq!(
        execution.state.actors[0].equipment.moon.ready_at_us,
        13_000_000
    );
    let timers = execution.timeline.encode_timers(&execution.state).unwrap();
    for (key, expected) in [
        ("cooldown:before", 3_000_000),
        ("cooldown:inside", 2_000_000),
    ] {
        let timer = timers
            .iter()
            .find(|timer| execution.timeline.timer_catalog[timer.timer_def_id].key == key)
            .unwrap();
        assert_eq!(timer.expires_at_us, expected);
        assert_eq!(
            execution.timeline.timer_catalog[timer.timer_def_id].clock_basis,
            ntesim_core::kernel::timing::ClockDomain::World
        );
    }
    assert_eq!(
        execution
            .state
            .buffs
            .instances()
            .iter()
            .filter(|buff| buff.id == "test.world")
            .count(),
        2
    );
    execution
        .state
        .buffs
        .remove_owned_buff("test.world", "timer.test", 1);
    assert_eq!(
        execution
            .state
            .buffs
            .instances()
            .iter()
            .filter(|buff| buff.id == "test.world")
            .count(),
        1
    );
    execution
        .state
        .mode_clock
        .end_pause(pause, 10_000_000)
        .unwrap();
    execution.queue.sync(&execution.state.mode_clock).unwrap();
    execution.advance_clock(&request, 11_999_999).unwrap();
    execution.state.expire_buffs(&mut execution.trace);
    assert_eq!(
        execution
            .state
            .buffs
            .instances()
            .iter()
            .filter(|buff| buff.id == "test.world")
            .count(),
        1
    );
    execution.advance_clock(&request, 12_000_000).unwrap();
    execution.state.expire_buffs(&mut execution.trace);
    assert!(
        !execution
            .state
            .buffs
            .instances()
            .iter()
            .any(|buff| buff.id == "test.world")
    );
    assert_eq!(
        execution.state.actors[0]
            .ability_cooldowns
            .remaining_us("before"),
        Some(1_000_000)
    );
    assert_eq!(
        execution.state.actors[0]
            .ability_cooldowns
            .remaining_us("inside"),
        Some(0)
    );
    execution.advance_clock(&request, 13_000_000).unwrap();
    assert_eq!(
        execution.state.actors[0]
            .ability_cooldowns
            .remaining_us("before"),
        Some(0)
    );
}

#[test]
fn source_clock_object_expires_during_active_stop_without_a_healing_backlog() {
    use crate::simulation::events::{GameEventData, ScheduledGameEvent};
    use ntesim_core::kernel::timing::{ClockDomain, ModePauseKind, PauseOwner};
    let mut request = crate::simulation::tests::research_request();
    request.actions.clear();
    request.actors[0].character_id = "character:1021".into();
    let mut execution = PreparedExecution::new(&request, 42, &[], &[]).unwrap();
    execution.state.actors[0]
        .character
        .edgar_mut()
        .unwrap()
        .field = Some(crate::characters::edgar::effects::Field {
        generation: 123,
        coordinate: 1,
        until: 2_000_000,
    });
    let event = |time_us, seq, event| ScheduledGameEvent {
        time_us,
        seq,
        priority: crate::execution::CausalPriority::Observation,
        data: GameEventData::Content(crate::callbacks::ContentEvent::Edgar(event)),
    };
    execution.queue.push_on(
        ClockDomain::World,
        event(
            1_000_000,
            1,
            crate::characters::edgar::clock::Event::FieldTick {
                owner: 0,
                generation: 123,
            },
        ),
    );
    execution.queue.push_on(
        ClockDomain::ObjectLifetime,
        event(
            2_000_000,
            2,
            crate::characters::edgar::clock::Event::FieldExpiry {
                owner: 0,
                generation: 123,
            },
        ),
    );
    let pause = PauseOwner {
        owner: 1,
        generation: 100,
    };
    execution
        .state
        .mode_clock
        .start_pause(pause, ModePauseKind::ActiveStop, 0)
        .unwrap();
    execution.queue.sync(&execution.state.mode_clock).unwrap();
    let timers = execution.timeline.encode_timers(&execution.state).unwrap();
    let field = timers
        .iter()
        .find(|timer| execution.timeline.timer_catalog[timer.timer_def_id].key == "field")
        .unwrap();
    assert_eq!(field.expires_at_us, 2_000_000);
    assert_eq!(
        execution.timeline.timer_catalog[field.timer_def_id].clock_basis,
        ClockDomain::ObjectLifetime
    );
    execution
        .advance_to(&request, &Default::default(), &[], 4_000_000)
        .unwrap();
    assert_eq!(execution.state.current_time_us, 4_000_000);
    assert_eq!(execution.state.mode_clock.relative_us(), 0);
    assert!(
        execution.state.actors[0]
            .character
            .edgar_mut()
            .unwrap()
            .field
            .is_none()
    );
    assert!(execution.queue.is_empty());
    assert!(execution.state.healing_receipts.is_empty());
    assert_eq!(execution.events_processed, 1); // Actual expiry only; no polling or emissions.
    execution
        .state
        .mode_clock
        .end_pause(pause, 4_000_000)
        .unwrap();
    execution.queue.sync(&execution.state.mode_clock).unwrap();
    execution
        .advance_to(&request, &Default::default(), &[], 6_000_000)
        .unwrap();
    assert!(execution.state.healing_receipts.is_empty());
}

#[test]
fn source_clock_hotori_defeat_clips_setup_and_retires_stale_entry_and_deadline() {
    let request = crate::dsl::compiler::compile_scenario(
        "options duration=40 crit=fixed; hotori char lvl=80/80 awakening=0 talent=1 start_energy=120; target hp=1000000000 def=0 resist%=0; active hotori; hotori burst;",
        Default::default()).unwrap().request;
    let packets =
        crate::simulation::validation::validate_and_resolve(&request, &Default::default()).unwrap();
    let mut execution = PreparedExecution::new(&request, 42, &[], &[]).unwrap();
    execution
        .advance_to(&request, &Default::default(), &packets, 1_000_000)
        .unwrap();
    execution.state.actors[0].hp = 0;
    let mut callback = crate::runtime_api::CallbackContext {
        state: &mut execution.state,
        request: &request,
        queue: &mut execution.queue,
        sequence: &mut execution.seq,
        trace: &mut execution.trace,
    };
    crate::registry::on_actor_defeated(&mut callback, 0).unwrap();
    // Duplicate cleanup and the retired mode's callbacks cannot reopen it.
    crate::registry::on_actor_defeated(&mut callback, 0).unwrap();
    crate::characters::hotori::timepiece::event(
        &mut callback,
        crate::characters::hotori::timepiece::Event::ModeEntry {
            owner: 0,
            generation: 1,
        },
    )
    .unwrap();
    crate::characters::hotori::timepiece::event(
        &mut callback,
        crate::characters::hotori::timepiece::Event::ModeDeadline {
            owner: 0,
            generation: 1,
        },
    )
    .unwrap();
    assert!(!execution.state.mode_clock.is_paused());
    let pauses = execution
        .state
        .mode_clock
        .observed_pauses(1_000_000)
        .unwrap();
    assert_eq!(pauses.len(), 1);
    assert_eq!(
        (pauses[0].start_absolute_us, pauses[0].end_absolute_us),
        (0, 1_000_000)
    );
    let timepiece = &execution.state.actors[0]
        .character
        .hotori_mut()
        .unwrap()
        .timepiece;
    assert!(timepiece.mode.is_none() && !timepiece.passive);
    assert_eq!(
        timepiece.pool.current(),
        crate::simulation::ExactFraction::default()
    );
    execution.advance_clock(&request, 2_000_000).unwrap();
    assert_eq!(execution.state.mode_clock.relative_us(), 1_000_000);
}

#[test]
fn source_clock_ordinary_defeat_clips_notify_and_completion_cinematics() {
    for owner in ["mint", "zero", "blackbird"] {
        let request = crate::dsl::compiler::compile_scenario(&format!(
            "options duration=20 crit=fixed; {owner} char lvl=80/80 awakening=0 talent=1; target hp=1000000000 def=0 resist%=0; active {owner}; {owner} burst;"),
            Default::default()).unwrap().request;
        let packets =
            crate::simulation::validation::validate_and_resolve(&request, &Default::default())
                .unwrap();
        let mut execution = PreparedExecution::new(&request, 42, &[], &[]).unwrap();
        execution
            .advance_to(&request, &Default::default(), &packets, 1_000_000)
            .unwrap();
        assert!(execution.state.mode_clock.is_paused(), "{owner}");
        execution.state.actors[0].hp = 0;
        let mut callback = crate::runtime_api::CallbackContext {
            state: &mut execution.state,
            request: &request,
            queue: &mut execution.queue,
            sequence: &mut execution.seq,
            trace: &mut execution.trace,
        };
        crate::registry::on_actor_defeated(&mut callback, 0).unwrap();
        crate::registry::on_actor_defeated(&mut callback, 0).unwrap();
        assert!(!execution.state.mode_clock.is_paused(), "{owner}");
        execution.queue.sync(&execution.state.mode_clock).unwrap();
        execution
            .advance_to(&request, &Default::default(), &packets, 8_000_000)
            .unwrap();
        let pauses = execution
            .state
            .mode_clock
            .observed_pauses(8_000_000)
            .unwrap();
        assert_eq!(pauses.len(), 1, "{owner}");
        assert_eq!(
            (pauses[0].start_absolute_us, pauses[0].end_absolute_us),
            (0, 1_000_000),
            "{owner}"
        );
        assert_eq!(
            execution.state.mode_clock.relative_us(),
            7_000_000,
            "{owner}"
        );
    }
}

const JIUYUAN_A2: &str = include_str!("../../../../../presets/studio/shinku-standard-charge.nte");

#[test]
fn compact_groups_preserve_independent_rolls_and_live_settlement() {
    // Isolate Baicang's ordinary damage from the Arc's independent rolls.
    let without_arc = include_str!("../../../../../presets/studio/baicang-linko.nte")
        .replace("if .baicang.arc.ready { baicang arc; }", "");
    let fadia_a6 = include_str!("../../../../../presets/studio/solo-fadia.nte")
        .replace("awakening=[1]", "awakening=6");
    // Includes non-crit packets, actor draws, Scorch's own stream and
    // Hexed copies of the rounded parent amount. Compare every numeric bin.
    for source in [
        include_str!("../../../../../presets/studio/zankou-insight.nte"),
        include_str!("../../../../../presets/studio/zankou-hexed.nte"),
        include_str!("../../../../../presets/studio/akane-stain.nte"),
        include_str!("../../../../../presets/studio/blackbird-nova.nte"),
        include_str!("../../../../../presets/studio/nitsa-nova.nte"),
        include_str!("../../../../../presets/studio/nitsa-hotori.nte"),
        include_str!("../../../../../presets/studio/exe-nova.nte"),
        without_arc.as_str(),
        include_str!("../../../../../presets/studio/solo-adler.nte"),
        fadia_a6.as_str(),
        include_str!("../../../../../presets/studio/hotori-blossom.nte"),
        include_str!("../../../../../presets/studio/aurelia-nova.nte"),
        JIUYUAN_A2,
    ] {
        let program =
            PreparedSourceScenario::new(source, Default::default(), &Default::default()).unwrap();
        let rows = program
            .compact_trials(43, &[44, 45, 46, 47])
            .unwrap()
            .unwrap();
        assert_eq!(rows.len(), 5, "{}", source.lines().next().unwrap());
        assert!(rows.iter().any(|r| r.total_damage != rows[0].total_damage));
        if source == JIUYUAN_A2 {
            assert!(rows.iter().any(|r| r.healing != rows[0].healing));
            assert!(rows.iter().all(|r| r.healing[1] == rows[0].healing[1]));
        }
        for (index, row) in rows.iter().enumerate() {
            let expected = program
                .compact_trials(43 + index as u64, &[])
                .unwrap()
                .unwrap();
            assert_eq!(row, &expected[0]);
        }
    }
}

#[test]
fn compact_groups_split_nova_owners_before_rounding_and_reapply_for_each_seed() {
    use crate::formula::Ratio;
    use crate::simulation::reactions::enhancement::PACKET;
    use crate::simulation::tests::support::{isolate_atk_damage, prepare_source_with};

    let program = prepare_source_with(
        "options stop=victory crit=random;
        blackbird char lvl=80/80 awakening=0 talent=1 start_cycle=100;
        exe char lvl=80/80 awakening=3 talent=1;
        nitsa char lvl=80/80 awakening=0 talent=1;
        target hp=100000000 def=0 resist%=0; active blackbird;
        exe swap; wait(13);",
        |config| {
            for member in &mut config.actors {
                let stats = &mut member.actor.static_stats;
                isolate_atk_damage(stats);
                stats.mental_damage_bonus = Ratio::zero();
                stats.cycle_intensity = Ratio::zero();
            }
            // The four hits deal 29040 before crits. One Nitsa crit adds 4294,
            // so 12% reaches 4000.08 and beats Blackbird's 4000 cap.
            config.actors[0].actor.static_stats.base_atk = 4;
            let nitsa = &mut config.actors[2].actor.static_stats;
            nitsa.crit_rate = Ratio {
                numerator: 1,
                denominator: 2,
            };
            nitsa.crit_damage_bonus = Ratio {
                numerator: 2147,
                denominator: 3300,
            };
            nitsa.cycle_intensity = Ratio {
                numerator: 60,
                denominator: 1,
            };
        },
    );
    let seeds = (43..=58).collect::<Vec<_>>();
    let shared = program.compact_trials(42, &seeds).unwrap().unwrap();
    let mut winners = std::collections::BTreeSet::new();
    for (offset, row) in program.run_batches(42, 17).enumerate() {
        let seed = 42 + offset as u64;
        let crate::simulation::SourceTrialOutcome::Completed(actual) = row.unwrap() else {
            panic!("expected successful trial")
        };
        let expected = program.compact_trials(seed, &[]).unwrap().unwrap();
        assert_eq!(actual, expected[0]);
        let (&(owner, _, _), &(damage, _)) = actual
            .damage_by_source
            .iter()
            .find(|((_, _, effect), _)| effect.as_ref() == PACKET)
            .unwrap();
        winners.insert((owner, damage));
    }
    assert!(
        winners.contains(&(0, 4000)) && winners.contains(&(2, 4000)),
        "{winners:?}"
    );
    assert!(shared.len() > 1 && shared.len() < 17);
}

#[test]
fn compact_groups_keep_empty_timelines_and_merge_long_timelines_per_seed() {
    let setup = "options stop=victory crit=random; mint char lvl=80/80 awakening=0 talent=1;
        target hp=100000000 def=0 resist%=0; active mint;";
    for (actions, bucket_us) in [
        ("wait(1);", 1_000_000),
        (
            "mint attack; wait(239); mint attack; wait(2); mint attack; wait(241);",
            4_000_000,
        ),
    ] {
        let program = PreparedSourceScenario::new(
            &format!("{setup} {actions}"),
            Default::default(),
            &Default::default(),
        )
        .unwrap();
        let rows = program.compact_trials(43, &[44, 45]).unwrap().unwrap();
        assert_eq!(rows.len(), 3);
        for row in rows {
            assert_eq!(row.bucket_us, bucket_us);
            assert_eq!(row.bins.iter().sum::<u128>(), row.total_damage);
            assert_eq!(
                row,
                program.compact_trials(row.seed, &[]).unwrap().unwrap()[0]
            );
        }
    }
}

#[test]
fn prepared_gear_keeps_refinements_separate_and_restarts_weapon_rng_per_seed() {
    let source = include_str!("../../../../../presets/studio/baicang-scorch.nte");
    let refined = source.replace(
        "fork_jingmotingyuan refine=1",
        "fork_jingmotingyuan refine=5",
    );
    let prepare = |source: &str| {
        PreparedSourceScenario::new(source, Default::default(), &Default::default()).unwrap()
    };
    let trial = |program: &PreparedSourceScenario, seed| {
        program
            .compact_trials(seed, &[])
            .unwrap()
            .unwrap()
            .remove(0)
    };
    let first = prepare(source);
    let other = prepare(&refined);
    let original = trial(&first, 42);
    let upgraded = trial(&other, 42);
    assert_ne!(original.total_damage, upgraded.total_damage);
    assert_eq!(trial(&first, 43), trial(&prepare(source), 43));
    assert_eq!(trial(&first, 42), original);
    assert_eq!(trial(&other, 42), upgraded);
}

#[test]
fn compact_groups_split_silent_garden_at_independent_selections() {
    let source = include_str!("../../../../../presets/studio/baicang-linko.nte");
    let program =
        PreparedSourceScenario::new(source, Default::default(), &Default::default()).unwrap();
    // The first three draws for 43 are unique in this range. Later seeds
    // still share schedules even when none match the primary.
    let groups = program.grouped_rows((43..=54).collect());
    assert_eq!(groups[0].len(), 1);
    assert!(groups.iter().skip(1).any(|group| group.len() > 1));
    let seeds: Vec<_> = (44..93).collect();
    let shared = program.compact_trials(43, &seeds).unwrap().unwrap();
    assert!(shared.len() > 1 && shared.len() < 50);
    assert!(
        shared
            .windows(2)
            .any(|pair| pair[1].seed > pair[0].seed + 1)
    );
    // The next chunk can skip the speculative hits for other Arc sequences.
    let hint = program.arc_hint.get().unwrap();
    let buckets = hint.partition((43..93).collect());
    let matching = buckets.iter().find(|seeds| seeds.contains(&43)).unwrap();
    assert!(
        matching
            .iter()
            .copied()
            .eq(shared.iter().map(|row| row.seed))
    );
    // A three-seed chunk predicts only the first draw. The live run must
    // still check later Arc choices before releasing any companion.
    assert_independent_batches(&program, 43, 3);
    assert_independent_batches(&program, 43, 53);
}

fn assert_independent_batches(program: &PreparedSourceScenario, first: u64, count: u64) {
    let mut batches = program.run_batches(first, count);
    for seed in first..first + count {
        let row = batches.next().unwrap();
        let crate::simulation::SourceTrialOutcome::Completed(actual) = row.unwrap() else {
            panic!("expected successful trial")
        };
        let expected = program.compact_trials(seed, &[]).unwrap().unwrap();
        assert_eq!(actual, expected[0]);
    }
    assert!(batches.next().is_none());
}

const LACRIMOSA_A5: &str = "options duration=6 crit=random;
    lacrimosa char lvl=80/80 awakening=[5] talent=1;
    lacrimosa add stats cr%=0.45;
    target hp=100000000 def=0 resist%=0; target hp=200000000 def=0 resist%=0;
    active lacrimosa; lacrimosa skill; wait(6);";

#[test]
fn lacrimosa_a5_groups_exact_nightmare_overheal_per_seed() {
    for awakening in ["[5]", "5", "6"] {
        let source = LACRIMOSA_A5.replace("[5]", awakening);
        let program =
            PreparedSourceScenario::new(&source, Default::default(), &Default::default()).unwrap();
        let rows = program
            .compact_trials(42, &[43, 44, 45, 46, 47])
            .unwrap()
            .unwrap();
        assert_eq!(rows.len(), 6);
        assert!(rows.iter().any(|row| row.healing != rows[0].healing));
        for row in rows {
            assert!(row.healing[0] > 0.);
            assert_eq!(row.healing[0], row.healing[2]);
            assert_eq!(
                row,
                program.compact_trials(row.seed, &[]).unwrap().unwrap()[0]
            );
        }
    }
}

#[test]
fn lacrimosa_a5_falls_back_on_different_hp_or_unsafe_cap() {
    let prepare = |source: &str| {
        PreparedSourceScenario::new(source, Default::default(), &Default::default()).unwrap()
    };
    let seeds = [43, 44, 45, 46, 47];
    let rows = prepare(LACRIMOSA_A5)
        .compact_trials(42, &seeds)
        .unwrap()
        .unwrap();
    let most = rows
        .iter()
        .map(|row| row.damage_by_target[0])
        .max()
        .unwrap();
    // At exactly three times the largest damage above half HP, the strict
    // bound fails. One more initial HP permits sharing.
    let near_half = |margin: u128| {
        LACRIMOSA_A5.replace(
            "hp=100000000",
            &format!("hp={} max_hp=100000000", 50_000_000 + margin),
        )
    };
    let safe = prepare(&near_half(3 * most + 1));
    assert_eq!(safe.compact_trials(42, &seeds).unwrap().unwrap(), rows);
    for source in [
        near_half(3 * most),
        LACRIMOSA_A5.replace("talent=1", "talent=1 start_hp%=0.5"),
        LACRIMOSA_A5.replace(
            "lacrimosa char",
            "mint char lvl=80/80 awakening=0 talent=1; lacrimosa char",
        ),
    ] {
        let program = prepare(&source);
        assert_eq!(
            program.compact_trials(42, &seeds).unwrap().unwrap().len(),
            1
        );
        assert_independent_batches(&program, 42, 6);
    }
}

#[test]
fn compact_groups_share_only_hp_independent_fadia_transfers() {
    use crate::characters::fadia::effects::{ABILITY, PACKET};

    let source = "options stop=victory crit=random; fadia char lvl=80/80 awakening=0 talent=1; target hp=100000000 def=0 resist%=0; incoming fadia at=2 damage=300; active fadia; fadia skill; wait(3);";
    // At seed 43 the skill deals 1,241 before the incoming hit at 2s.
    // Leave the target alive with less than the requested 900 HP transfer.
    let low_hp = source.replace("hp=100000000", "hp=1750");
    for (script, count, transfer) in [(source, 3, 900), (low_hp.as_str(), 1, 509)] {
        let program =
            PreparedSourceScenario::new(script, Default::default(), &Default::default()).unwrap();
        let shared = program.compact_trials(43, &[44, 45]).unwrap().unwrap();
        assert_eq!(shared.len(), count);
        assert_eq!(
            shared[0].damage_by_source[&(0, ABILITY.into(), PACKET.into())],
            (transfer, 1)
        );
        assert_independent_batches(&program, 43, 3);
    }
}

#[test]
fn compact_groups_recheck_a_skipped_burst_after_a_lethal_energy_forecast() {
    let source = "options stop=victory strict=false crit=random;
        fadia char lvl=80/80 awakening=[2] talent=1 start_energy=0;
        fadia add stats cr%=0.45;
        target hp=6200 def=0 resist%=0;
        incoming fadia at=2 damage=10;
        incoming fadia at=8 damage=9000;
        active fadia; fadia skill; wait(3); fadia burst;";
    let program =
        PreparedSourceScenario::new(source, Default::default(), &Default::default()).unwrap();
    // Only the higher-damage seed predicts a kill at 8s and skips Burst.
    // The skipped forecast never enters the live damage ledger.
    let mut rows = program.run_batches(46, 2);
    for seed in [46, 47] {
        let expected = program.compact_trials(seed, &[]).unwrap().unwrap();
        assert_eq!(expected[0].absolute_elapsed_us < 8_000_000, seed == 46);
        let crate::simulation::SourceTrialOutcome::Completed(actual) =
            rows.next().unwrap().unwrap()
        else {
            panic!("expected successful trial")
        };
        assert_eq!(actual, expected[0]);
    }
}

#[test]
fn compact_groups_detect_temperance_on_spread_after_adler_revives() {
    // Adler is dead for the initial Scorch. His first draw is made by
    // Zankou's spread callback after Iroi brings him back.
    let source = "options stop=victory crit=fixed;
        zankou char lvl=20/20 awakening=[1] talent=1 start_cycle=100;
        lacrimosa char lvl=80/80 awakening=0 talent=1;
        iroi char lvl=80/80 awakening=0 talent=8 start_energy=100 start_moon=100;
        adler char lvl=80/80 awakening=0 talent=1 start_hp=100;
        target hp=100000000 def=0 resist%=0 original_atk=1000;
        incoming adler at=100ms damage=100;
        active zankou; wait(0.3); lacrimosa swap; wait(2);
        iroi swap; iroi burst; wait(1);
        set iroi.res.cycle=0; adler swap; wait(2);
        set adler.res.cycle=0; zankou swap; zankou attack; wait(2);";
    let program =
        PreparedSourceScenario::new(source, Default::default(), &Default::default()).unwrap();
    assert_eq!(
        program.compact_trials(1, &[2, 7]).unwrap().unwrap().len(),
        1
    );
    assert_independent_batches(&program, 1, 7);
}

#[test]
fn compact_groups_split_nova_choices_even_with_identical_arc_draws() {
    use crate::formula::Ratio;
    use crate::simulation::tests::support::{isolate_atk_damage, prepare_source_with};

    let targets = "target hp=100000000 def=0 resist%=0; ".repeat(10);
    let program = prepare_source_with(
        &format!(
            "options stop=victory crit=random;
            blackbird char lvl=80/80 awakening=0 talent=1;
            daffodil char lvl=80/80 awakening=0 talent=1;
            nitsa char lvl=80/80 awakening=1 talent=1;
            baicang char lvl=80/80 awakening=0 talent=1;
            baicang add weapon=fork_jingmotingyuan refine=1 lvl=80/80;
            {targets} active nitsa;
            nitsa skill; wait(2); nitsa attack; wait(13); baicang swap; baicang arc; wait(1);"
        ),
        |config| {
            for member in &mut config.actors {
                let stats = &mut member.actor.static_stats;
                isolate_atk_damage(stats);
                stats.mental_damage_bonus = Ratio::zero();
                stats.cycle_intensity = Ratio::zero();
            }
            // Nitsa's second hit can push her contribution past Blackbird's
            // cap of 1,000 independently on each target.
            config.actors[0].actor.static_stats.base_atk = 1;
            let nitsa = &mut config.actors[2].actor.static_stats;
            nitsa.atk = Ratio {
                numerator: 5800,
                denominator: 1,
            };
            nitsa.crit_rate = Ratio {
                numerator: 1,
                denominator: 2,
            };
            nitsa.crit_damage_bonus = Ratio {
                numerator: 1,
                denominator: 1,
            };
            nitsa.cycle_intensity = Ratio {
                numerator: 60,
                denominator: 1,
            };
        },
    );
    // All three seeds have the same Arc draw but distinct Nova owners.
    // Avoid retrying 43 and 44 together after 42 fails to share.
    let groups = program.grouped_rows(vec![42, 43, 44]);
    assert_eq!(groups.len(), 1);
    assert_eq!(groups[0].len(), 1);
    // A larger batch also contains matching choices worth retrying.
    let groups = program.grouped_rows((42..92).collect());
    assert!(groups.len() > 1);
    assert!(groups[1..].iter().all(|group| group.len() > 1));
    assert_independent_batches(&program, 42, 50);
}

#[test]
fn compact_groups_keep_chiz_market_and_coin_amounts_per_seed() {
    let held = "options stop=victory crit=random;
        chiz char lvl=80/80 awakening=6 talent=8;
        target hp=1000000000 lvl=80 resist%=0.2;
        target hp=1000000000 lvl=80 resist%=0.2;
        active chiz; chiz burst; chiz skill[hold=4s,stocks=2]; wait(10);";
    for source in [
        held,
        include_str!("../../../../../presets/studio/solo-chiz.nte"),
        include_str!("../../../../../presets/studio/chiz-charge.nte"),
    ] {
        let program =
            PreparedSourceScenario::new(source, Default::default(), &Default::default()).unwrap();
        let rows = program
            .compact_trials(42, &[43, 44, 45, 46, 47, 48, 49])
            .unwrap()
            .unwrap();
        assert!(rows.len() > 1, "{source}");
        for row in rows {
            assert_eq!(
                row,
                program.compact_trials(row.seed, &[]).unwrap().unwrap()[0]
            );
        }
    }
}

#[test]
fn compact_groups_split_chiz_debt_and_fall_back_on_exact_balance_queries() {
    // At A0 the investment consists entirely of borrowed principal. A loss
    // leaves debt after withdrawal, while a gain leaves spendable Grain.
    let source = "options stop=victory crit=fixed;
        chiz char lvl=80/80 awakening=0 talent=8;
        target hp=1000000000 lvl=80 resist%=0.2;
        active chiz; chiz burst; chiz skill; wait(8); chiz skill; wait(2);";
    let prepare = |source: &str| {
        PreparedSourceScenario::new(source, Default::default(), &Default::default()).unwrap()
    };
    let program = prepare(source);
    let seeds = (43..58).collect::<Vec<_>>();
    let rows = program.compact_trials(42, &seeds).unwrap().unwrap();
    assert!(rows.len() > 1 && rows.len() <= seeds.len());
    assert_independent_batches(&program, 42, 16);
    for resource in ["grains", "loans"] {
        let program = prepare(&format!(
            "{source} if .chiz.res.{resource} > 0 {{ chiz attack; }}"
        ));
        assert_eq!(
            program.compact_trials(42, &seeds).unwrap().unwrap().len(),
            1
        );
        assert_independent_batches(&program, 42, 4);
    }
}

#[test]
fn compact_groups_share_temperance_until_a_break_transition_differs() {
    // The first draws are resistance (0), attack (2) and Break (7).
    // Leave 0.3 gauge after entry so Lacrimosa's 0.283 packet depletes
    // only the third bar. A larger bar can share the different losses.
    // The QTE applies Scorch at World 930483 us. Burst pauses the expiry
    // clock, and the observation-only event counts at the exact endpoint.
    for (gauge, duration, shared, extra) in [("0.3", 15_930_483, 2, 1), ("90", 15_930_482, 3, 0)] {
        let source = format!(
            "options duration={duration}us crit=fixed;
            adler char lvl=80/80 awakening=0 talent=1 start_cycle=100;
            lacrimosa char lvl=80/80 awakening=0 talent=1;
            target hp=100000000 def=1080 resist%=0.2 original_atk=1000
                break_gauge=100 broken_duration=3;
            active adler; lacrimosa swap; wait(2);
            set target.t0.break_gauge={gauge}; lacrimosa attack; wait(1);
            lacrimosa burst; wait(20);"
        );
        let program =
            PreparedSourceScenario::new(&source, Default::default(), &Default::default()).unwrap();
        let rows = program.compact_trials(0, &[2, 7]).unwrap().unwrap();
        assert_eq!(rows.len(), shared);
        assert!(rows[0].absolute_elapsed_us > duration);
        assert_eq!(rows[1].events, rows[0].events + extra);
        assert_ne!(rows[0].total_damage, rows[1].total_damage);
        assert_independent_batches(&program, 0, 8);
    }
}

#[test]
fn compact_groups_match_independent_temperance_refreshes_during_bursts() {
    for source in [
        include_str!("../../../../../presets/studio/zankou-break.nte"),
        include_str!("../../../../../presets/studio/baicang-scorch.nte"),
    ] {
        let program =
            PreparedSourceScenario::new(source, Default::default(), &Default::default()).unwrap();
        let groups = program.grouped_rows((42..74).collect());
        assert!(groups.iter().any(|rows| rows.len() > 1), "{source}");
        for rows in groups {
            for row in rows.skip(1) {
                let row = row.unwrap();
                let expected = program.compact_trials(row.seed, &[]).unwrap().unwrap();
                assert_eq!(row, expected[0]);
            }
        }
    }
}

#[test]
fn compact_groups_fall_back_for_damage_dependent_control_and_independent_random_effects() {
    let injured = JIUYUAN_A2.replace(
        "active shinku;",
        "incoming zero at=1 damage=5000; active shinku;",
    );
    for source in [
        injured.as_str(),
        "options stop=victory crit=random; exe char lvl=80/80 awakening=0 talent=1; target hp=100000000 def=0 resist%=0; target hp=100000000 def=0 resist%=0; active exe; exe attack; wait(1);",
        "options stop=victory crit=random; mint char lvl=80/80 awakening=0 talent=1; target hp=100000000 def=0 resist%=0; active mint; mint attack; wait(1); if .target.hp > 100 { mint attack; }",
        "options duration=4 crit=random stop=victory; mint char lvl=80/80 awakening=0 talent=1; target hp=1 def=0 resist%=0; active mint; mint attack; wait(1);",
    ] {
        let program =
            PreparedSourceScenario::new(source, Default::default(), &Default::default()).unwrap();
        assert_eq!(
            program
                .compact_trials(43, &[44, 45])
                .unwrap()
                .unwrap()
                .len(),
            1
        );
        for (index, row) in program.run_batches(43, 3).enumerate() {
            let crate::simulation::SourceTrialOutcome::Completed(actual) = row.unwrap() else {
                panic!("expected successful trial")
            };
            let expected = program
                .compact_trials(43 + index as u64, &[])
                .unwrap()
                .unwrap();
            assert_eq!(actual, expected[0]);
        }
    }
}

#[test]
fn compact_groups_keep_seed_order_across_groups_and_abandon_an_unsafe_companion() {
    // When all seeds are grouped, seed 51 is the first crit that crosses
    // half HP. The first seed alone stays above the threshold.
    let script = "options stop=victory seed=42 crit=random;
        mint char lvl=80/80 awakening=0 talent=1 start_energy=0;
        target hp=640 max_hp=640 def=0 resist%=0;
        active mint; while .time < 3 { mint attack; wait(1); }";
    let program =
        PreparedSourceScenario::new(script, Default::default(), &Default::default()).unwrap();
    let companions: Vec<_> = (43..=51).collect();
    let rows = program
        .compact_trials(42, &companions[..8])
        .unwrap()
        .unwrap();
    assert_eq!(rows.len(), 9);
    assert!(rows.iter().all(|row| row.total_damage < 320));
    assert!(program.compact_trials(51, &[]).unwrap().unwrap()[0].total_damage >= 320);
    assert_eq!(
        program
            .compact_trials(42, &companions)
            .unwrap()
            .unwrap()
            .len(),
        1
    );
    let multiple = script.replace(
        "target hp=640 max_hp=640",
        "target hp=10000000 def=0 resist%=0; target hp=20000000",
    );
    let program =
        PreparedSourceScenario::new(&multiple, Default::default(), &Default::default()).unwrap();
    let mut groups = program.run_batches(42, 203);
    for seed in 42..245 {
        let crate::simulation::SourceTrialOutcome::Completed(actual) =
            groups.next().unwrap().unwrap()
        else {
            panic!("expected successful trial")
        };
        assert_eq!(actual.seed, seed);
        assert_eq!(actual.damage_by_target.len(), 2);
        assert_eq!(
            actual,
            program.compact_trials(seed, &[]).unwrap().unwrap()[0]
        );
    }
    assert!(groups.next().is_none());

    let mut overflowing = program.run_batches(u64::MAX - 1, 3);
    for seed in [u64::MAX - 1, u64::MAX] {
        let crate::simulation::SourceTrialOutcome::Completed(row) =
            overflowing.next().unwrap().unwrap()
        else {
            panic!("expected successful trial")
        };
        assert_eq!(row.seed, seed);
    }
    assert_eq!(
        overflowing.next().unwrap().err().as_deref(),
        Some("seed overflow")
    );
    assert!(overflowing.next().is_none());
}

#[test]
fn relaxed_energy_wait_requires_an_actual_scheduled_gain() {
    for (initial, funded) in [(119, true), (0, false)] {
        let program = delayed_attack(&format!(
            "options stop=victory strict=false crit=fixed;
            sakiri char lvl=80/80 awakening=0 talent=1 start_energy={initial};
            target hp=100000000 def=0 resist%=0; active sakiri;
            sakiri attack; wait(0); sakiri burst; wait(1);"
        ));
        let result = program.run(42).unwrap();
        assert!(result.report.success, "{:?}", result.diagnostic);
        let block = &result.report.rotation_blocks[0];
        assert_eq!(block.skipped, !funded);
        assert_eq!(block.wait_us, if funded { 1_200_000 } else { 0 });
    }
}

#[test]
fn compact_groups_keep_dynamic_overcap_damage_only_when_recorded() {
    // At A6 the domain grants another 30% CRIT Rate. Resistance varies
    // independently, even when every actor-rate roll guarantees a crit.
    for strict in [true, false] {
        let source = format!(
            "options strict={strict} duration=12 crit=random;
            adler char lvl=80/80 awakening=0 talent=1 start_cycle=100;
            lacrimosa char lvl=80/80 awakening=0 talent=1;
            baicang char lvl=80/80 awakening=[6] talent=8;
            baicang add stats cr%=0.7;
            target hp=100000000 def=1080 resist%=0.2 original_atk=1000;
            active adler; lacrimosa swap; wait(2); baicang swap; wait(2); baicang burst; baicang attack:3; wait(8);"
        );
        let program =
            PreparedSourceScenario::new(&source, Default::default(), &Default::default()).unwrap();
        let rows = program.compact_trials(0, &[2, 7]).unwrap().unwrap();
        assert_eq!(rows.len(), 3);
        if strict {
            assert!(rows.iter().all(|row| row.crit_overcap.is_empty()));
        } else {
            assert_ne!(
                rows[0].crit_overcap[2].over_damage,
                rows[1].crit_overcap[2].over_damage
            );
        }
        assert_independent_batches(&program, 0, 8);
        let guarded = format!("{source} if .baicang.res.words > 0 {{ baicang attack; }} wait(12);");
        let guarded = guarded.replace("wait(8);", "wait(1);");
        let program =
            PreparedSourceScenario::new(&guarded, Default::default(), &Default::default()).unwrap();
        assert_eq!(
            program.compact_trials(0, &[2, 7]).unwrap().unwrap().len(),
            1
        );
    }
}

#[test]
fn compact_groups_recheck_input_windows_woken_by_temperance_expiry() {
    // At 15.930483 s only seed 2 sees an ATK expiry. The extra probe
    // selects Jump instead of Dash, or a Skill inside the Rider window.
    for source in [
        "options stop=victory crit=fixed stamina_capacity=100 initial_stamina=100
            stamina_use_efficiency%=1 stamina_recovery_rate=10;
        adler char lvl=80/80 awakening=0 talent=1 start_cycle=100;
        lacrimosa char lvl=80/80 awakening=0 talent=1;
        daffodil char lvl=80/80 awakening=0 talent=1;
        target hp=100000000 def=1080 resist%=0.2 original_atk=1000;
        active adler; lacrimosa swap; wait(3); daffodil swap; wait_until(14);
        daffodil dash[critical=true]; daffodil attack;
        if .daffodil.normal == 3 { daffodil jump; } else { daffodil dash; } wait(1);",
        "options strict=false duration=20 crit=fixed;
        adler char lvl=80/80 awakening=0 talent=1 start_cycle=100;
        lacrimosa char lvl=80/80 awakening=0 talent=1 +params=[technique=rider];
        target hp=100000000 def=1080 resist%=0.2 original_atk=1000;
        active adler; lacrimosa swap; wait_until(15.33);
        lacrimosa skill; lacrimosa skill; wait(4);",
    ] {
        let program =
            PreparedSourceScenario::new(source, Default::default(), &Default::default()).unwrap();
        for (primary, other) in [(0, 2), (2, 0)] {
            let rows = program.compact_trials(primary, &[other]).unwrap().unwrap();
            assert_eq!(rows.len(), 1);
        }
        assert_independent_batches(&program, 0, 8);
    }
}
