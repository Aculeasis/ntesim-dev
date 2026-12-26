use crate::simulation::PreparedSourceScenario;

use crate::simulation::tests::support::run_source as run;

#[test]
fn source_chiz_initial_savings_compound_exactly_beyond_u128_without_query_rng() {
    let result = run(include_str!(
        "../../../../../presets/native/finance-control.nte"
    ));
    assert!(
        result.report.success && result.report.execution_completed,
        "{:?}",
        result.diagnostic
    );
    let actor = serde_json::to_value(&result.report.final_actor_states[0]).unwrap();
    let pool = &actor["fractional_resources"]["chiz.grain"];
    assert_eq!(pool["conserved"], true);
    let (_, current_den) = pool["current"].as_str().unwrap().split_once('/').unwrap();
    assert!(current_den.len() > 39);
    assert!(result.report.reaction_rng.is_none());
}

#[test]
fn source_chiz_normal_only_applies_a2_and_r3_from_battle_entry() {
    for (awakening, expected) in [("[2]", 495), ("[1,3,6]", 675)] {
        let result = run(&format!(
            "options duration=2;
            chiz char lvl=80/80 awakening={awakening} talent=1;
            target hp=100000000 def=0 resist%=0; active chiz;
            if !.chiz.debt.active {{let assertion_failure=1/0;}}
            chiz attack;
            wait_until(2);
            if !.chiz.surplus.active || .chiz.res.grains!={expected}
                {{let assertion_failure=1/0;}}"
        ));
        assert!(
            result.report.success && result.report.execution_completed,
            "{:?}",
            result.diagnostic
        );
        super::assert_native_replay(&result);
    }
}

#[test]
fn source_chiz_grain_availability_owns_mode_and_market_repays_before_savings() {
    let prefix = "options stop=victory crit=random;
        chiz char lvl=80/80 awakening=0 talent=1 start_grains=500 start_loans=100;
        target hp=100000000 def=0 resist%=0; active chiz;";
    for (starting_grain, expected_grain, mode_check) in [
        (0, "0", "!.chiz.debt.active || .chiz.surplus.active"),
        (500, "665.5", ".chiz.debt.active || !.chiz.surplus.active"),
    ] {
        let result = run(&format!(
            "{} if {mode_check} {{let assertion_failure=1/0;}}
            wait(3);
            if .chiz.res.grains!={expected_grain} || .chiz.res.loans!=100 {{let assertion_failure=1/0;}}",
            prefix.replace("awakening=0", "awakening=2").replace(
                "start_grains=500",
                &format!("start_grains={starting_grain}")
            ),
        ));
        assert!(
            result.report.success && result.report.execution_completed,
            "{:?}",
            result.diagnostic
        );
    }
    let result = run(&format!(
        "{prefix}
        if .chiz.res.grains!=500 || .chiz.res.loans!=100
            || .chiz.debt.active || !.chiz.surplus.active {{let assertion_failure=1/0;}}
        chiz burst;
        if !.chiz.market.active || .chiz.debt.active || !.chiz.surplus.active
            || .chiz.mods.market<=0 || .chiz.mods.market>7 {{let assertion_failure=1/0;}}
        while .chiz.mods.market>0 {{wait(.chiz.mods.market);}}
        if .chiz.market.active || .chiz.mods.market!=0
            || .chiz.res.grains!=400 || .chiz.res.loans!=0 {{let assertion_failure=1/0;}}"
    ));
    assert!(
        result.report.success && result.report.execution_completed,
        "{:?}",
        result.diagnostic
    );
    let entry = result
        .report
        .trace
        .iter()
        .find(|event| event.event_kind == "chiz_market_entry")
        .unwrap();
    let wait = result
        .occurrences
        .iter()
        .rfind(|occurrence| occurrence.kind == crate::simulation::SourceOccurrenceKind::Wait)
        .unwrap();
    // The market is born inside the cinematic and retains all seven World seconds.
    assert!(entry.time_us < 4_250_937);
    assert_eq!(wait.completed_us.unwrap(), 4_250_937 + 7_000_000);
    let replay =
        crate::simulation::run_game_scenario_report(&result.request, &Default::default()).unwrap();
    let actual = serde_json::to_value(&result.report).unwrap();
    let replay = serde_json::to_value(replay).unwrap();
    for (key, value) in actual.as_object().unwrap() {
        assert!(
            value == &replay[key],
            "Chiz seeded resource replay field {key}"
        );
    }
    let baseline = run(&format!("{prefix} chiz burst; wait(7);"));
    super::assert_same_combat(&result.report, &baseline.report);
}

#[test]
fn source_chiz_a5_entry_grant_remains_separate_from_authored_initial_savings() {
    let result = run("options stop=victory crit=fixed;
        chiz char lvl=80/80 awakening=[5] talent=1 start_grains=1;
        target hp=100000000 def=0 resist%=0; active chiz;
        if .chiz.res.grains!=15000 {let assertion_failure=1/0;}");
    assert!(
        result.report.success && result.report.execution_completed,
        "{:?}",
        result.diagnostic
    );
    let actor = serde_json::to_value(&result.report.final_actor_states[0]).unwrap();
    let pool = &actor["fractional_resources"]["chiz.grain"];
    for (field, expected) in [("initial", 1), ("granted", 15000), ("overflow", 1)] {
        assert_eq!(
            pool[field],
            serde_json::json!(format!("{}/{}", expected, 1)),
            "{field}"
        );
    }
    assert_eq!(pool["conserved"], true);
    let paid = run("options stop=victory crit=fixed;
        chiz char lvl=80/80 awakening=[5] talent=1 start_grains=1 start_loans=100;
        target hp=100000000 def=0 resist%=0; active chiz;
        if .chiz.res.grains!=14901 || .chiz.res.loans!=0 {let assertion_failure=1/0;}");
    assert!(
        paid.report.success && paid.report.execution_completed,
        "{:?}",
        paid.diagnostic
    );
    let actor = serde_json::to_value(&paid.report.final_actor_states[0]).unwrap();
    assert_eq!(
        actor["fractional_resources"]["chiz.loan_debt"]["spent"],
        serde_json::json!("100/1")
    );
}

#[test]
fn source_chiz_initial_resources_validate_owner_level_and_awakening() {
    for (name, awakening, parameter) in [
        ("mint", "0", "start_grains=0"),
        ("chiz", "0", "start_grains=15000.000001"),
        ("chiz", "0", "start_loans=15001"),
        ("chiz", "1", "start_grains=16500.1"),
        ("chiz", "0", "start_loans=-1"),
    ] {
        let source = format!(
            "options duration=1; {name} char lvl=80/80 awakening={awakening}
            talent=1 {parameter}; target hp=100000000 def=0 resist%=0; active {name};"
        );
        assert!(
            PreparedSourceScenario::new(&source, Default::default(), &Default::default()).is_err(),
            "{parameter}"
        );
    }
    let result = run("options stop=victory crit=fixed;
        chiz char lvl=80/80 awakening=1 talent=1 start_grains=16500 start_loans=16500;
        target hp=100000000 def=0 resist%=0; active chiz;
        if .chiz.res.grains!=16500 || .chiz.res.loans!=16500 {let assertion_failure=1/0;}");
    assert!(result.report.success && result.report.execution_completed);
    super::assert_native_replay(&result);
    for (amount, valid) in [(500, true), (501, false)] {
        let source = format!(
            "options stop=victory crit=fixed;
            chiz char lvl=1/20 awakening=0 talent=1 start_grains={amount} start_loans=500;
            target hp=100000000 def=0 resist%=0; active chiz;
            if .chiz.res.grains!=500 || .chiz.res.loans!=500 {{let assertion_failure=1/0;}}"
        );
        let program = PreparedSourceScenario::new(&source, Default::default(), &Default::default());
        if valid {
            let result = program.unwrap().run(42).unwrap();
            assert!(result.report.success && result.report.execution_completed);
        } else {
            assert!(program.is_err());
        }
    }
}

#[test]
fn source_chiz_saved_identity_retains_explicit_zero_principal() {
    let source = "options stop=victory crit=fixed;
        chiz char lvl=80/80 awakening=0 talent=1 start_grains=0 start_loans=0;
        target hp=100000000 def=0 resist%=0; active chiz;";
    let mut compiled = crate::dsl::source::compile_response(&crate::dsl::compiler::SourceRequest {
        source: source.into(),
        limits: Default::default(),
    });
    assert!(compiled.diagnostics.is_empty());
    assert_eq!(
        compiled.party.as_ref().unwrap().actors[0]
            .initial_resources
            .loans
            .unwrap()
            .numerator,
        0
    );
    let roundtrip = serde_json::from_slice(&serde_json::to_vec(&compiled).unwrap()).unwrap();
    let result = crate::simulation::run_compiled_source(&roundtrip, &Default::default()).unwrap();
    assert!(result.execution.unwrap().report.execution_completed);
    compiled.compiled.as_mut().unwrap().request.actors[0]
        .initial_resources
        .loans = None;
    assert!(crate::simulation::run_compiled_source(&compiled, &Default::default()).is_err());
}

#[test]
fn chiz_off_field_hold_keeps_its_remaining_duration_through_an_ally_burst() {
    for (hold, pulses, full) in [("7s,stocks=3", 16, 4), ("4s", 7, 0), ("2s,stocks=3", 0, 0)] {
        let result = run(&format!(
            "options stop=victory swap_delay=200ms;
             chiz char lvl=80/80 awakening=6 talent=8;
             jiuyuan char lvl=80/80 awakening=1 talent=8;
             target hp=1000000000 lvl=80 resist%=0.2; active chiz;
             chiz skill[hold={hold}]; jiuyuan swap; jiuyuan burst; wait(8);"
        ));
        let report = &result.report;
        assert!(report.execution_completed, "{:?}", result.diagnostic);
        let times = |effect: &str| {
            report
                .hit_receipts
                .iter()
                .filter(|hit| {
                    hit.command_index == Some(0)
                        && report.hit_metadata(hit).unwrap().packet.damage_effect_id == effect
                })
                .map(|hit| hit.time_us)
                .collect::<Vec<_>>()
        };
        let hits = times("GE_Player_Chiichan073_Skill2_Damage");
        assert_eq!(hits.len(), pulses, "{hold}");
        if pulses > 0 {
            assert_eq!(hits[0], 2_513_136 + 5_599_441);
        }
        assert_eq!(
            times("GE_Player_Chiichan073_Skill3_Damage").len()
                + times("GE_Player_Chiichan073_Skill4_Damage").len(),
            full
        );
        super::assert_native_replay(&result);
    }
}

#[test]
fn chiz_returning_burst_parks_the_previous_held_finisher() {
    let burst = 4_250_937;
    // The Burst starts before the first follow-up or during that contact's hit pause.
    for (swap_ms, first) in [(200, 6_797_725 + burst), (250, 6_797_725)] {
        let result = run(&format!(
            "options stop=victory swap_delay={swap_ms}ms;
             chiz char lvl=80/80 awakening=6 talent=8;
             jiuyuan char lvl=80/80 awakening=1 talent=8;
             target hp=1000000000 lvl=80 resist%=0.2; active chiz;
             chiz skill[hold=7s,stocks=3]; jiuyuan swap; jiuyuan skill; jiuyuan attack:5;
             chiz swap; chiz burst; wait(2);"
        ));
        let report = &result.report;
        assert!(report.execution_completed, "{:?}", result.diagnostic);
        let times: Vec<_> = report
            .hit_receipts
            .iter()
            .filter(|hit| {
                hit.command_index == Some(0)
                    && report.hit_metadata(hit).unwrap().packet.damage_effect_id
                        == "GE_Player_Chiichan073_Skill4_Damage"
            })
            .map(|hit| hit.time_us)
            .collect();
        assert_eq!(
            times,
            [first, 6_991_706 + burst, 7_156_007 + burst],
            "{swap_ms} ms"
        );
        super::assert_native_replay(&result);
    }
}

#[test]
fn chiz_reserved_full_still_reports_the_empty_stock_timer() {
    let source = "options stop=victory swap_delay=200ms;
        chiz char lvl=80/80 awakening=[1,2,3,4,5,6] talent=8;
        hathor char lvl=80/80 awakening=[] talent=8;
        target hp=1000000000 lvl=80 resist%=0.2; active chiz;
        chiz skill[hold=6s,stocks=2]; chiz skill;
        if !.chiz.skill.ready && .chiz.skill.cd + .time == 3 { hathor swap; }
        else { chiz attack; }
        wait_until(3);
        if .chiz.res.skill_stocks != 1 || .chiz.skill.cd { let fail=1/0; }";
    let result = run(source);
    let empty = run(&source.replace(
        "!.chiz.skill.ready && .chiz.skill.cd + .time == 3",
        ".chiz.res.skill_stocks == 0",
    ));
    assert!(result.report.execution_completed, "{:?}", result.diagnostic);
    assert!(matches!(
        result.request.actions[2],
        crate::simulation::GameActionCommand::SwitchActor { .. }
    ));
    super::assert_same_combat(&result.report, &empty.report);
    super::assert_native_replay(&result);
}

#[test]
fn source_chiz_stocks_refill_on_native_deadlines_and_hoarding_follows_field_control() {
    let result = run("options stop=victory crit=random;
        chiz char lvl=80/80 awakening=0 talent=1 start_grains=0;
        mint char lvl=80/80 awakening=0 talent=1;
        target hp=100000000 def=0 resist%=0; active mint;
        if .chiz.res.skill_stocks!=3 || .chiz.hoarding.active || .chiz.out_of_combat.active {let assertion_failure=1/0;}
        for let i=0; i<2; i=i+1 {
            wait_until(i*6);
            chiz swap;
            if !.chiz.hoarding.active || .chiz.res.skill_stocks!=3 {let assertion_failure=1/0;}
            let start=.time;
            chiz skill;
            if .chiz.res.skill_stocks!=2 {let assertion_failure=1/0;}
            mint swap;
            if .chiz.hoarding.active || .chiz.res.skill_stocks!=2 {let assertion_failure=1/0;}
            wait_until(start+2.999999);
            if .chiz.res.skill_stocks!=2 {let assertion_failure=1/0;}
            wait(0.000001);
            if .chiz.res.skill_stocks!=3 {let assertion_failure=1/0;}
        }");
    assert!(
        result.report.success && result.report.execution_completed,
        "{:?}; {:?}",
        result.diagnostic,
        result.report.halt_diagnostic
    );
    assert_eq!(
        result
            .report
            .trace
            .iter()
            .filter(|event| event.event_kind == "chiz_skill_stock_refill")
            .count(),
        2
    );
    super::assert_native_replay(&result);
}

#[test]
fn source_chiz_stock_query_is_available_and_unknown_names_fail() {
    let prefix = "options duration=1 crit=random;
        chiz char lvl=80/80 awakening=0 talent=1;
        target hp=100000000 def=0 resist%=0; active chiz;";
    let result = run(&format!("{prefix} wait(.chiz.res.skill_stocks);"));
    assert!(result.report.success, "{:?}", result.diagnostic);
    super::assert_native_replay(&result);
    for (field, message) in [
        ("res.unknown", "Unknown resource"),
        ("res.stocks", "Unknown resource"),
        ("unknown.active", "Unknown state"),
    ] {
        let result = run(&format!("{prefix} wait(.chiz.{field});"));
        let diagnostic = result.diagnostic.unwrap();
        assert!(diagnostic.message.contains(message), "{diagnostic:?}");
        assert!(diagnostic.loc.length > 0);
        assert!(!result.report.execution_completed);
    }
}
