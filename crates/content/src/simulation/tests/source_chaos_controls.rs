fn source(actions: &str) -> String {
    format!(
        "options stop=victory crit=random seed=42;
        chaos char lvl=80/80 awakening=0 talent=1 start_energy=0;
        target hp=100000000 def=1080 resist%=0;
        target hp=100000000 def=1080 resist%=0; active chaos; {actions}"
    )
}

use crate::simulation::tests::support::run_exported_source as run;

use crate::simulation::tests::support::assert_completed_source as completed;

#[test]
fn source_chaos_held_combo_preserves_the_last_normal_and_caused_pause() {
    let result = run(&source(
        "chaos attack:2; chaos attack; chaos attack[hold=200ms];",
    ));
    completed(&result);
    assert_eq!(result.occurrences[2].completed_us, Some(1_293_112));
    assert_eq!(result.occurrences[3].started_us, 1_293_112);
    assert_eq!(result.report.hit_receipts.len(), 14);
    let hits: Vec<_> = result
        .report
        .hit_receipts
        .iter()
        .filter(|hit| hit.target_index == 0)
        .map(|hit| hit.time_us)
        .collect();
    assert_eq!(
        hits,
        [
            214_573, 558_630, 720_754, 1_136_728, 1_293_112, 1_479_603, 2_196_570
        ]
    );
    let value = serde_json::to_value(&result.report).unwrap();
    assert_eq!(
        value["final_actor_states"][0]["fractional_resources"]["chaos.crime"]["current"],
        serde_json::json!("126/1")
    );

    let observed = run(&source("chaos attack:2; chaos attack; wait_until(2);"));
    let baseline = run(&source(
        "chaos attack:3; if 0 {chaos attack[hold=200ms];} wait_until(2);",
    ));
    completed(&observed);
    super::assert_same_combat(&observed.report, &baseline.report);
}

#[test]
fn source_chaos_verdict_inherits_remaining_pause_before_reading_crime() {
    let text = source(
        "chaos attack:5, skill, attack; chaos burst; delay(280ms);
         chaos attack:3, attack[hold=500ms], attack;",
    )
    .replace("start_energy=0", "start_energy=100");
    let result = run(&text);
    completed(&result);
    let (&command, _) = result.request.hold_inputs.iter().next().unwrap();
    let press = result.request.actions[command].timestamp_us();
    let read = result
        .report
        .trace
        .iter()
        .find(|event| event.event_kind == "chaos_verdict_read")
        .unwrap();
    // N3 landed 1,571 µs before Verdict. The remaining pause puts the
    // 990 → 1,000 Crime tick 4,901 µs before the read, funding Settlement.
    let remaining = 19_800 - 1_571;
    assert_eq!(read.time_us - press, 899_451 + remaining);
    let hits = result
        .report
        .hit_receipts
        .iter()
        .filter(|hit| hit.command_index == Some(command) && hit.target_index == 0)
        .map(|hit| hit.time_us - press)
        .collect::<Vec<_>>();
    let settle = read.time_us - press;
    assert_eq!(
        hits,
        [
            167_196 + remaining,
            883_187 + remaining,
            settle + 65_847,
            settle + 431_182 + 185_253,
        ]
    );
}

#[test]
fn source_chaos_verdict_window_reaches_post_recovery_continuations_in_two_funded_cycles() {
    let result = run(include_str!(
        "../../../../../examples/chaos-verdict-continuations.nte"
    ));
    completed(&result);
    // Lead1s + stage1 .898334 + strict full-stage1.060001 + .370506 caused pause.
    assert_eq!(result.occurrences[0].completed_us, Some(3_328_841));
    assert_eq!(result.occurrences[1].started_us, 3_328_841);
    assert_eq!(result.report.hit_receipts.len(), 168);
    let value = serde_json::to_value(&result.report).unwrap();
    let crime = &value["final_actor_states"][0]["fractional_resources"]["chaos.crime"];
    // Six chains grant6*382; each full stage spends1000 once across both dummies.
    for (field, amount) in [
        ("granted", 2292),
        ("spent", 2000),
        ("overflow", 292),
        ("current", 1000),
    ] {
        assert_eq!(
            crime[field],
            serde_json::json!(format!("{}/{}", amount, 1)),
            "{field}"
        );
    }
    assert_eq!(result.request.hold_inputs.len(), 4);
}

#[test]
fn source_chaos_continuation_keeps_the_old_form_gate_but_uses_the_live_new_row() {
    let text =
        source("chaos burst; wait_until(14); chaos attack[hold=1]; chaos attack[hold=100ms];")
            .replace("start_energy=0", "start_energy=100 start_crime=1000");
    let result = run(&text);
    completed(&result);
    // Transformed stage1 .899451, full predicate1.060001 and two .185253 pauses.
    // The parent captures form at14s; form naturally expires at14.718888s.
    assert_eq!(result.occurrences[2].completed_us, Some(17_329_958));
    let command = result.occurrences[3].command_indices[0];
    let hits: Vec<_> = result
        .report
        .hit_receipts
        .iter()
        .filter(|hit| hit.command_index == Some(command) && hit.target_index == 0)
        .collect();
    assert_eq!(hits.len(), 2);
    assert_eq!(
        result
            .report
            .hit_metadata(hits[0])
            .unwrap()
            .packet
            .damage_effect_id,
        "GE_Player_Chaos_Branch1_Damage"
    );
    assert_eq!(hits[0].time_us, 17_496_649);
    let value = serde_json::to_value(&result.report).unwrap();
    assert_eq!(
        value["final_actor_states"][0]["fractional_resources"]["chaos.crime"]["spent"],
        serde_json::json!("1000/1")
    );
}

#[test]
fn source_chaos_long_hold_uses_neutral_verdict_when_the_normal_cannot_fit_it() {
    let play = |next: &str| {
        run(&source(&format!("chaos attack; {next}"))
            .replace("start_energy=0", "start_energy=0 start_crime=978"))
    };
    // The first Normal grants 22 Crime. A 1 s hold exceeds even the
    // hitstop-adjusted recovery, so it must pay its entire lead-in afterward.
    let straight = play("chaos attack[hold=1s];");
    let guarded = play("if .chaos.res.crime >= 1000 { chaos attack[hold=1s]; }");
    for result in [&straight, &guarded] {
        completed(result);
        assert_eq!(result.occurrences[0].completed_us, Some(518_862));
        assert_eq!(result.occurrences[1].started_us, 518_862);
        let hits: Vec<_> = result
            .report
            .hit_receipts
            .iter()
            .filter(|hit| hit.command_index == Some(1) && hit.target_index == 0)
            .map(|hit| hit.time_us)
            .collect();
        assert_eq!(hits, [1_685_553, 2_402_520, 2_483_043, 3_069_306]);
        super::assert_native_replay(result);
    }
    super::assert_same_combat(&guarded.report, &straight.report);

    // A longer preceding Normal still allows a real overlapping hold.
    let combo = run(&source("chaos attack:2; chaos attack[hold=1s];"));
    completed(&combo);
    assert_eq!(combo.occurrences[2].started_us, 1_321_310);
    assert_eq!(combo.report.hit_receipts[6].time_us, 1_488_001);
}

#[test]
fn source_chaos_long_hold_after_settlement_can_start_a_new_neutral_verdict() {
    let script = source("chaos attack[hold=1s]; chaos attack[hold=2s];")
        .replace("start_energy=0", "start_energy=0 start_crime=1000");
    let result = run(&script);
    completed(&result);
    assert_eq!(result.occurrences[1].started_us, 2_902_033);
    assert_eq!(result.report.hit_receipts[8].time_us, 5_068_724);
    super::assert_native_replay(&result);
}

#[test]
fn source_chaos_exact_press_does_not_wait_for_a_longer_authored_hold_or_allow_idle_short_holds() {
    let result = run(&source(
        "chaos attack; chaos attack[after=319801us,hold=400ms];",
    ));
    assert!(!result.report.execution_completed);
    assert_eq!(result.occurrences[0].completed_us, Some(0));
    let rejected = result.report.rejected_action.as_ref().unwrap();
    assert_eq!(rejected.time_us, 319_801);
    assert!(matches!(
        rejected.reason,
        crate::simulation::GameAdmissionReason::Recovery { until_us: 400_000 }
    ));
    super::assert_native_replay(&result);
    let early = run(&source(
        "chaos attack; chaos attack[after=319801us,hold=1s];",
    ));
    assert!(!early.report.execution_completed);
    assert_eq!(early.occurrences[0].completed_us, Some(0));
    super::assert_native_replay(&early);
    let idle = run(&source("chaos attack[hold=200ms];"));
    assert!(!idle.report.execution_completed);
    assert_eq!(idle.occurrences[0].completed_us, None);
    super::assert_native_replay(&idle);
}

#[test]
fn source_chaos_ordinary_dash_uses_directional_skill_windows_in_replay() {
    for (dash, skill_start) in [("dash", 351_263), ("dash[back=1]", 0)] {
        let text = source(&format!("chaos {dash}; chaos skill;")).replace(
            "seed=42;",
            "seed=42 stamina_capacity=100 initial_stamina=100 stamina_use_efficiency%=1 stamina_recovery_rate=0;",
        );
        let result = run(&text);
        completed(&result);
        assert_eq!(result.occurrences[1].started_us, skill_start);
    }
}
