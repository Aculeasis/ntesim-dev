use crate::simulation::{GameActionCommand, PreparedSourceScenario};

fn source(actions: &str) -> String {
    format!(
        "# 🐦\noptions stop=victory crit=random seed=42 stamina_capacity=100 initial_stamina=100
        stamina_use_efficiency%=1 stamina_recovery_rate=0;
        blackbird char lvl=80/80 awakening=0 talent=1 start_energy=100;
        target hp=100000000 def=0 resist%=0;
        target hp=100000000 def=0 resist%=0; active blackbird; {actions}"
    )
}

use crate::simulation::tests::support::run_exported_source as run;

use crate::simulation::tests::support::assert_completed_source as completed;

#[test]
fn source_guarded_inputs_recheck_the_selected_gate_and_keep_authored_waits() {
    let direct = run(&source("blackbird attack; blackbird skill;"));
    let after_hit = run(&source(
        "blackbird attack;
        if .target.hp<100000000 {blackbird skill;} else {blackbird attack;}",
    ));
    completed(&after_hit);
    assert_eq!(after_hit.occurrences[1].started_us, 362_777);
    super::assert_same_combat(&after_hit.report, &direct.report);

    let later_gate = run(&source(
        "blackbird attack;
        if .time<0.4 {blackbird attack;} else {blackbird skill;}",
    ));
    completed(&later_gate);
    assert_eq!(later_gate.occurrences[1].started_us, 410_524);
    assert!(matches!(
        later_gate.request.actions[1],
        crate::simulation::GameActionCommand::InvokeAbility { ref ability_id, .. }
            if ability_id == "GA_BlackBird_Skill"
    ));

    let wait = run(&source(
        "blackbird attack;
        if .time>0 {wait(0); blackbird skill;} else {blackbird skill;}",
    ));
    completed(&wait);
    assert_eq!(wait.occurrences[1].started_us, 785_620);
    assert_eq!(wait.occurrences[2].started_us, 785_620);
}

#[test]
fn guarded_readiness_uses_the_cooldown_end_even_without_a_queued_event() {
    // The last Normal opens Skill just before its 14 s cooldown finishes.
    // A previous Crimson stack expires at 14.012550 s.
    for (count, guard) in [(2, ".baicang.skill.ready"), (4, ".baicang.skill.cd == 0")] {
        let result = run(&format!(
            "options stop=victory;
            baicang char lvl=80/80 awakening=[1] talent=8;
            baicang add cartridge=crimsontwinbutterflies count={count};
            target lvl=80 hp=1000000000 resist%=0.2; active baicang;
            baicang skill; baicang attack:16;
            if {guard} {{ baicang skill; }} else {{ baicang attack; }}"
        ));
        completed(&result);
        assert!(matches!(
            &result.request.actions[17],
            GameActionCommand::InvokeAbility { ability_id, .. } if ability_id == "GA_Cang_Skill"
        ));
        assert_eq!(result.request.actions[17].timestamp_us(), 14_000_000);
    }
}

#[test]
fn guarded_readiness_tracks_passive_energy_before_applying_switch_latency() {
    for (energy, action, expected) in [(117, "burst", 700_000), (57, "skill", 700_001)] {
        let result = run(&format!(
            "options stop=victory swap_delay=200ms;
            zero char lvl=80/80 awakening=6 talent=8;
            hotori char lvl=80/80 awakening=0 talent=8 start_energy={energy};
            target lvl=80 hp=1000000000 resist%=0.2; active zero;
            zero skill;
            if .hotori.{action}.ready {{ hotori swap; }} else {{ zero attack; }}"
        ));
        completed(&result);
        assert!(matches!(
            result.request.actions[1],
            GameActionCommand::SwitchActor {
                target_actor_index: 1,
                ..
            }
        ));
        assert_eq!(result.request.actions[1].timestamp_us(), expected);
    }
}

#[test]
fn guarded_readiness_rechecks_support_at_the_return_deadline() {
    let result = run("options stop=victory swap_delay=200ms;
        zero char lvl=80/80 awakening=6 talent=8;
        jiuyuan char lvl=80/80 awakening=1 talent=8;
        target lvl=80 hp=1000000000 resist%=0.2; active jiuyuan;
        zero swap; zero skill;
        if .jiuyuan.support.ready { jiuyuan swap; } else { zero attack; }");
    completed(&result);
    assert!(matches!(
        result.request.actions[2],
        GameActionCommand::SwitchActor {
            target_actor_index: 1,
            ..
        }
    ));
    assert_eq!(result.request.actions[2].timestamp_us(), 1_100_000);
}

#[test]
fn guarded_readiness_rechecks_the_equipped_arc_off_field() {
    let result = run("options stop=victory swap_delay=200ms;
        baicang char lvl=80/80 awakening=[1] talent=8;
        baicang add weapon=fork_jingmotingyuan refine=1 lvl=80/80;
        zero char lvl=80/80 awakening=6 talent=8;
        target lvl=80 hp=1000000000 resist%=0.2; active baicang;
        baicang arc; baicang skill; baicang attack:27;
        zero swap; zero skill;
        if .baicang.arc.ready { baicang swap; } else { zero attack; }");
    completed(&result);
    let press = result.request.actions.last().unwrap();
    assert!(matches!(
        press,
        GameActionCommand::SwitchActor {
            target_actor_index: 0,
            ..
        }
    ));
    assert_eq!(press.timestamp_us(), 25_200_000);
}

#[test]
fn guarded_switch_observes_underboss_expiry_during_nanally_skill() {
    let result = run("options stop=victory input_delay=50ms swap_delay=200ms;
        nanally char lvl=80/80 awakening=[] talent=8 start_energy=100;
        sakiri char lvl=80/80 awakening=[] talent=8;
        target lvl=80 hp=1000000000 resist%=0.2; active nanally;
        nanally burst, attack:7, skill;
        if .nanally.underboss.active { nanally attack; } else { sakiri swap; }");
    completed(&result);
    // The summon ages after the cinematic. Switching is open before the next Normal.
    let press = &result.request.actions[9];
    assert!(matches!(press, GameActionCommand::SwitchActor { .. }));
    assert_eq!(press.timestamp_us(), 3_584_608 + 6_000_000 + 200_000);
}

#[test]
fn guarded_switch_observes_an_off_field_team_buff_on_its_world_deadline() {
    let choose = |guard| {
        run(&format!(
            "options stop=victory input_delay=60ms swap_delay=200ms;
            sakiri char lvl=80/80 awakening=[] talent=8 start_energy=120;
            nanally char lvl=80/80 awakening=[] talent=8 start_energy=100;
            target lvl=80 hp=1000000000 resist%=0.2; active sakiri;
            sakiri burst; nanally swap; nanally skill, burst, attack:23, skill;
            if {guard} {{ nanally attack; }} else {{ sakiri swap; }}"
        ))
    };
    // Both the ATK carrier and the cooldown last 20 World seconds.
    let cooldown = choose(".sakiri.burst.cd > 0");
    completed(&cooldown);
    for guard in [".sakiri.team_atk.active", ".sakiri.mods.team_atk > 0"] {
        let buff = choose(guard);
        completed(&buff);
        assert_eq!(
            buff.request.actions[28].timestamp_us(),
            cooldown.request.actions[28].timestamp_us()
        );
    }
}

#[test]
fn guarded_exact_burst_observes_overtone_expiry_between_normal_hits() {
    let result = run("options stop=victory input_delay=70ms;
        akane char lvl=80/80 awakening=[] talent=8 start_energy=100;
        target lvl=80 hp=1000000000 resist%=0.2; active akane;
        akane skill; repeat 8 { akane attack:4; } akane attack;
        if .akane.overtone.active { akane attack; } else { akane burst[after=380ms]; }");
    completed(&result);
    assert_eq!(
        result.request.actions[34].timestamp_us(),
        result.request.actions[33].timestamp_us() + 380_000
    );
}

#[test]
fn guarded_readiness_ignores_short_circuited_dependencies() {
    let choose = |guard| {
        run(&format!(
            "options stop=victory;
            zero char lvl=80/80 awakening=6 talent=8 start_energy=0;
            hotori char lvl=80/80 awakening=0 talent=8 start_energy=117;
            target lvl=80 hp=1000000000 resist%=0.2; active zero;
            zero skill;
            if {guard} {{ hotori swap; }} else {{ zero attack; }}"
        ))
    };
    let ordinary = choose(".time >= 0.5");
    let conditional = choose(".time >= 0.5 || (.zero.burst.ready && .hotori.burst.ready)");
    completed(&ordinary);
    completed(&conditional);
    assert!(ordinary.request.actions[1].timestamp_us() > 500_000);
    super::assert_same_combat(&ordinary.report, &conditional.report);
}

#[test]
fn source_guarded_repeat_fallthrough_uses_the_next_input_gate() {
    let direct = run(&source("blackbird attack; blackbird skill;"));
    for actions in [
        "blackbird attack; if .time>0 {blackbird skill;} else {repeat .target.hp {wait(1);}}",
        "repeat 2 { if .time==0 {blackbird attack;} } blackbird skill;",
        "repeat 256 { if .time==0 {blackbird attack;} } blackbird skill;",
        "for i in 0..256 {if .time==0 && i==0 {blackbird attack;}} blackbird skill;",
        "blackbird attack; for i in 0..2100 {if i==2099 {blackbird skill;}}",
        "blackbird attack; if 0 && .time {wait(1);} blackbird skill;",
        "blackbird attack; if .time>0 {repeat 0 {wait(1);} blackbird skill;}",
        "blackbird attack; if .time<0 {for i in 0..9007199254740991 {if i<0 {blackbird attack;}}}
         else {repeat 1 {delay(0); blackbird skill;}}",
        "repeat 2 {blackbird attack; break;} blackbird skill;",
        "for i in 0..2 {
            if i==0 {blackbird attack; continue;}
            repeat 2 {break;} blackbird skill;
        }",
        "let i=1; for let i=0; i<1; i=i+1 {blackbird attack; break;}
         if i==1 {blackbird skill;}",
        "blackbird attack; for i in 0..9007199254740991 {
            if i>1 {break;}
            if (.time<0 && i==0) || (.time>=362777us && i==1) {
                if .time<0 {blackbird attack;}
                for j in 0..(20000-12000*i) {if j==7999 && i==1 {blackbird skill;}}
            }
        }",
        "repeat 2 {
            if .time>0 {blackbird skill;}
            else {repeat 3 { if .time==0 {blackbird attack;} }}
        }",
    ] {
        let result = run(&source(actions));
        completed(&result);
        assert_eq!(
            result.request.actions[1].timestamp_us(),
            362_777,
            "{actions}"
        );
        super::assert_same_combat(&result.report, &direct.report);
    }

    for (boundary, expected) in [
        ("delay(1ms);", 364_777),
        ("wait(0);", 785_620),
        ("let observed=.time;", 785_620),
    ] {
        let result = run(&source(&format!(
            "repeat 3 {{ if .time==0 {{blackbird attack;}} else {{{boundary}}} }} blackbird skill;"
        )));
        completed(&result);
        let skill = result.request.actions.last().unwrap();
        assert_eq!(skill.timestamp_us(), expected, "{boundary}");
    }
}

#[test]
fn nested_guard_preserves_the_authored_hold_gate_after_a_large_alternative() {
    let result = run(&source(
        "blackbird attack; for i in 0..3 {
            if (.time<0 && i<2) || (.time>=214249us && i==2) {
                if .time<0 {blackbird attack;}
                for j in 0..(20000-19964*floor(i/2)) {
                    if j==35 && i==2 {blackbird attack[hold=200ms*(i+1)*(j+1)/108];}
                }
            }
        }",
    ));
    completed(&result);
    assert_eq!(result.request.actions[1].timestamp_us(), 214_249);
}

#[test]
fn observation_boundaries_and_impossible_inputs_do_not_open_a_gate() {
    for next in [
        "if .time>0 {} blackbird skill;",
        "if .time<0 {repeat 1 {break;}} blackbird skill;",
        "if .time<0 {for i in 0..9007199254740991 {if i<0 {blackbird attack;}}} blackbird skill;",
        "if .time<0.4 {wait(0);} else {
            for i in 0..1 {if i==99 {blackbird attack;}} blackbird skill;
        }",
        "if .time<0.4 {wait(0);} else {blackbird skill;} blackbird attack;",
        "if .time<0 {for i in 0..9007199254740991 {}}
         else {if .time<0.4 {wait(0);} else {blackbird skill;} blackbird attack;}",
    ] {
        let result = run(&source(&format!("blackbird attack; {next}")));
        completed(&result);
        assert_eq!(result.occurrences[1].started_us, 785_620, "{next}");
    }
}

#[test]
fn redirect_swap_source_uses_action_time_until_the_cooldown_marker_then_world_time() {
    for (owner, extra, skill, delay, expected) in [
        ("chaos", "", "skill", 0, 15_000_000),
        ("chaos", "", "skill", 300_000, 15_243_640),
        ("akane", "", "skill", 0, 16_000_000),
        ("akane", "", "skill[hold=200ms]", 0, 16_200_000),
        ("aurelia", "", "skill", 300_000, 15_300_000),
        ("jiuyuan", "", "skill", 0, 16_000_000),
        ("skia", "", "skill", 100_000, 15_100_000),
        ("lacrimosa", "technique=tomato", "skill", 0, 16_000_000),
    ] {
        let result = run(&format!(
            "options stop=victory crit=fixed;
            {owner} char lvl=80/80 awakening=0 talent=8 {extra};
            elyms char lvl=80/80 awakening=0 talent=8 start_energy=100;
            target hp=1000000000 def=0 resist%=0;
            active {owner}; {owner} {skill}; delay({delay}us); elyms burst;
            wait(.{owner}.skill.cd); {owner} skill; wait(4s);"
        ));
        completed(&result);
        let pause = &result.report.timer_pauses.as_ref().unwrap()[0];
        let recast = result.occurrences[4].started_us;
        assert_eq!(
            recast - (pause.end_absolute_us - pause.start_absolute_us),
            expected,
            "{owner} {skill}, delay={delay}"
        );
        super::assert_native_replay(&result);
    }
}

#[test]
fn redirect_swap_source_uses_the_same_gate_for_explicit_and_implicit_entry() {
    let source = |options, actions| {
        format!(
            "options stop=victory crit=fixed {options};
        zero char lvl=80/80 awakening=0 talent=1;
        hotori char lvl=80/80 awakening=0 talent=1;
        target lvl=80 hp=100000000 def=0 resist%=0; active zero; {actions} wait(2s);"
        )
    };
    let explicit = run(&source("", "zero skill; hotori swap; hotori attack;"));
    let implicit = run(&source("", "zero skill; hotori attack;"));
    let guarded = run(&source(
        "",
        "zero skill; if .time<0.5 {hotori attack;} else {hotori skill;}",
    ));
    let delayed = run(&source("", "zero skill; delay(20ms); hotori attack;"));
    let full = run(&source("", "zero skill; wait(0); hotori attack;"));
    for (result, switch_at) in [
        (&explicit, 0),
        (&implicit, 0),
        (&guarded, 0),
        (&delayed, 20_000),
        (&full, 1_640_747),
    ] {
        completed(result);
        assert_eq!(result.report.field_times[0].absolute, Some(switch_at));
        let last_zero = result
            .report
            .hit_receipts
            .iter()
            .find(|hit| {
                result
                    .report
                    .hit_metadata(hit)
                    .unwrap()
                    .packet
                    .damage_effect_id
                    == "GE_Player_Female046_Skill4_Damage"
            })
            .unwrap();
        assert_eq!(
            (
                last_zero.time_us,
                last_zero.actor_index,
                last_zero.command_index
            ),
            (1_131_924, 0, Some(0))
        );
        assert!(
            result
                .report
                .trace
                .iter()
                .any(|e| e.event_kind == "switch_actor" && e.time_us == switch_at)
        );
    }
    super::assert_same_combat(&explicit.report, &implicit.report);
    super::assert_same_combat(&guarded.report, &implicit.report);
    let rejected = run(&source("", "zero skill; zero swap; hotori attack;"));
    let failure = rejected.report.rejected_action.as_ref().unwrap();
    assert_eq!((failure.command_index, failure.time_us), (1, 1_640_747));
    assert_eq!(rejected.request.actions.len(), 2);
}

#[test]
fn swap_delay_counts_toward_the_incoming_characters_return_cooldown() {
    let prefix = "options stop=victory swap_delay=200ms;
        mint char lvl=80/80 awakening=0 talent=1;
        akane char lvl=80/80 awakening=0 talent=1;
        zero char lvl=80/80 awakening=0 talent=1;
        target hp=100000000 def=0 resist%=0; active mint;
        akane swap; zero swap;";
    let immediate = run(&prefix.replace("swap_delay=200ms", "swap_delay=0ms"));
    completed(&immediate);
    assert_eq!(immediate.request.actions[1].timestamp_us(), 0);

    for input in ["mint swap", "mint attack"] {
        let early = run(&format!("{prefix} delay(499999us); {input};"));
        assert!(!early.report.success && !early.report.execution_completed);
        let failure = early.report.rejected_action.as_ref().unwrap();
        assert_eq!((failure.command_index, failure.time_us), (2, 899_999));
        assert_eq!(
            early.diagnostic.as_ref().unwrap().message,
            "mint swap failed at 0.899999s. On cooldown for another 0.000001s."
        );
        super::assert_native_replay(&early);

        let ready = run(&format!("{prefix} delay(500ms); {input};"));
        completed(&ready);
        assert_eq!(ready.request.actions[0].timestamp_us(), 0);
        assert_eq!(ready.request.actions[1].timestamp_us(), 200_000);
        assert_eq!(ready.request.actions[2].timestamp_us(), 900_000);
    }
}

#[test]
fn source_swap_rejects_the_first_redundant_press_at_admission() {
    let source = "options stop=victory swap_delay=200ms;
        mint char lvl=80/80 awakening=0 talent=1;
        akane char lvl=80/80 awakening=0 talent=1;
        target hp=100000000 def=0 resist%=0; active mint;
        repeat 3 { akane swap; }";
    let result = run(source);
    assert!(!result.report.success && !result.report.execution_completed);
    let failure = result.report.rejected_action.as_ref().unwrap();
    assert_eq!((failure.command_index, failure.time_us), (1, 200_000));
    let diagnostic = result.diagnostic.as_ref().unwrap();
    assert_eq!(diagnostic.loc, result.action_locations[1]);
    assert_eq!(
        diagnostic.message,
        "akane swap failed at 0.2s. This character is already active."
    );
    assert_eq!(result.failure_context.as_ref().unwrap().occurrence_index, 1);
    assert_eq!(result.occurrences.len(), 2);
    assert_eq!(result.occurrences[1].completed_us, None);
    assert!(
        !result
            .report
            .trace
            .iter()
            .any(|e| e.event_kind == "switch_actor_noop")
    );
    super::assert_native_replay(&result);

    let guarded = run(&source.replace(
        "repeat 3 { akane swap; }",
        "akane swap; if !.akane.onfield { akane swap; } akane attack;",
    ));
    completed(&guarded);
    assert_eq!(guarded.occurrences[1].started_us, 0);
}

#[test]
fn redirect_swap_source_distinguishes_skill_sections_and_later_locks() {
    for (owner, extra, actions, start, gate) in [
        ("akane", "", "skill[hold=200ms]", 0, 200_000),
        ("chiz", "", "skill[hold=10s,stocks=2]", 0, 1_279_881),
        ("chiz", "", "skill[hold=10s,stocks=2], skill", 1, 325_773),
        ("elyms", "", "skill, skill", 1, 1_719_655),
        ("iroi", "", "skill[hold=299999us]", 0, 299_999),
        ("linko", "", "skill", 0, 783_425 + 1_044_023),
        (
            "iroi",
            "start_cycle=100 start_moon=100",
            "skill[hold=300ms]",
            0,
            600_000,
        ),
    ]
    .into_iter()
    .chain(
        [
            "adler",
            "akane",
            "aurelia",
            "baicang",
            "blackbird",
            "chaos",
            "chiz",
            "daffodil",
            "edgar",
            "elyms",
            "exe",
            "fadia",
            "haniel",
            "hathor",
            "hotori",
            "iroi",
            "jiuyuan",
            "lacrimosa",
            "mint",
            "nanally",
            "sakiri",
            "shinku",
            "skia",
            "zankou",
            "zero",
        ]
        .map(|owner| (owner, "", "skill", 0, 0)),
    ) {
        let ally = if owner == "hotori" { "mint" } else { "hotori" };
        let result = run(&format!(
            "options stop=victory crit=fixed;
            {owner} char lvl=80/80 awakening=0 talent=1 {extra};
            {ally} char lvl=80/80 awakening=0 talent=1;
            target hp=1000000000 def=0 resist%=0 original_atk=1000;
            active {owner}; {owner} {actions}; {ally} swap; wait(2s);"
        ));
        assert!(
            result.report.execution_completed,
            "{owner}: {:?}",
            result.diagnostic
        );
        let from = result.occurrences[start].started_us;
        assert_eq!(
            result.occurrences[start + 1].started_us - from,
            gate,
            "{owner}: {actions}"
        );
        if gate == 0 {
            let hits = result
                .report
                .hit_receipts
                .iter()
                .filter(|h| h.command_index == Some(0) && h.actor_index == 0)
                .count();
            match owner {
                "chaos" | "sakiri" => assert_eq!(hits, 2, "{owner}"),
                "jiuyuan" => {
                    let direct = result
                        .report
                        .hit_receipts
                        .iter()
                        .filter(|hit| {
                            result
                                .report
                                .hit_metadata(hit)
                                .unwrap()
                                .packet
                                .damage_effect_id
                                .starts_with("GE_Player_Kuhara_Skill")
                        })
                        .map(|hit| hit.time_us)
                        .collect::<Vec<_>>();
                    assert_eq!(
                        direct,
                        [166_614, 516_593, 649_971, 916_628, 916_628, 1_416_646]
                    );
                }
                _ => assert!(hits > 0, "{owner} lost all Skill damage on exit"),
            }
        }
        completed(&result);
    }
}

#[test]
fn source_blackbird_swap_uses_the_burst_switch_lock() {
    let source = source("blackbird burst; mint swap;").replacen(
        "target hp=",
        "mint char lvl=80/80 awakening=0 talent=1; target hp=",
        1,
    );
    let result = run(&source);
    completed(&result);
    assert_eq!(result.occurrences[1].started_us, 5_455_433);
}

#[test]
fn lacrimosa_swap_window_reaches_baicang_entry_with_qualified_support() {
    let result = run(
        "options stop=victory crit=fixed stamina_capacity=100 initial_stamina=100
        stamina_use_efficiency%=1 stamina_recovery_rate=0;
        lacrimosa char lvl=80/80 awakening=0 talent=1 start_cycle=100;
        baicang char lvl=80/80 awakening=0 talent=1;
        target hp=100000000 def=0 resist%=0; active lacrimosa;
        lacrimosa dash; baicang swap[after=100ms];",
    );
    completed(&result);
    assert_eq!(result.occurrences[0].completed_us, Some(0));
    let trace = &result.report.trace;
    assert!(trace.iter().any(
        |event| event.event_kind == "baicang_lacrimosa_entry_jump" && event.time_us == 100_000
    ));
    assert_eq!(
        result.report.final_actor_states[0]
            .cycle
            .as_ref()
            .unwrap()
            .spent,
        100
    );
    assert!(result.report.hit_receipts.iter().any(|hit| {
        result
            .report
            .hit_metadata(hit)
            .unwrap()
            .packet
            .damage_effect_id
            == "GE_Player_Cang_QTE_Damage"
    }));
}

#[test]
fn source_hold_window_preserves_contact_hitlag_and_two_paid_time_roostcalls() {
    let result = run(&source("repeat 2 {blackbird attack, attack[hold=200ms];}"));
    completed(&result);
    assert_eq!(result.occurrences[0].completed_us, Some(214_249));
    let hits: Vec<_> = result
        .report
        .hit_receipts
        .iter()
        .filter(|hit| {
            result
                .report
                .hit_metadata(hit)
                .unwrap()
                .packet
                .damage_effect_id
                == crate::characters::blackbird::branches::ROOSTCALL_PACKET
        })
        .collect();
    assert_eq!(hits.len(), 4);
    assert_eq!(hits[0].time_us, 614_725);
    for hit in hits {
        assert_eq!(
            hit.time_us,
            result.request.actions[hit.command_index.unwrap()].timestamp_us() + 400_476
        );
    }
    assert_eq!(result.request.hold_inputs.len(), 2);
    let implicit = source("repeat 2 {blackbird attack, attack[hold=200ms];}")
        .replacen(
            "target hp=",
            "mint char lvl=80/80 awakening=0 talent=1; target hp=",
            1,
        )
        .replace("active blackbird;", "active mint;");
    let implicit = run(&implicit);
    completed(&implicit);
    assert_eq!(implicit.occurrences[0].command_indices.len(), 2);
}

#[test]
fn source_evolved_holds_preserve_grace_and_continue_into_tidings() {
    let result = run(include_str!(
        "../../../../../examples/blackbird-input-windows.nte"
    ));
    completed(&result);
    let count = |effect: &str| {
        result
            .report
            .hit_receipts
            .iter()
            .filter(|hit| {
                result
                    .report
                    .hit_metadata(hit)
                    .unwrap()
                    .packet
                    .damage_effect_id
                    == effect
            })
            .count()
    };
    assert_eq!(
        count(crate::characters::blackbird::branches::BESTOWED_GRACE_PACKET),
        20
    );
    assert_eq!(
        count(crate::characters::blackbird::branches::TIDINGS_PACKET),
        20
    );
    assert_eq!(count("GE_Player_BlackBird_Evolve_Melee2_Extra_Damage"), 20);
    assert_eq!(result.report.final_actor_states[0].spent_energy, 100);
}

#[test]
fn source_jump_yields_after_only_caused_pauses_and_cancels_remaining_stage3_requests() {
    let result = run(&source(
        "blackbird attack:2;
        blackbird attack; blackbird jump; blackbird attack:5;",
    ));
    completed(&result);
    assert_eq!(result.occurrences[2].completed_us, Some(1_436_860));
    assert_eq!(result.occurrences[3].started_us, 1_436_860);
    assert_eq!(result.occurrences[3].completed_us, Some(1_436_860));
    assert_eq!(
        result
            .report
            .hit_receipts
            .iter()
            .filter(|hit| hit.command_index == Some(2))
            .count(),
        2
    );
}

#[test]
fn source_jump_keeps_an_already_spawned_train_after_montage_cancellation() {
    let source = source(
        "blackbird burst; blackbird attack:4;
        blackbird attack; blackbird jump; wait(1);",
    )
    .replace("resist%=0", "resist%=1");
    let result = run(&source);
    completed(&result);
    let input = result.occurrences[5].command_indices[0];
    let start = result.request.actions[input].timestamp_us();
    let packets: Vec<_> = result
        .report
        .hit_receipts
        .iter()
        .filter(|hit| {
            result
                .report
                .hit_metadata(hit)
                .unwrap()
                .packet
                .damage_effect_id
                == "GE_Player_BlackBird_Evolve_Melee5_Damage"
        })
        .collect();
    assert_eq!(packets.len(), 12);
    assert_eq!(result.occurrences[5].completed_us, Some(start + 524_134));
    assert_eq!(packets.last().unwrap().time_us, start + 937_118);
    assert!(packets.iter().all(|hit| hit.applied_hp_loss == 0));
}

#[test]
fn source_jump_controls_roundtrip_for_all_ten_implemented_owner_profiles() {
    for name in [
        "baicang",
        "blackbird",
        "chaos",
        "chiz",
        "daffodil",
        "edgar",
        "fadia",
        "haniel",
        "hathor",
        "nanally",
    ] {
        let actions = if name == "baicang" {
            "repeat 2 {baicang skill; baicang jump; wait(14);}".to_owned()
        } else {
            format!("repeat 2 {{{name} attack; {name} jump;}}")
        };
        let source = format!(
            "options stop=victory crit=random stamina_capacity=100 initial_stamina=100
            stamina_use_efficiency%=1 stamina_recovery_rate=0;
            {name} char lvl=80/80 awakening=0 talent=1 start_energy=0;
            target hp=100000000 def=0 resist%=0; active {name};
            {actions}"
        );
        let result = run(&source);
        assert!(
            result.report.execution_completed,
            "{name}: {:?}",
            result.diagnostic
        );
        completed(&result);
        assert_eq!(
            result
                .request
                .actions
                .iter()
                .filter(|command| matches!(
                    command,
                    crate::simulation::GameActionCommand::PlayerInput {
                        input: crate::simulation::PlayerInput::Jump,
                        ..
                    }
                ))
                .count(),
            2,
            "{name}"
        );
    }
}

#[test]
fn source_skill_and_paid_dash_use_their_own_native_windows_without_polling() {
    let skill = run(&source(
        "repeat 2 {
        blackbird attack; blackbird skill; wait(16);
    }",
    ));
    completed(&skill);
    assert_eq!(skill.occurrences[0].completed_us, Some(362_777));
    assert_eq!(skill.occurrences[1].started_us, 362_777);
    let separated = run(&source("blackbird attack; wait(0); blackbird skill;"));
    completed(&separated);
    assert!(separated.occurrences[2].started_us > skill.occurrences[1].started_us);
    let dash = run(&source(
        "repeat 2 {
        blackbird attack; blackbird dash[back=true,critical=true];
        blackbird attack; wait(1us);
    }",
    ));
    completed(&dash);
    assert_eq!(dash.occurrences[0].completed_us, Some(784_013));
    let stamina = serde_json::to_value(&dash.report).unwrap();
    assert_eq!(
        stamina["combat_stamina"]["total_spent"],
        serde_json::json!("30/1")
    );
    assert_eq!(
        dash.report
            .action_metadata_ledger
            .iter()
            .filter(|entry| {
                dash.report
                    .action_metadata(entry)
                    .unwrap()
                    .action
                    .input_role
                    == Some(crate::simulation::metadata::InputActionRole::CriticalRiposte)
            })
            .map(|entry| entry.command_indices.len())
            .sum::<usize>(),
        2
    );
}

#[test]
fn exact_press_does_not_admit_a_tap_before_native_recovery() {
    let rejected_swap = run(&source(
        "blackbird attack, swap[after=214249us], attack[hold=200ms];",
    ));
    assert_eq!(rejected_swap.occurrences.len(), 2);
    assert_eq!(rejected_swap.occurrences[1].started_us, 214_249);
    assert_eq!(rejected_swap.occurrences[1].completed_us, None);
    let observed = run(&source("blackbird attack; wait_until(1);"));
    let full = run(&source(
        "blackbird attack; if 0 {blackbird attack[hold=200ms];} wait_until(1);",
    ));
    completed(&observed);
    super::assert_same_combat(&observed.report, &full.report);
    let result = run(&source("blackbird attack, attack[hold=0,after=214249us];"));
    assert!(!result.report.execution_completed);
    assert_eq!(result.occurrences[0].completed_us, Some(0));
    assert_eq!(result.occurrences[1].started_us, 214_249);
    assert_eq!(result.occurrences[1].completed_us, None);
    let rejected = serde_json::to_value(&result.report.rejected_action).unwrap();
    assert_eq!(rejected["reason"]["kind"], "recovery");
    assert_eq!(rejected["reason"]["until_us"], 410_524);
    let message = result.diagnostic.unwrap().message;
    assert!(
        message.contains("blackbird attack failed at 0.214249s"),
        "{message}"
    );
    assert!(message.contains("0.196275s"), "{message}");
}

#[test]
fn removed_windows_are_rejected_even_in_unvisited_branches() {
    for value in [
        "hold", "attack", "jump", "dash", "skill", "swap", "missing", "\"jump\"", "0", ".time",
    ] {
        let source = source(&format!("if 0 {{blackbird attack[window={value}];}}"));
        let errors = PreparedSourceScenario::new(&source, Default::default(), &Default::default())
            .err()
            .unwrap();
        let error = &errors[0];
        assert_eq!(
            error.code,
            crate::dsl::validation::DiagnosticCode::Configuration
        );
        let span: Vec<_> = source
            .encode_utf16()
            .skip(error.loc.offset)
            .take(error.loc.length)
            .collect();
        assert_eq!(String::from_utf16(&span).unwrap(), value);
    }
}

fn timed(owner: &str, rotation: &str) -> crate::simulation::SourceScenarioReport {
    let energy = if owner == "zankou" { 0 } else { 100 };
    run(&format!(
        "options stop=victory crit=fixed;
        {owner} char lvl=80/80 awakening=0 talent=8 start_energy={energy};
        target hp=1000000000 def=0 resist%=0; active {owner}; {owner} {rotation}; wait(10);"
    ))
}

fn contacts(result: &crate::simulation::SourceScenarioReport, command: usize) -> usize {
    result
        .report
        .hit_receipts
        .iter()
        .filter(|hit| hit.command_index == Some(command))
        .count()
}

#[test]
fn exact_press_replaces_latency_and_clips_only_unreached_contacts() {
    for (rotation, at, hits) in [
        ("skill, burst", 1_164_219, 5),
        ("skill, burst[after=0ms]", 0, 0),
        ("skill, burst[after=300ms]", 300_000, 0),
        ("skill, burst[after=500ms]", 500_000, 2),
        ("skill, burst[after=429637us]", 429_637, 1),
    ] {
        let result = timed("nanally", rotation);
        completed(&result);
        assert_eq!(result.request.actions[1].timestamp_us(), at);
        assert_eq!(contacts(&result, 0), hits);
    }
    let guarded = run(
        &source("blackbird skill; if .time==0 {blackbird burst[after=100ms+1us];}")
            .replace("seed=42", "seed=42 input_delay=60ms"),
    );
    completed(&guarded);
    assert_eq!(guarded.request.actions[1].timestamp_us(), 100_001);
    assert_eq!(guarded.occurrences[1].after_us, Some(100_001));
}

#[test]
fn chaos_early_burst_selects_the_cut_cooldown_until_doubtmark_commits() {
    for (ms, ready) in [(150, 3_150_000), (220, 15_220_000), (250, 15_243_640)] {
        assert_skill_reuse_after_burst("chaos", ms, ready + 4_802_493);
    }
}

#[test]
fn fadia_early_burst_starts_the_short_cooldown_only_before_existence_commits() {
    // Existence commits at 198,376. Its first hit at 215,663 slows the next
    // 50 ms to 1%. Only the unelapsed tail extends the Burst's World pause.
    for (ms, ready, inherited) in [
        (150, 3_150_000, 0),
        (200, 16_198_376, 0),
        (220, 16_198_376, 45_207),
        (250, 16_198_376, 15_507),
        (300, 16_198_376, 0),
    ] {
        assert_skill_reuse_after_burst("fadia", ms, ready + 4_417_366 + inherited);
    }
}

fn assert_skill_reuse_after_burst(owner: &str, ms: u64, expected_us: u64) {
    let result = run(&format!(
        "options stop=victory;
        {owner} char lvl=80/80 awakening=[] talent=8;
        target hp=1000000000 lvl=80 resist%=0.2; active {owner};
        {owner} skill, burst[after={ms}ms];
        wait(.{owner}.skill.cd); {owner} skill;"
    ));
    completed(&result);
    assert_eq!(result.request.actions[1].timestamp_us(), ms * 1_000);
    assert_eq!(
        result.request.actions.last().unwrap().timestamp_us(),
        expected_us
    );
}

#[test]
fn early_ultimate_interrupts_only_its_own_cast_and_keeps_cost_checks() {
    for (owner, action) in [
        ("zero", "attack"),
        ("zero", "skill"),
        ("chiz", "skill"),
        ("linko", "skill[sync=\"xiaozhen\"]"),
    ] {
        let result = timed(owner, &format!("{action}, burst[after=0ms]"));
        completed(&result);
        assert_eq!(result.request.actions[1].timestamp_us(), 0);
        assert_eq!(contacts(&result, 0), 0);
        assert!(contacts(&result, 1) > 0);
    }
    let failed = run(&source("blackbird attack, burst[after=0ms];")
        .replace("start_energy=100", "start_energy=0"));
    assert!(matches!(
        failed.report.rejected_action.as_ref().unwrap().reason,
        crate::simulation::GameAdmissionReason::Energy { .. }
    ));
    super::assert_native_replay(&failed);
}

#[test]
fn guarded_exact_burst_observes_support_unlock_during_elyms_redirect() {
    // Both the return cooldown and a continuing Skill can finish between
    // two redirect contacts while the cinematic has stopped World time.
    for (opener, offset, press) in [("", 90, 911_274), ("akane skill;", 500, 1_521_274)] {
        let play = |next: &str| {
            run(&format!(
                "options stop=victory swap_delay=200ms;
                akane char lvl=80/80 awakening=0 talent=8;
                elyms char lvl=80/80 awakening=0 talent=8 start_energy=100;
                target hp=1000000000 lvl=80 resist%=0.2; active akane;
                {opener} elyms swap; elyms skill, skill; {next}"
            ))
        };
        let burst = format!("elyms burst[after={offset}ms];");
        let direct = play(&burst);
        let guarded = play(&format!(
            "if .akane.support.ready && .elyms.burst.ready {{ {burst} }} else {{ elyms attack; }}"
        ));
        completed(&guarded);
        assert_eq!(
            guarded.request.actions.last().unwrap().timestamp_us(),
            press
        );
        super::assert_same_combat(&guarded.report, &direct.report);
        super::assert_native_replay(&guarded);
    }
}

#[test]
fn elyms_ultimate_replaces_only_the_remaining_redirect_pause() {
    for (rotation, skill) in [("skill:2", 1), ("skill:2, attack:3, skill", 5)] {
        for (offset, hits) in [(0, 0), (300_000, 2), (500_000, 3)] {
            let result = timed("elyms", &format!("{rotation}, burst[after={offset}us]"));
            completed(&result);
            let start = result.request.actions[skill].timestamp_us();
            let ultimate = start + offset;
            assert_eq!(result.request.actions[skill + 1].timestamp_us(), ultimate);
            assert_eq!(contacts(&result, skill), hits);
            let pauses = result.report.timer_pauses.as_ref().unwrap();
            assert_eq!(pauses.last().unwrap().start_absolute_us, ultimate);
            if offset > 0 {
                let previous = &pauses[pauses.len() - 2];
                assert_eq!(
                    (previous.start_absolute_us, previous.end_absolute_us),
                    (start, ultimate)
                );
            }
        }
    }
}

#[test]
fn automatic_offense_protects_the_last_contact_but_exact_native_gates_allow_clipping() {
    for (owner, action, next, index, early, safe, lost, total) in [
        ("elyms", "skill", "skill", 0, 818_769, 821_274, 1, 6),
        ("zankou", "attack:4", "skill", 3, 601_789, 836_575, 2, 5),
        ("chiz", "skill:2", "skill", 1, 706_971, 1_004_796, 1, 2),
    ] {
        for (suffix, at, count) in [
            (String::new(), safe, total),
            (format!("[after={early}us]"), early, total - lost),
        ] {
            let result = timed(owner, &format!("{action}, {next}{suffix}"));
            completed(&result);
            assert_eq!(
                result.request.actions[index + 1].timestamp_us()
                    - result.request.actions[index].timestamp_us(),
                at,
                "{owner}"
            );
            assert_eq!(contacts(&result, index), count, "{owner}");
        }
    }
}

#[test]
fn exact_press_can_interrupt_either_stage_of_one_held_input() {
    for (offset, stage, opener_hits, held_hits) in [
        (300_000, 1, 1, 0),
        (499_999, 1, 2, 0),
        (500_000, 2, 2, 0),
        (550_454, 2, 2, 1),
    ] {
        let result = run(&format!(
            "options stop=victory crit=fixed;
            zankou char lvl=80/80 awakening=0 talent=8 start_energy=120;
            target hp=1000000000 def=0 resist%=0; active zankou;
            zankou attack[hold=200ms];
            if .time==0 {{zankou burst[after={offset}us-.time];}} else {{zankou skill;}}
            wait(10);"
        ));
        completed(&result);
        assert_eq!(result.request.actions[stage].timestamp_us(), offset);
        assert_eq!(contacts(&result, 0), opener_hits);
        if stage == 2 {
            assert_eq!(contacts(&result, 1), held_hits);
        }
        assert!(contacts(&result, stage) > 0);
    }
}

#[test]
fn held_opener_can_earn_an_exact_burst_before_its_second_stage() {
    // The second contact fills Zankou's energy at 342,267 us. A later
    // second stage must not change the selected button or its arguments.
    for (offset, stage, at) in [("450ms", 1, 450_000), (".time+250ms", 2, 592_267)] {
        let result = run(&format!(
            "options stop=victory;
            zankou char lvl=80/80 awakening=0 talent=8 start_energy=119;
            target hp=1000000000 lvl=80 resist%=0.2; active zankou;
            zankou attack[hold=200ms];
            if .zankou.burst.ready && .time<0.45 {{ zankou burst[after={offset}]; }}
            else {{ zankou skill; }}"
        ));
        completed(&result);
        assert_eq!(contacts(&result, 0), 2);
        assert_eq!(result.request.actions[stage].timestamp_us(), at);
        assert!(matches!(
            &result.request.actions[stage],
            crate::simulation::GameActionCommand::InvokeAbility { ability_id, .. }
                if ability_id == "GA_Zankou_UltraSkill"
        ));
    }
}

#[test]
fn guarded_exact_burst_can_be_chosen_between_contacts_before_the_automatic_gate() {
    // Hotori gains her last point at 166,667 us, between Zankou's two
    // contacts. The exact press can interrupt before the second contact.
    for hold in ["", "[hold=200ms]"] {
        let result = run(&format!(
            "options stop=victory;
            zankou char lvl=80/80 awakening=0 talent=8 start_energy=120;
            hotori char lvl=80/80 awakening=0 talent=8 start_energy=119;
            target hp=1000000000 lvl=80 resist%=0.2; active zankou;
            zankou attack{hold};
            if .zankou.burst.ready && .hotori.burst.ready && .time < 0.3 {{
                zankou burst[after=300ms];
            }} else {{ zankou skill; }}"
        ));
        completed(&result);
        assert_eq!(contacts(&result, 0), 1);
        assert!(matches!(
            &result.request.actions[1],
            GameActionCommand::InvokeAbility { ability_id, timestamp_us: 300_000, .. }
                if ability_id == "GA_Zankou_UltraSkill"
        ));
    }
}

#[test]
fn zankou_guarded_entry_can_use_the_exact_cancel_before_automatic_protection_ends() {
    let result = run("options stop=victory;
        zankou char lvl=80/80 awakening=[] talent=8;
        target lvl=80 hp=1000000000 resist%=0.2; active zankou;
        zankou attack:4;
        if .zankou.enhanced_entry.active && .zankou.skill.ready {
            zankou skill[after=700ms];
        } else { zankou attack; }");
    completed(&result);
    // Permission starts after the third contact, before the final two.
    assert_eq!(contacts(&result, 3), 3);
    assert_eq!(
        result.request.actions[4].timestamp_us(),
        result.request.actions[3].timestamp_us() + 700_000
    );
}

#[test]
fn zankou_guarded_soulcross_opens_before_skill_cooldown_finishes() {
    let choose = |guard: &str| {
        run(&format!(
            "options stop=victory input_delay=100ms;
            zankou char lvl=80/80 awakening=[] talent=8;
            target lvl=80 hp=1000000000 resist%=0.2; active zankou;
            zankou attack[hold=200ms], skill, attack, attack[hold=200ms];
            while !({guard}) {{ zankou attack; }}
            zankou skill;"
        ))
    };
    for (guard, gate) in [
        (".zankou.enhanced_soulcross.active", 496_507 + 4_500_000),
        (
            ".zankou.enhanced_soulcross.active && .zankou.skill.ready",
            5_000_000,
        ),
    ] {
        let result = choose(guard);
        completed(&result);
        assert_eq!(
            result.request.actions[7].timestamp_us(),
            result.request.actions[2].timestamp_us() + gate + 100_000
        );
    }
}

#[test]
fn zankou_delusion_guard_observes_the_retained_modifier_expiry() {
    let result = run("options stop=victory input_delay=120ms;
        zankou char lvl=80/80 awakening=[] talent=8;
        target lvl=80 hp=1000000000 resist%=0.2; active zankou;
        zankou skill, attack:6, skill, attack:9;
        if !.zankou.delusion.active { zankou skill[after=750ms]; } else { zankou attack; }");
    completed(&result);
    // Delusion ends eight World seconds after the return transition.
    assert_eq!(
        result.request.actions[17].timestamp_us(),
        result.request.actions[16].timestamp_us() + 750_000
    );
}

#[test]
fn zankou_held_skill_uses_the_current_stage_and_protects_automatic_contacts() {
    let cast = |timing: &str| {
        run(&format!(
            "options stop=victory crit=fixed;
            zankou char lvl=80/80 awakening=0 talent=8;
            target hp=1000000000 def=0 resist%=0; active zankou;
            zankou attack[hold=200ms]; zankou skill{timing}; wait(3);"
        ))
    };
    for (timing, at, branch_hits) in [
        ("[after=483333us]", 483_333, 0),
        ("[after=499999us]", 499_999, 0),
        ("[after=809436us]", 809_436, 3),
        ("[after=833333us]", 833_333, 3),
        ("[after=1350203us]", 1_350_203, 3),
        ("", 1_350_204, 4),
        ("[after=1550ms]", 1_550_000, 4),
    ] {
        let result = cast(timing);
        completed(&result);
        assert_eq!(contacts(&result, 0), 2);
        let (skill, effect) = if branch_hits == 0 {
            (1, "GE_Player_Zankou_Skill2_Damage")
        } else {
            assert_eq!(result.request.actions[1].timestamp_us(), 500_000);
            assert_eq!(contacts(&result, 1), branch_hits);
            (2, "GE_Player_Zankou_Skill1_Damage")
        };
        assert_eq!(result.request.actions[skill].timestamp_us(), at);
        assert!(result.report.hit_receipts.iter().any(|hit| {
            hit.command_index == Some(skill)
                && result
                    .report
                    .hit_metadata(hit)
                    .unwrap()
                    .packet
                    .damage_effect_id
                    == effect
        }));
    }
    for timing in ["[after=483051us]", "[after=500ms]", "[after=809435us]"] {
        let result = cast(timing);
        assert!(!result.report.execution_completed);
        assert!(result.diagnostic.unwrap().message.contains("Input locked"));
    }
}

#[test]
fn exact_press_rejects_bad_anchors_conflicting_delay_and_closed_gates() {
    for (rotation, message) in [
        ("blackbird attack[after=0ms];", "previous player input"),
        (
            "blackbird attack; wait(0); blackbird skill[after=1us];",
            "already past",
        ),
        (
            "blackbird attack; delay(0); blackbird skill[after=1us];",
            "Cannot combine",
        ),
        ("blackbird attack, jump[after=0ms];", "Input locked"),
    ] {
        let result = run(&source(rotation));
        assert!(!result.report.execution_completed);
        assert!(
            result
                .diagnostic
                .as_ref()
                .is_some_and(|d| d.message.contains(message)),
            "{:?}",
            result.diagnostic
        );
    }
}

#[test]
fn released_chiz_pulses_do_not_block_or_disappear_on_a_followup() {
    for (next, offset, hits) in [
        ("attack", 616_006, 5),
        ("burst[after=300ms]", 300_000, 5),
        ("burst[after=200ms]", 200_000, 0),
    ] {
        let result = timed("chiz", &format!("attack:4, {next}"));
        completed(&result);
        assert_eq!(
            result.request.actions[4].timestamp_us() - result.request.actions[3].timestamp_us(),
            offset
        );
        assert_eq!(contacts(&result, 3), hits);
    }
}

#[test]
fn shinku_contacts_settle_before_the_exact_press_and_once_per_target_group() {
    let source = "options stop=victory crit=fixed;
        shinku char lvl=80/80 awakening=0 talent=1 start_energy=60;
        mint char lvl=80/80 awakening=0 talent=1;
        target hp=100000000 def=0 resist%=0; target hp=100000000 def=0 resist%=0;";
    for (cut, hits) in [(150_016, 0), (200_000, 2), (349_985, 4), (741_938, 6)] {
        let result = run(&format!(
            "{source} active shinku; shinku skill, burst[after={cut}us]; wait(1);"
        ));
        completed(&result);
        assert_eq!(contacts(&result, 0), hits);
    }
    let empty = source.replace("start_energy=60", "start_energy=0");
    let redirected = run(&format!(
        "{empty} active shinku; shinku skill; mint swap; wait(1);"
    ));
    completed(&redirected);
    assert_eq!(redirected.report.final_actor_states[0].granted_energy, 5);
    assert_eq!(
        redirected
            .report
            .hit_receipts
            .iter()
            .map(|hit| (hit.time_us, hit.target_index, hit.active_actor_index))
            .collect::<Vec<_>>(),
        [
            (150_017, 0, 1),
            (150_017, 1, 1),
            (349_985, 0, 1),
            (349_985, 1, 1),
            (741_938, 0, 1),
            (741_938, 1, 1)
        ]
    );
    let stopped = run(&format!(
        "{empty} interrupt shinku at=350ms; active shinku; shinku skill; mint swap; wait(1);"
    ));
    completed(&stopped);
    assert_eq!(contacts(&stopped, 0), 4);
    let interruption = &stopped.report.interrupt_receipts[0];
    assert_eq!(interruption.cancelled_hit_deliveries, 2);
    assert_eq!(interruption.skill_cooldown_after_us, Some(3_000_000));
}

#[test]
fn lacrimosa_ultimate_preserves_only_launched_ranged_actors() {
    for (cut, expected) in [(399_999, 0), (400_000, 4), (475_000, 4)] {
        let result = run(&format!(
            "options stop=victory crit=fixed;
            lacrimosa char lvl=80/80 awakening=0 talent=1 start_energy=120;
            target hp=100000000 def=0 resist%=0; active lacrimosa;
            lacrimosa attack:4, burst[after={cut}us]; wait(1);"
        ));
        completed(&result);
        let direct = result
            .report
            .hit_receipts
            .iter()
            .filter(|hit| {
                hit.command_index == Some(3)
                    && result
                        .report
                        .hit_metadata(hit)
                        .unwrap()
                        .packet
                        .damage_effect_id
                        .starts_with("GE_Player_Lacrimosa_Melee")
            })
            .count();
        assert_eq!(direct, expected);
    }
}
