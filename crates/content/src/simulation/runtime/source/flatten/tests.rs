use super::*;
use crate::simulation::tests::support::prepare_source as program;

fn source(rotation: &str) -> String {
    format!(
        "# 🐦\noptions stop=victory crit=random seed=42 stamina_capacity=100 initial_stamina=100
        stamina_use_efficiency%=1 stamina_recovery_rate=0;
        const rate=1/3;
        blackbird char lvl=80/80 awakening=0 talent=1 start_energy=100;
        blackbird add stats atk%=rate cr%=rate;
        mint char lvl=80/80 awakening=0 talent=1;
        target hp=100000000 def=0 resist%=0;
        target hp=100000000 def=0 resist%=0; active blackbird; {rotation}"
    )
}

#[test]
fn flatten_concrete_configuration_and_nested_control_flow() {
    let text = source(
        "let count=2; for i in 0..count {
             if i==0 {blackbird attack:2;} else {mint skill; mint attack;}
             set blackbird.res.cycle=min(100,.blackbird.res.cycle+25);
             wait(1/10);
         }",
    );
    let flattened = program(&text).flatten(43, true).unwrap();
    assert!(flattened.verification.verified && flattened.verification.success);
    assert_eq!(flattened.verification.seed, 43);
    assert!(flattened.source.contains("options seed=43 iteration=1"));
    assert!(flattened.source.contains("atk%=1/3 cr%=1/3"));
    assert!(flattened.source.contains("mint swap;"));
    assert!(!flattened.source.contains("let "));
    assert!(!flattened.source.contains("const "));
    assert!(!flattened.source.contains("if "));
    assert!(!flattened.source.contains("for "));
}

#[test]
fn flatten_party_stats_preserves_shared_exact_values_without_double_counting() {
    let text = source("blackbird attack; mint skill; wait(1);")
        .replace(
            "const rate=1/3;",
            "const rate=1/3; party add stats hp=rate cr%=0.04;",
        )
        .replace(
            "active blackbird;",
            "active blackbird; party add stats hp=0.1+0.2 atk%=rate;",
        );
    let flattened = program(&text).flatten(42, true).unwrap();
    assert!(flattened.verification.verified && flattened.verification.success);
    assert!(
        flattened
            .source
            .contains("party add stats hp=1/3 cr%=1/25;")
    );
    assert!(
        flattened
            .source
            .contains("party add stats hp=3/10 atk%=1/3;")
    );
    assert_eq!(flattened.source.matches("party add stats").count(), 2);
    assert!(!flattened.source.contains("const "));
}

#[test]
fn flatten_can_omit_only_per_input_timing_comments() {
    let text = source(
        "blackbird attack; let observed=.time; wait(100ms); wait(200ms);
         delay(1ms); delay(2ms); blackbird skill;",
    );
    let annotated = program(&text).flatten(42, true).unwrap();
    let plain = program(&text).flatten(42, false).unwrap();
    let expected = annotated
        .source
        .lines()
        .filter(|line| !line.starts_with("# at="))
        .collect::<Vec<_>>()
        .join("\n")
        + "\n";
    assert_eq!(plain.source, expected);
    assert!(plain.verification.verified && plain.verification.success);
    assert_eq!(
        plain.verification.flattened_sha256,
        ntesim_contracts::sha256(plain.source.as_bytes())
    );
}

#[test]
fn flatten_preserves_observations_guarded_late_choices_and_delays() {
    for rotation in [
        "blackbird attack; let observed=.time; blackbird skill;",
        "blackbird attack; if .time<0.4 {blackbird attack;} else {blackbird skill;}",
        "blackbird attack; if .time>0 {wait(0); blackbird skill;} else {blackbird skill;}",
        "blackbird attack; delay(1ms); delay(2ms); blackbird skill;",
        "blackbird attack; blackbird attack[hold=200ms];",
        "blackbird skill; blackbird burst[after=300ms];",
        "blackbird skill; mint attack[after=10ms];",
        "blackbird attack; wait_for_energy(.actor.energy); wait_until(2); mint skill;",
    ] {
        let original = source(rotation);
        let flattened = program(&original)
            .flatten(42, true)
            .unwrap_or_else(|error| panic!("{rotation}: {error}"));
        assert!(flattened.verification.success);
    }
}

#[test]
fn flatten_keeps_an_observation_when_the_next_button_opens_after_completion() {
    // Hotori N2 completes 52,003 us before its automatic Skill transition.
    // With no input delay the first Skill needs a retry. With 100 ms it is legal.
    for delay in [0, 100] {
        let text = format!(
            "options stop=victory strict=false input_delay={delay}ms;
             hotori char lvl=80/80 awakening=[5] talent=8;
             target hp=1000000000 lvl=80 resist%=0.2; active hotori;
             hotori attack:2; let ready=.hotori.skill.ready;
             if ready {{ hotori skill; }} wait(2);"
        );
        let flat = program(&text).flatten(42, false).unwrap();
        assert!(flat.verification.success);
        assert!(flat.source.contains("hotori skill;"));
        assert!(!flat.source.contains("let ready"));
        assert!(flat.compact(None).unwrap().contains("N2 .time E"));
    }
}

#[test]
fn flatten_keeps_the_hold_when_burst_preempts_its_second_stage() {
    for after in [300, 600] {
        let text = format!(
            "options stop=victory; const charge=0.2;
             zankou char lvl=80/80 awakening=[] talent=8 start_energy=120;
             target hp=1000000000 lvl=80 resist%=0.2;
             target hp=1000000000 lvl=80 resist%=0.1; active zankou;
             zankou attack[target=t1,hold=charge], burst[after={after}ms]; wait(5);"
        );
        let flat = program(&text).flatten(42, true).unwrap();
        assert!(flat.verification.success);
        assert!(
            flat.source
                .contains("zankou attack[target=t1,hold=200000us];")
        );
        assert_eq!(flat.source.matches("zankou attack").count(), 1);
        assert!(
            flat.compact(None)
                .unwrap()
                .contains("N[target=t1,hold=200ms]")
        );
    }
}

#[test]
fn flatten_keeps_absolute_deadlines_even_when_the_opener_runs_late() {
    let text = "options stop=victory input_delay=100ms;
        hotori char lvl=80/80 awakening=[5] talent=8;
        target hp=1000000000 lvl=80 resist%=0.2; active hotori;
        hotori attack:2;
        for i in 0..2 { wait_until(1 + i * 4); hotori attack; }";
    let flat = program(text).flatten(42, false).unwrap();
    assert!(flat.verification.success);
    assert!(flat.source.contains("wait_until(1s);"));
    assert!(flat.source.contains("wait_until(5s);"));
    assert!(
        flat.compact(None)
            .unwrap()
            .contains("N2 wait_until(1s) N wait_until(5s) N")
    );
}

#[test]
fn flatten_sums_waits_and_delays_in_exact_integral_units() {
    for (rotation, expected) in [
        ("repeat 71 {wait(100ms);}", "wait(7100ms);"),
        ("repeat 3 {wait(333333us);}", "wait(999999us);"),
        ("repeat 10 {wait(100ms);}", "wait(1s);"),
        ("wait(1us); wait(2us);", "wait(3us);"),
        ("delay(1ms); delay(2ms);", "delay(3ms);"),
        ("delay(500ms); delay(500ms);", "delay(1s);"),
        ("delay(1us); delay(2us);", "delay(3us);"),
    ] {
        let flattened = program(&source(&format!("{rotation} blackbird attack;")))
            .flatten(42, true)
            .unwrap_or_else(|error| panic!("{rotation}: {error}"));
        assert!(flattened.source.contains(expected), "{}", flattened.source);
        assert_eq!(
            flattened
                .source
                .lines()
                .filter(|line| line.starts_with("wait(") || line.starts_with("delay("))
                .count(),
            1,
            "{}",
            flattened.source
        );
    }
    let flattened = program(&source(
        "wait(200ms); wait(300ms); delay(1ms); delay(2ms); blackbird attack;",
    ))
    .flatten(42, true)
    .unwrap();
    assert!(flattened.source.contains("wait(500ms);"));
    assert!(flattened.source.contains("delay(3ms);"));
}

#[test]
fn flatten_does_not_merge_waits_across_inputs_or_state_writes() {
    for barrier in [
        "blackbird attack;",
        "set blackbird.res.cycle=100;",
        "wait_for_energy(0);",
        "wait_until(100ms);",
    ] {
        let flattened = program(&source(&format!(
            "wait(100ms); {barrier} wait(100ms); blackbird attack;"
        )))
        .flatten(42, true)
        .unwrap_or_else(|error| panic!("{barrier}: {error}"));
        assert_eq!(
            flattened.source.matches("wait(100ms);").count(),
            2,
            "{barrier}"
        );
    }
}

#[test]
fn flatten_reindexes_compacted_waits_without_ignoring_causal_differences() {
    let text = source(
        "repeat 3 {wait(100ms);}
         mint dash[back=true,critical=true,parry=true];
         mint attack[approach=true,target=t1]; blackbird attack; blackbird burst;",
    );
    let original = program(&text).run(42).unwrap();
    let flattened = program(&text).flatten(42, true).unwrap();
    assert!(flattened.verification.success);
    assert!(flattened.source.contains("wait(300ms);"));
    let mut rerun = program(&flattened.source).run(42).unwrap();
    assert_eq!(
        original.request.actions.len(),
        rerun.request.actions.len() + 2
    );
    verify(&original, &rerun).unwrap();

    let original_index = rerun.report.hit_receipts[0].command_index.replace(0);
    assert!(
        verify(&original, &rerun)
            .unwrap_err()
            .contains("command_index")
    );
    rerun.report.hit_receipts[0].command_index = original_index;

    assert_eq!(rerun.request.aim_targets.insert(0, 1), None);
    assert!(verify(&original, &rerun).is_err());
    rerun.request.aim_targets.remove(&0);

    rerun.report.timer_pauses.as_mut().unwrap()[0]
        .owner
        .generation = 0;
    assert!(
        verify(&original, &rerun)
            .unwrap_err()
            .contains("generation")
    );
    let changed = program(&flattened.source.replace("wait(300ms);", "wait(301ms);"))
        .run(42)
        .unwrap();
    assert!(verify(&original, &changed).is_err());
}

#[test]
fn flatten_preserves_global_delays_implicit_switch_and_dodge_parameters() {
    let text = source(
        "let back=1; repeat 2 {
             mint dash[back=back,critical=1]; mint attack; back=1-back;
             wait(2); blackbird attack; wait(1);
         }",
    )
    .replace("seed=42", "seed=42 input_delay=20ms swap_delay=60ms");
    let flattened = program(&text).flatten(42, true).unwrap();
    assert!(flattened.source.contains("mint swap;"));
    assert!(flattened.source.contains("back=true,critical=true"));
    assert!(flattened.source.contains("back=false,critical=true"));
}

#[test]
fn relaxed_flatten_keeps_retry_and_implicit_press_delays_separate() {
    for rotation in ["mint swap; blackbird attack;", "mint swap; blackbird swap;"] {
        let text = source(rotation).replace(
            "seed=42",
            "strict=false seed=42 input_delay=30ms swap_delay=200ms",
        );
        let flattened = program(&text).flatten(42, true).unwrap();
        assert!(flattened.verification.success);
        assert!(flattened.source.contains("strict=false"));
    }
}

#[test]
fn flatten_reproduces_rejected_inputs_and_refuses_source_only_failures() {
    for rotation in [
        "mint skill; mint skill;",
        "repeat 3 {wait(100ms);} mint skill; mint skill;",
    ] {
        let flattened = program(&source(rotation)).flatten(42, true).unwrap();
        assert!(!flattened.verification.success);
        assert!(!flattened.verification.execution_completed);
    }
    for rotation in ["blackbird attack; let broken=1/0;", "while 1 {}"] {
        let error = program(&source(rotation)).flatten(42, true).err().unwrap();
        assert!(error.contains("source-only"), "{error}");
    }
}

#[test]
fn flatten_verifier_rejects_changed_time_input_and_combat_outcome() {
    let original = program(&source("blackbird attack; blackbird skill;"))
        .run(42)
        .unwrap();
    for text in [
        source("blackbird attack; delay(1us); blackbird skill;"),
        source("blackbird attack; blackbird attack;"),
        source("blackbird attack; blackbird skill;").replace("atk%=rate", "atk%=1"),
    ] {
        let rerun = program(&text).run(42).unwrap();
        assert!(verify(&original, &rerun).is_err());
    }
    let rerun = program(&source("blackbird attack; blackbird skill;"))
        .run(43)
        .unwrap();
    assert!(verify(&original, &rerun).is_err());
    let mut rerun = program(&source("blackbird attack; blackbird skill;"))
        .run(42)
        .unwrap();
    rerun.report.hit_receipts[0].rounded_damage += 1;
    assert!(
        verify(&original, &rerun)
            .unwrap_err()
            .contains("report.hit_receipts")
    );
    let mut rerun = program(&source("blackbird attack; blackbird skill;"))
        .run(42)
        .unwrap();
    rerun.report.rng = Some(serde_json::json!({"altered":true}));
    assert!(
        verify(&original, &rerun)
            .unwrap_err()
            .contains("report.rng")
    );
    let mut rerun = program(&source("blackbird attack; blackbird skill;"))
        .run(42)
        .unwrap();
    rerun.report.absolute_elapsed_us += 1;
    assert!(
        verify(&original, &rerun)
            .unwrap_err()
            .contains("report.absolute_elapsed_us")
    );
}

#[test]
fn flatten_keeps_time_horizons_during_actions_waits_and_pending_presses() {
    for rotation in [
        "blackbird attack;",
        "blackbird attack; delay(10); mint skill;",
        "delay(10); mint skill;",
        "wait(1ms); wait(2ms); delay(10); mint skill;",
        "wait(1ms); wait(2ms); mint skill;",
        "mint skill;",
        "blackbird attack; wait(100);",
        "blackbird attack; repeat 20 {wait(10ms);}",
        "while .time<.duration {blackbird attack;}",
        "blackbird burst; while .time<.duration {wait(.duration-.time);}",
    ] {
        for duration in ["10ms", "100ms"] {
            let text = source(rotation).replace("stop=victory", &format!("duration={duration}"));
            let flattened = program(&text)
                .flatten(42, true)
                .unwrap_or_else(|error| panic!("{duration}: {rotation}: {error}"));
            assert!(flattened.verification.success);
        }
    }
}

#[test]
fn flatten_keeps_resource_and_break_writes_exact() {
    let text = source(
        "let fraction=1/3;
         set blackbird.res.cycle = min(100, 40+60);
         set target.t1.break_gauge = 2*fraction;
         blackbird attack[target=t1];
         set target.t1.break_gauge = 0;
         mint skill;",
    )
    .replace(
        "target hp=100000000 def=0 resist%=0;",
        "target hp=100000000 def=0 resist%=0 break_gauge=10 broken_duration=3s;",
    );
    let flattened = program(&text).flatten(42, true).unwrap();
    assert!(
        flattened
            .source
            .contains("set target.t1.break_gauge = 2/3;")
    );
    assert!(flattened.source.contains("set blackbird.res.cycle = 100;"));
    let shinku = source("let gaze=5; set shinku.res.menacing_gaze=gaze+3; shinku attack;")
        .replace("blackbird", "shinku")
        .replace("start_energy=100", "start_energy=60");
    assert!(
        program(&shinku)
            .flatten(42, true)
            .unwrap()
            .source
            .contains("set shinku.res.menacing_gaze = 8;")
    );
}

#[test]
fn flatten_keeps_seeded_scenario_events_and_symbolic_configuration() {
    let text = source("wait(50ms); wait(50ms); repeat 3 {blackbird attack; wait(1);}")
        .replace(
            "mint char",
            "hathor char lvl=80/80 awakening=0 talent=1;\n mint char",
        )
        .replace(
            "active blackbird;",
            "
         const random=7; const externally_mitigated=9;
         const target_index=1; const t1=0;
         incoming blackbird at=100ms damage=25 source=t1 basis=externally_mitigated;
         incoming blackbird at=150ms damage=1 source=target_index+0;
         hurt every interval=100ms,300ms amount=1,10 actor=active;
         dummy proximity target=t1 at=250ms in_proximity=false;
         dummy proximity target=target_index-1 at=260ms in_proximity=false;
         dummy t0 attack_start at=300ms actor=hathor;
         interrupt mint at=350ms;
         combat blackbird at=500ms leaving=true;
         combat blackbird at=1s leaving=false;
         active blackbird;",
        );
    for seed in [0, 42, 9_007_199_254_740_991] {
        let flattened = program(&text).flatten(seed, true).unwrap();
        assert!(flattened.verification.success);
        assert!(flattened.source.contains("actor=active"));
        assert!(flattened.source.contains("basis=externally_mitigated"));
        assert!(flattened.source.contains("damage=1 source=1"));
        assert!(flattened.source.contains("proximity target=0"));
        assert!(flattened.source.contains("source=t1 basis="));
    }
}

fn single(owner: &str, rotation: &str) -> String {
    format!(
        "options stop=victory crit=random stamina_capacity=100 initial_stamina=100
         stamina_use_efficiency%=1 stamina_recovery_rate=10;
         {owner} char lvl=80/80 awakening=0 talent=8;
         target hp=1000000000 def=1080 resist%=0.2; active {owner}; {rotation}"
    )
}

#[test]
fn flatten_keeps_held_native_stages_plunge_and_branch_parameters() {
    for (owner, rotation) in [
        (
            "chiz",
            "let stocks=3; chiz skill[hold=10,stocks=stocks]; wait(2);",
        ),
        ("daffodil", "daffodil attack[hold=0]; wait(1);"),
        ("exe", "exe attack; exe attack[hold=50ms]; wait(2);"),
        (
            "mint",
            "mint attack[approach=true]; mint jump; mint plunge[airtime=500ms,height_bonus%=1/2];",
        ),
        (
            "hathor",
            "hathor attack[hold=1.5s,launchable=false,landing=3s,height_bonus%=1/3]; wait(4);",
        ),
        ("edgar", "let hold=49/10; edgar skill[hold=hold]; wait(2);"),
    ] {
        let text = single(owner, &format!("wait(1ms); wait(2ms); {rotation}"));
        let flattened = program(&text)
            .flatten(42, true)
            .unwrap_or_else(|error| panic!("{owner}: {rotation}: {error}"));
        assert!(
            flattened.verification.success,
            "{owner}: {:?}",
            program(&text).run(42).unwrap().diagnostic
        );
    }
}

#[test]
fn flatten_keeps_special_arc_parry_and_cinematic_time() {
    for text in [
        single(
            "jiuyuan",
            "jiuyuan special; jiuyuan attack:2; jiuyuan special; jiuyuan skill;",
        ),
        single("mint", "mint dash[critical=true,parry=true]; mint attack;"),
        single(
            "hotori",
            "repeat 3 {wait(100ms);} hotori burst; while .hotori.time_stop.active {hotori attack;}",
        ),
        single(
            "hotori",
            "hotori burst; repeat 20 {wait(100ms);} hotori attack;",
        ),
        single(
            "blackbird",
            "wait(100ms); wait(100ms); blackbird burst; blackbird attack:3; wait_until(10);",
        ),
        single(
            "lacrimosa",
            "lacrimosa skill; lacrimosa special; lacrimosa attack;",
        )
        .replace(
            "active lacrimosa;",
            "set lacrimosa.params.technique=rider; active lacrimosa;",
        ),
        single("haniel", "haniel arc; haniel attack;").replace(
            "target hp=",
            "haniel add weapon=fork_rishi refine=1 lvl=80/80; target hp=",
        ),
    ] {
        let flattened = program(&text)
            .flatten(42, true)
            .unwrap_or_else(|error| panic!("{text}\n{error}"));
        assert!(flattened.verification.success);
    }
}

#[test]
fn flatten_keeps_automatic_and_locked_aim_after_target_death() {
    for rotation in ["akane skill, attack:4;", "akane skill, attack[target=t0];"] {
        let text = single("akane", rotation).replace(
            "target hp=1000000000 def=1080 resist%=0.2;",
            "target hp=1 def=0 resist%=0; target hp=1000000000 def=0 resist%=0;",
        );
        assert!(
            program(&text)
                .flatten(42, true)
                .unwrap()
                .verification
                .success
        );
    }
}

#[test]
fn flatten_keeps_elapsed_energy_gate_and_linko_selections() {
    let energy = single(
        "zero",
        "zero skill; haniel swap; wait_for_energy(floor(.actor.energy)+1); wait(300ms);",
    )
    .replace(
        "target hp=",
        "haniel char lvl=80/80 awakening=0 talent=8 start_energy=0; target hp=",
    );
    let flattened = program(&energy).flatten(42, true).unwrap();
    assert!(flattened.verification.success);
    assert!(flattened.source.contains("wait_for_energy("));
    assert!(!flattened.source.contains("wait_for_energy(0)"));
    let satisfied = single(
        "mint",
        "let threshold=60; wait_for_energy(threshold); mint attack;",
    );
    assert!(
        program(&satisfied)
            .flatten(42, true)
            .unwrap()
            .source
            .contains("wait_for_energy(60)")
    );
    let linko = single(
        "linko",
        "wait(1ms); wait(2ms); linko skill[sync=\"xiaozhen\"]; linko burst[sync=\"mint\"];",
    )
    .replace(
        "target hp=",
        "mint char lvl=80/80 awakening=0 talent=8; target hp=",
    );
    let flattened = program(&linko).flatten(42, true).unwrap();
    assert!(flattened.verification.success);
    assert!(flattened.source.contains("sync=\"xiaozhen\""));
    assert!(flattened.source.contains("sync=\"mint\""));
}

#[test]
fn flatten_keeps_zero_time_mutations_and_unreached_input_models() {
    for rotation in [
        "if 0 {mint dash;} blackbird attack;",
        "blackbird attack; set blackbird.res.cycle=100; blackbird attack;",
        "blackbird attack; let observed=.time;",
        "repeat 2 {if .time<0 {blackbird attack[hold=200ms];} else {blackbird attack;}}",
        "blackbird attack; for i in 0..9007199254740991 {if i==0 {continue;} blackbird skill; break;}",
    ] {
        let text = source(rotation);
        let flattened = program(&text)
            .flatten(42, true)
            .unwrap_or_else(|error| panic!("{rotation}: {error}"));
        assert!(flattened.verification.success, "{rotation}");
    }
}

#[test]
fn flatten_compact_marks_opening_and_repeated_visits() {
    let text = source(
        "blackbird attack:3; repeat 2 {
        mint attack:2; wait(2s); blackbird swap; wait(2s);
    }",
    );
    let result = program(&text).flatten(42, false).unwrap();
    let auto = result.compact(None).unwrap();
    assert_eq!(
        auto,
        "Seed 42 · verified · rounds on mint\n\nOpening\n  blackbird    N3\n\nRound 1\n  mint         N2 wait(2s)\n  blackbird    wait(2s)\n\nRound 2\n  mint         N2 wait(2s)\n  blackbird    wait(2s)\n"
    );
    let manual = result.compact(Some("blackbird")).unwrap();
    assert!(manual.contains("N2 wait(2s)\n\nRound 1\n  blackbird"));
    assert!(result.compact(Some("shinku")).is_err());
}

#[test]
fn flatten_compact_preserves_timing_parameters_and_empty_visits() {
    let text = source(
        "set blackbird.res.cycle=0; blackbird attack; blackbird attack[hold=200ms];
        wait(100ms); wait(200ms); delay(1ms); blackbird skill; mint swap;",
    );
    let result = program(&text).flatten(42, true).unwrap();
    let view = result.compact(None).unwrap();
    assert!(view.contains("\nRotation\n"), "{view}");
    assert!(
        view.contains("set blackbird.res.cycle = 0 N N[hold=200ms] wait(300ms) delay(1ms) E"),
        "{view}"
    );
    assert!(view.ends_with("mint         swap\n"), "{view}");
}

#[test]
fn flatten_compact_counts_repeated_button_sequences() {
    let mut buttons = vec!["Q", "N", "N", "N", "E", "N", "E", "N", "E", "N", "Q", "Q"];
    let mut tokens = Vec::new();
    compact::flush_buttons(&mut buttons, &mut tokens);
    assert_eq!(tokens, ["Q", "N3", "(E N)×3", "Q2"]);
}
