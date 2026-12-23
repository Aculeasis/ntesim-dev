use super::*;

fn run(rotation: &str) -> SourceScenarioReport {
    run_with_build("awakening=0 talent=1", rotation)
}

fn run_with_build(build: &str, rotation: &str) -> SourceScenarioReport {
    PreparedSourceScenario::new(
        &format!(
            "options stop=victory iteration=1 crit=fixed;
            hotori char lvl=80/80 {build} start_energy=120;
            mint char lvl=80/80 awakening=0 talent=1;
            target hp=100000000 def=0 resist%=0; active hotori; {rotation}"
        ),
        Default::default(),
        &Default::default(),
    )
    .unwrap()
    .run(42)
    .unwrap()
}

fn times(result: &SourceScenarioReport, kind: &str) -> Vec<u64> {
    result
        .report
        .trace
        .iter()
        .filter(|event| event.event_kind == kind)
        .map(|event| event.time_us)
        .collect()
}

fn completed(result: &SourceScenarioReport) {
    assert!(
        result.report.success && result.report.execution_completed,
        "{:?}",
        result.diagnostic
    );
    assert_native_replay(result);
}

#[test]
fn source_hotori_ground_combo_keeps_native_gates_beyond_default_recovery() {
    let result = run("hotori attack, attack, attack, attack, attack;");
    completed(&result);
    let starts: Vec<_> = result
        .occurrences
        .iter()
        .map(|action| action.started_us)
        .collect();
    assert_eq!(starts, [0, 298_451, 1_346_652, 2_111_712, 3_242_242]);

    let mut early = result.request.clone();
    early.actions[2].set_timestamp_us(1_346_651);
    let rejected = run_game_scenario(&early, &ExecutionLimits::default()).unwrap();
    assert_eq!(rejected["rejected_action"]["reason"]["until_us"], 1_346_652);

    let swap = run("hotori attack, attack; mint swap;");
    completed(&swap);
    assert_eq!(swap.occurrences.last().unwrap().started_us, 1_098_451);

    for (attacks, start) in [
        ("attack", 455_659),
        ("attack, attack", 1_398_655),
        ("attack, attack, attack", 2_197_261),
    ] {
        let result = run(&format!("hotori {attacks}, skill;"));
        completed(&result);
        assert_eq!(result.occurrences.last().unwrap().started_us, start);
    }
}

#[test]
fn source_hotori_jump_uses_outgoing_input_gate_without_consuming_katana_count() {
    for (opening, start) in [
        ("hotori attack;", 322_190),
        ("hotori skill;", 1_193_047),
        ("hotori plunge[airtime=0.25s,height_bonus%=0.5];", 458_606),
        ("hotori burst;", 4_604_238),
        ("hotori burst; hotori attack;", 4_933_697),
        (
            "hotori burst; hotori plunge[airtime=0.25s,height_bonus%=0.5];",
            5_198_150,
        ),
    ] {
        let result = run(&format!("{opening} hotori jump, attack;"));
        completed(&result);
        assert_eq!(times(&result, "jump"), [start]);
        if opening == "hotori burst; hotori attack;" {
            assert!(result.report.hit_receipts.iter().any(|hit| {
                result
                    .report
                    .hit_metadata(hit)
                    .unwrap()
                    .packet
                    .damage_effect_id
                    == "GE_Player_Jin_UltraSkillMelee2_Damage"
                    && hit.time_us == start + 158_106
            }));
        }
    }
}

#[test]
fn source_hotori_adjacent_plunge_uses_ordinary_recovery_in_both_modes() {
    let plunge = "hotori plunge[airtime=0.25s,height_bonus%=0.5];";
    for (opening, start, packet) in [
        ("", 800_000, crate::characters::hotori::plunge::NORMAL),
        (
            "hotori burst;",
            5_622_219,
            crate::characters::hotori::plunge::TIME_STOP,
        ),
    ] {
        let adjacent = run(&format!("{opening} hotori attack; {plunge}"));
        completed(&adjacent);
        assert_eq!(adjacent.occurrences.last().unwrap().started_us, start);
        assert!(adjacent.report.hit_receipts.iter().any(|hit| {
            adjacent
                .report
                .hit_metadata(hit)
                .unwrap()
                .packet
                .damage_effect_id
                == packet
                && hit.time_us == start + 282_851
        }));
    }
}

#[test]
fn source_hotori_katana_uses_effective_burst_talent_until_the_finisher() {
    // Rates in thousandths for held N1, both N2 contacts, B4 finisher and ordinary N1.
    for (build, expected) in [
        (
            "awakening=[6] talent=8,8,10,1",
            [762, 468, 1273, 11994, 343],
        ),
        (
            "awakening=[6] talent=9,8,10,1",
            [762, 468, 1273, 11994, 370],
        ),
        (
            "awakening=[6] talent=8,9,10,1",
            [762, 468, 1273, 11994, 343],
        ),
        ("awakening=[6] talent=8,8,9,1", [705, 433, 1179, 11106, 343]),
        (
            "awakening=[1,2,6] talent=8,8,9,1",
            [762, 468, 1273, 11994, 370],
        ),
    ] {
        let result = run_with_build(
            build,
            "hotori burst; hotori attack[hold=0.2s]; hotori attack:11;",
        );
        completed(&result);
        let hits = &result.report.hit_receipts;
        assert_eq!(hits.len(), 38, "{build}");
        for (index, rate) in [10, 11, 12, 36, 37].into_iter().zip(expected) {
            assert_eq!(
                ExactFraction::from_ratio(hits[index].scaling_rate).unwrap(),
                ExactFraction::new(rate, 1000).unwrap(),
                "{build} hit {index}"
            );
        }
    }
}

#[test]
fn source_hotori_plunge_and_held_input_preserve_katana_count_and_finisher() {
    let result = run("hotori plunge[airtime=0.25s,height_bonus%=0.5];
        hotori burst;
        hotori attack[hold=1.1s];
        if .hotori.normal!=2 {let assertion_failure=1/0;}
        hotori plunge[airtime=0.2s,height_bonus%=0.5];
        if .hotori.normal!=2 || .hotori.energy!=0 {let assertion_failure=1/0;}
        while .hotori.time_stop.active {hotori attack;}");
    completed(&result);
    assert_eq!(times(&result, "hotori_katana_count").len(), 10);
    assert_eq!(times(&result, "hotori_time_stop_finisher").len(), 1);
    assert!(times(&result, "hotori_time_stop_expired").is_empty());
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
                .contains("AirAttack_Damage")
        })
        .collect();
    assert_eq!(hits.len(), 2);
    assert!(hits.iter().all(|hit| hit.scaling_rate
        == Ratio {
            numerator: 18,
            denominator: 25
        }));
    assert_eq!(
        result
            .report
            .hit_metadata(hits[0])
            .unwrap()
            .packet
            .damage_effect_id,
        "GE_Player_Jin_AirAttack_Damage"
    );
    assert_eq!(hits[0].time_us, 282_851);
    assert_eq!(
        result
            .report
            .hit_metadata(hits[1])
            .unwrap()
            .packet
            .damage_effect_id,
        "GE_Player_Jin_UltraAirAttack_Damage"
    );
    let cycle = result.report.final_actor_states[0].cycle.as_ref().unwrap();
    assert_eq!(cycle.current, 10);
}

#[test]
fn source_hotori_guarded_two_cycles_keep_katana_finisher_and_timepiece_carry() {
    let result = run("repeat 2 {
        let start=.time;
        if .hotori.energy!=120 {let assertion_failure=1/0;}
        hotori burst;
        while .hotori.time_stop.active {hotori attack;}
        if .hotori.normal!=1 {let assertion_failure=1/0;}
        wait(40-(.time-start));
    }");
    completed(&result);
    assert_eq!(result.report.hits_settled, 74);
    assert_eq!(
        times(&result, "hotori_time_stop_enter"),
        [2_183_333, 54_018_126]
    );
    assert_eq!(
        times(&result, "hotori_time_stop_finisher"),
        [11_834_793, 63_669_586]
    );
    assert!(times(&result, "hotori_time_stop_expired").is_empty());
    let timepiece = &serde_json::to_value(&result.report.final_actor_states[0]).unwrap()["fractional_resources"]
        ["hotori.timepiece"];
    assert_eq!(timepiece["spent"], serde_json::json!("240/1"));
    assert_eq!(timepiece["conserved"], true);
    assert_eq!(result.report.absolute_elapsed_us, 103_669_586);
}

#[test]
fn source_hotori_fixed_repeat_spills_into_ordinary_mode_after_finisher() {
    let clean_switch = run("hotori burst;
        while .hotori.time_stop.active {
            hotori attack;
        }
        mint swap;");
    completed(&clean_switch);
    assert_eq!(
        times(&clean_switch, "hotori_time_stop_finisher"),
        [11_834_793]
    );
    assert_eq!(
        clean_switch.occurrences.last().unwrap().started_us,
        12_537_037
    );
    assert_eq!(clean_switch.report.final_buff_state.active_actor_index, 1);

    let held_switch = run("hotori burst;
        while .hotori.time_stop.active {
            if .hotori.normal==6 {hotori attack[hold=2.3s];}
            else {hotori attack;}
        }
        mint swap;");
    completed(&held_switch);
    assert_eq!(
        times(&held_switch, "hotori_time_stop_finisher"),
        [11_834_793]
    );
    assert_eq!(
        held_switch.occurrences.last().unwrap().started_us,
        12_676_936
    );

    let result = run("hotori burst; repeat 11 {hotori attack;} hotori attack; mint swap;");
    completed(&result);
    assert_eq!(times(&result, "hotori_time_stop_finisher"), [11_834_793]);
    let ordinary: Vec<_> = result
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
                == "GE_Player_Jin_Melee1_Damage"
        })
        .collect();
    assert_eq!(ordinary.len(), 1);
    assert!(ordinary[0].time_us > 11_834_793);
    assert_eq!(result.report.final_buff_state.active_actor_index, 1);
    let full_recovery = run("hotori burst; repeat 12 {hotori attack; wait(0);} mint swap;");
    completed(&full_recovery);
    assert_eq!(
        times(&full_recovery, "hotori_time_stop_expired"),
        [14_183_333]
    );
    assert!(full_recovery.report.hit_receipts.iter().any(|hit| {
        full_recovery
            .report
            .hit_metadata(hit)
            .unwrap()
            .packet
            .damage_effect_id
            == "GE_Player_Jin_Melee1_Damage"
    }));
}

#[test]
fn source_hotori_adjacent_switch_and_authored_wait_reach_the_time_stop_timeout() {
    for next in ["mint swap;", "mint attack;"] {
        let result = run(&format!("mint swap; wait(900ms); hotori burst; {next}"));
        completed(&result);
        // Mint can return as soon as the field restriction ends.
        assert_eq!(times(&result, "hotori_time_stop_expired"), [15_083_333]);
        assert_eq!(result.occurrences.last().unwrap().started_us, 15_083_333);
    }
    let result = run("incoming hotori at=3 damage=100;
        incoming hotori at=16 damage=100;
        hotori burst; wait_until(14.183333);
        if .hotori.time_stop.active || .hotori.energy!=0 {let assertion_failure=1/0;}
        mint swap; wait_until(31);");
    completed(&result);
    assert_eq!(times(&result, "hotori_time_stop_expired"), [14_183_333]);
    assert_eq!(
        result
            .report
            .incoming_damage_receipts
            .iter()
            .map(|event| event.time_us)
            .collect::<Vec<_>>(),
        [17_183_333, 30_183_333]
    );
}

#[test]
fn source_hotori_explicit_waits_consume_real_mode_budget_without_extra_attacks() {
    let result = run("hotori burst;
        while .hotori.time_stop.active {hotori attack; wait(3);}
        mint swap;");
    completed(&result);
    assert_eq!(times(&result, "hotori_time_stop_expired"), [14_183_333]);
    assert!(times(&result, "hotori_time_stop_finisher").is_empty());
    assert_eq!(
        result
            .report
            .hit_receipts
            .iter()
            .filter(|hit| result
                .report
                .hit_metadata(hit)
                .unwrap()
                .packet
                .damage_effect_id
                .starts_with("GE_Player_Jin_UltraSkillMelee"))
            .count(),
        7
    );
}

#[test]
fn source_hotori_buds_preserve_their_owner_pause_policy_and_restored_lifetimes() {
    for level in [30, 80] {
        let source = format!(
            "options duration=30 iteration=1 crit=fixed;
            mint char lvl=80/80 awakening=0 talent=1 start_cycle=100;
            hotori char lvl={level}/{level} awakening=0 talent=1 start_energy=120;
            target hp=100000000 def=0 resist%=0; active mint;
            hotori swap; hotori burst; wait(45);"
        );
        let result = PreparedSourceScenario::new(&source, Default::default(), &Default::default())
            .unwrap()
            .run(42)
            .unwrap();
        completed(&result);
        let entry = times(&result, "hotori_time_stop_enter")[0];
        let setup = entry - result.occurrences[1].started_us;
        let pistils: Vec<_> = result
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
                    == "ntesim.reaction.blossom"
            })
            .map(|hit| hit.time_us)
            .collect();
        let expected: Vec<_> = if level == 30 {
            vec![]
        } else {
            [2_000_000, 4_000_000, 6_000_000, 8_000_000, 10_000_000]
                .into_iter()
                .map(|time| 750_000 + time + 500_000 + setup)
                .collect()
        };
        assert_eq!(pistils, expected, "level {level}, entry {entry}");
    }
}

#[test]
fn source_hotori_b2_allows_mirror_image_to_start_during_time_stop() {
    let result = super::support::run_source(
        "options duration=30 seed=42;
         hotori char lvl=80/80 awakening=0 talent=8 start_cycle=100;
         iroi char lvl=80/80 awakening=0 talent=8;
         target lvl=80 hp=100000000 resist%=0.2; active hotori;
         iroi swap; hotori burst; wait(40);",
    );
    completed(&result);
    let copies: Vec<_> = result
        .report
        .trace
        .iter()
        .filter(|e| {
            e.event_kind == "reaction_damage"
                && e.data.as_ref().and_then(|d| d.copied) == Some(true)
        })
        .map(|e| e.time_us)
        .collect();
    // Iroi connects at 784391 us. Each launch travels for 0.5 s. Only Burst setup pauses the three-second delay.
    let expected: Vec<_> = (0..20)
        .map(|i| 784_391 + 2_183_333 + 3_000_000 + 700_000 + i * 524_000 + 500_000)
        .collect();
    assert_eq!(copies, expected);
}

#[test]
fn source_hotori_object_lifetime_pauses_in_setup_and_progresses_in_active_stop() {
    let source = "options stop=victory iteration=1 crit=fixed;
        haniel char lvl=80/80 awakening=0 talent=1;
        hotori char lvl=80/80 awakening=0 talent=1 start_energy=120;
        target hp=100000000 def=0 resist%=0; active haniel;
        haniel skill; let speaker_remaining=.haniel.mods.hootie;
        hotori burst;
        if !.haniel.hootie.active || .haniel.mods.hootie>=speaker_remaining {let assertion_failure=1/0;}
        wait(.haniel.mods.hootie);
        if .haniel.hootie.active || !.hotori.time_stop.active {let assertion_failure=1/0;}";
    let result = PreparedSourceScenario::new(source, Default::default(), &Default::default())
        .unwrap()
        .run(42)
        .unwrap();
    completed(&result);
    let entry = times(&result, "hotori_time_stop_enter")[0];
    let expiry = result.occurrences.last().unwrap().completed_us.unwrap();
    assert!(expiry > entry && expiry < entry + 12_000_000);
}

#[test]
fn source_hotori_time_stop_preserves_hootie_while_ace_suspends_its_lifetime() {
    use ntesim_core::kernel::timing::ClockDomain;
    for setup in [
        "haniel skill; wait_until(7.5); let remaining=.haniel.mods.hootie; haniel burst;",
        "haniel burst; haniel skill; let remaining=8;",
    ] {
        let source = "options stop=victory iteration=1 crit=fixed;
        haniel char lvl=80/80 awakening=0 talent=1 start_energy=120;
        hotori char lvl=80/80 awakening=0 talent=1 start_energy=120;
        target hp=1000000000 def=0 resist%=0; active haniel;
        SETUP hotori burst; wait(10);
        if !.haniel.paranormal_ace.active || .haniel.mods.hootie!=.haniel.mods.paranormal_ace+remaining
            {let assertion_failure=1/0;}
        wait(.haniel.mods.paranormal_ace);
        if .haniel.paranormal_ace.active || .haniel.mods.hootie!=remaining
            {let assertion_failure=1/0;}
        wait(remaining-0.000001);
        if !.haniel.hootie.active {let assertion_failure=1/0;}
        wait(0.000001);
        if .haniel.hootie.active || .haniel.res.harmony!=0 {let assertion_failure=1/0;}";
        let result = super::support::run_source(&source.replace("SETUP", setup));
        completed(&result);
        let entry = times(&result, "hotori_time_stop_enter")[0];
        let catalog = result.report.timer_catalog.as_ref().unwrap();
        let timers = result
            .report
            .state_timeline
            .iter()
            .rev()
            .filter(|frame| frame.time_us <= entry)
            .find_map(|frame| frame.timers.as_ref())
            .unwrap();
        assert!(timers.iter().any(|timer| {
            let definition = &catalog[timer.timer_def_id];
            definition.key == "paused:hootie" && definition.clock_basis == ClockDomain::World
        }));
    }
}

#[test]
fn hotori_jump_drops_only_remaining_normal_contacts() {
    for (stage, gate, first) in [
        (2, 236_722, 165_945),
        (3, 252_201, 216_911),
        (5, 369_478, 315_562),
    ] {
        let result = run(&format!("hotori attack:{stage}, jump; wait(1);"));
        completed(&result);
        let start = result.request.actions[stage - 1].timestamp_us();
        assert_eq!(times(&result, "jump"), [start + gate]);
        assert_eq!(
            result
                .report
                .hit_receipts
                .iter()
                .filter(|hit| hit.command_index == Some(stage - 1))
                .map(|hit| hit.time_us)
                .collect::<Vec<_>>(),
            [start + first]
        );
    }
}

#[test]
fn hotori_fourth_normal_retains_each_actor_from_its_own_launch() {
    for (cut, hits) in [(116_666, 0), (116_667, 1), (250_000, 2), (610_000, 3)] {
        let result = run(&format!("hotori attack:4, burst[after={cut}us]; wait(18);"));
        completed(&result);
        assert_eq!(
            result
                .report
                .hit_receipts
                .iter()
                .filter(|hit| hit.command_index == Some(3))
                .count(),
            hits
        );
    }
}
