use crate::simulation::tests::support::run_source as run;

#[test]
fn source_next_normal_tracks_two_continuing_chains_for_every_released_owner() {
    let unknown = "character:9999";
    let mut generic = crate::characters::RuntimeState::new(unknown);
    assert!(crate::registry::lookup_kit(unknown).is_none());
    assert!(generic.kit().is_none());
    assert!(generic.normal_chain_fields().is_none());
    assert!(generic.next_normal(0, 0).is_err());
    for owner in crate::registry::character_descriptors().unwrap() {
        let name = owner.slug;
        let length = if matches!(name, "aurelia" | "akane") {
            4
        } else {
            5
        };
        let result = run(&format!(
            "options stop=victory crit=fixed;
            {name} char lvl=80/80 awakening=0 talent=1;
            target hp=100000000 def=0 resist%=0; active {name};
            repeat 2 {{
                for let stage=1; stage<={length}; stage=stage+1 {{
                    if .{name}.normal!=stage {{let assertion_failure=1/0;}}
                    {name} attack;
                }}
                if .{name}.normal!=1 {{let assertion_failure=1/0;}}
            }}"
        ));
        assert!(
            result.report.success && result.report.execution_completed,
            "{name}: {:?}",
            result.diagnostic
        );
        assert_eq!(result.request.actions.len(), length * 2, "{name}");
    }
}

#[test]
fn guarded_and_delayed_normals_continue_the_same_open_section() {
    for (owner, packet) in [
        ("haniel", "GE_Player_Haniel_Melee2_Damage"),
        ("hathor", "GE_Player_Hathor_Melee2_Damage"),
    ] {
        let opening = format!(
            "options stop=victory crit=fixed;
            {owner} char lvl=80/80 awakening=0 talent=1;
            target hp=100000000 def=0 resist%=0; active {owner}; {owner} attack;"
        );
        let tap = run(&format!("{opening} {owner} attack;"));
        let gate = tap.occurrences[1].started_us;
        for (next, offset) in [
            (format!("if .{owner}.normal==2 {{{owner} attack;}}"), 0),
            (format!("delay(1us); {owner} attack;"), 1),
        ] {
            let result = run(&format!("{opening} {next}"));
            assert!(
                result.report.execution_completed,
                "{owner}: {:?}",
                result.diagnostic
            );
            assert_eq!(result.request.actions.len(), 2, "{owner}: {next}");
            assert_eq!(
                result.request.actions[1].timestamp_us(),
                gate + offset,
                "{owner}: {next}"
            );
            assert!(
                result.report.hit_receipts.iter().any(|hit| {
                    hit.command_index == Some(1)
                        && result
                            .report
                            .hit_metadata(hit)
                            .unwrap()
                            .packet
                            .damage_effect_id
                            == packet
                }),
                "{owner}: {next}"
            );
            super::assert_native_replay(&result);
        }
    }
}

#[test]
fn guarded_burst_observes_the_normal_window_without_a_following_attack() {
    // Haniel's N3 window closes before the exact press. The choice made
    // when it opened must survive until the selected Burst is attempted.
    for (owner, energy, chain, next, press_ms) in [
        ("haniel", 120, "attack:2", 3, 650),
        ("hathor", 100, "attack", 2, 400),
        ("nitsa", 100, "attack", 2, 550),
        ("baicang", 120, "attack, attack[hold=200ms]", 3, 1100),
        ("baicang", 120, "attack:3, attack[hold=200ms]", 4, 1100),
    ] {
        let opening = format!(
            "options stop=victory;
            {owner} char lvl=80/80 awakening=0 talent=8 start_energy={energy};
            target hp=1000000000 lvl=80 resist%=0.2; active {owner};
            {owner} {chain};"
        );
        let burst = format!("{owner} burst[after={press_ms}ms];");
        let direct = run(&format!("{opening} {burst}"));
        let guarded = run(&format!(
            "{opening} if .{owner}.normal == {next} && .{owner}.burst.ready {{
                {burst}
            }} else {{ {owner} skill; }}"
        ));
        assert!(
            direct.report.execution_completed,
            "{owner}: {:?}",
            direct.diagnostic
        );
        assert!(
            guarded.report.execution_completed,
            "{owner}: {:?}",
            guarded.diagnostic
        );
        assert_eq!(guarded.request.actions, direct.request.actions, "{owner}");
        super::assert_native_replay(&guarded);
    }
}

#[test]
fn live_hold_duration_selects_normal_three_before_checkmate() {
    let tap = "nitsa attack[hold=100ms+100ms*(.nitsa.normal!=3)];";
    for next in [
        tap.to_owned(),
        format!("if .nitsa.hyperempathy.active {{ {tap} }} else {{ nitsa skill; }}"),
    ] {
        let result = run(&format!(
            "options strict=false duration=25;
             nitsa char lvl=80/80 awakening=[1] talent=8 start_energy=100;
             target lvl=80 hp=1000000000 resist%=0.2 boss=true; active nitsa;
             nitsa skill:4, attack:2; {next} nitsa burst; wait(.duration);"
        ));
        assert!(result.report.execution_completed, "{:?}", result.diagnostic);
        // The N3 window opens and closes before the held attack's gate.
        assert_eq!(result.request.actions[6].timestamp_us(), 7_351_632);
        assert_eq!(result.request.hold_inputs[&6].duration_us, 100_000);
        super::assert_native_replay(&result);
    }
}

#[test]
fn live_hold_duration_rechecks_cooldown_between_tap_and_heavy_gates() {
    let result = run("options strict=false duration=25 input_delay=140ms;
        baicang char lvl=80/80 awakening=[] talent=8 start_energy=120;
        target lvl=80 hp=1000000000 resist%=0.2 boss=true; active baicang;
        baicang skill, attack:13;
        if .baicang.burst.ready {
            baicang attack[hold=100ms+100ms*(!.baicang.skill.ready)];
        } else { baicang skill; }
        baicang skill; wait(.duration);");
    assert!(result.report.execution_completed, "{:?}", result.diagnostic);
    // At 14 s the selected hold becomes a tap, whose gate is already open.
    assert_eq!(result.request.actions[14].timestamp_us(), 14_140_000);
    assert_eq!(result.request.hold_inputs[&14].duration_us, 100_000);
    super::assert_native_replay(&result);
}

#[test]
fn guarded_burst_can_select_when_haniels_third_normal_window_closes() {
    // Hotori becomes ready at 1 s, inside N2's [986916, 1005575) window.
    // At full recovery N3 would be selectable again.
    let result = run("options stop=victory input_delay=80ms;
        haniel char lvl=80/80 awakening=0 talent=8 start_energy=120;
        hotori char lvl=80/80 awakening=0 talent=8 start_energy=114;
        target hp=1000000000 lvl=80 resist%=0.2; active haniel;
        haniel attack:2;
        if .hotori.burst.ready && .haniel.normal == 1 {
            haniel burst[after=670ms];
        } else { haniel skill; }");
    assert!(result.report.execution_completed, "{:?}", result.diagnostic);
    assert_eq!(result.request.actions[2].timestamp_us(), 1_055_512);
    super::assert_native_replay(&result);
}

#[test]
fn guarded_burst_sees_morning_tomato_expire_off_field() {
    let result = run("options stop=victory swap_delay=200ms;
        lacrimosa char lvl=80/80 awakening=0 talent=8 +params=[technique=morning];
        sakiri char lvl=80/80 awakening=0 talent=8 start_energy=120;
        target hp=1000000000 lvl=80 resist%=0.2; active lacrimosa;
        lacrimosa skill; sakiri swap, attack:2;
        if .lacrimosa.normal == 1 && .sakiri.burst.ready {
            sakiri burst[after=850ms];
        } else { lacrimosa attack; }");
    assert!(result.report.execution_completed, "{:?}", result.diagnostic);
    // Morning Tomato ends at 1,471,370 us, after N2 contacts and before Burst.
    assert_eq!(result.request.actions[4].timestamp_us(), 1_592_377);
    super::assert_native_replay(&result);
}

#[test]
fn haniel_second_section_closes_before_ordinary_recovery() {
    let opening = "options stop=victory crit=fixed;
        haniel char lvl=80/80 awakening=0 talent=1;
        target hp=100000000 def=0 resist%=0; active haniel; haniel attack:2;";
    let inside = run(&format!("{opening} delay(18658us); haniel attack;"));
    assert!(inside.report.execution_completed, "{:?}", inside.diagnostic);
    assert_eq!(inside.request.actions[2].timestamp_us(), 305_512 + 620_062);
    assert!(inside.report.hit_receipts.iter().any(|hit| {
        hit.command_index == Some(2)
            && inside
                .report
                .hit_metadata(hit)
                .unwrap()
                .packet
                .damage_effect_id
                == "GE_Player_Haniel_Melee3_Damage"
    }));
    let closed = run(&format!("{opening} delay(18659us); haniel attack;"));
    let rejected = serde_json::to_value(&closed.report.rejected_action).unwrap();
    assert_eq!(rejected["reason"]["until_us"], 305_512 + 722_267);
    super::assert_native_replay(&closed);
}

#[test]
fn aurelia_riposte_opens_the_third_legato_section_before_ordinary_recovery() {
    let opening = "options stop=victory crit=fixed stamina_capacity=100 initial_stamina=100
        stamina_use_efficiency%=1 stamina_recovery_rate=10;
        aurelia char lvl=80/80 awakening=0 talent=1;
        target hp=100000000 def=0 resist%=0; active aurelia;
        aurelia dash[critical=true]; aurelia attack;";
    let result = run(&format!(
        "{opening} if .aurelia.normal==3 {{aurelia attack;}}"
    ));
    assert!(result.report.execution_completed, "{:?}", result.diagnostic);
    assert_eq!(result.request.actions.len(), 3);
    let riposte_start = result.request.actions[1].timestamp_us();
    let gate = riposte_start + 1_129_515;
    assert_eq!(result.request.actions[2].timestamp_us(), gate);
    assert_eq!(
        result.report.hit_receipts[0].time_us,
        riposte_start + 406_143
    );
    let contacts = &result.report.hit_receipts[1..];
    assert_eq!(contacts.len(), 3);
    for (hit, offset) in contacts.iter().zip([151_628, 290_798, 461_245]) {
        assert_eq!(
            result
                .report
                .hit_metadata(hit)
                .unwrap()
                .packet
                .damage_effect_id,
            "GE_Player_Mitsuki_Melee3_Damage"
        );
        assert_eq!(hit.time_us, gate + offset);
    }
    super::assert_native_replay(&result);

    let mut early = result.request;
    early.actions[2].set_timestamp_us(gate - 1);
    early.input_time_contexts.clear();
    let replay = crate::simulation::run_game_scenario_report(&early, &Default::default()).unwrap();
    let rejected = serde_json::to_value(replay.rejected_action).unwrap();
    assert_eq!(rejected["reason"]["until_us"], gate);

    let closed = run(&format!("{opening} delay(434036us); aurelia attack;"));
    let rejected = serde_json::to_value(&closed.report.rejected_action).unwrap();
    assert_eq!(rejected["reason"]["until_us"], riposte_start + 1_610_207);
    super::assert_native_replay(&closed);
}

#[test]
fn source_next_normal_reads_exact_gap_expiry_and_actual_packet_selection() {
    let result = run("options stop=victory crit=fixed;
        mint char lvl=80/80 awakening=0 talent=1;
        target hp=100000000 def=0 resist%=0; active mint;
        if .mint.normal!=1 {let assertion_failure=1/0;}
        mint attack;
        wait_until(2);
        if .mint.normal!=2 {let assertion_failure=1/0;}
        wait(0.000001);
        if .mint.normal!=1 {let assertion_failure=1/0;}
        mint attack;
        if .mint.normal!=2 {let assertion_failure=1/0;}
        mint skill;
        if .mint.normal!=1 {let assertion_failure=1/0;}");
    assert!(
        result.report.success && result.report.execution_completed,
        "{:?}",
        result.diagnostic
    );
    let normals: Vec<_> = result
        .report
        .hit_receipts
        .iter()
        .filter(|hit| {
            result.report.hit_metadata(hit).unwrap().action.ability_id == "GA_Mint019_Melee"
        })
        .map(|hit| {
            result
                .report
                .hit_metadata(hit)
                .unwrap()
                .packet
                .damage_effect_id
                .as_str()
        })
        .collect();
    assert_eq!(
        normals,
        [
            "GE_Player_Mint_Melee1_Damage_New",
            "GE_Player_Mint_Melee2_Damage_New",
            "GE_Player_Mint_Melee1_Damage_New",
            "GE_Player_Mint_Melee2_Damage_New"
        ]
    );
}

#[test]
fn source_next_normal_survives_a_skipped_swap_and_resets_on_field_exit() {
    let result = run("options stop=victory crit=fixed;
        mint char lvl=80/80 awakening=0 talent=1;
        zero char lvl=80/80 awakening=0 talent=1;
        target hp=100000000 def=0 resist%=0; active mint;
        mint attack;
        if .mint.normal!=2 {let assertion_failure=1/0;}
        if !.mint.onfield { mint swap; }
        if .mint.normal!=2 {let assertion_failure=1/0;}
        zero swap;
        if .mint.normal!=1 {let assertion_failure=1/0;}
        wait(900ms); mint attack;
        if .mint.normal!=2 {let assertion_failure=1/0;}");
    assert!(
        result.report.success && result.report.execution_completed,
        "{:?}",
        result.diagnostic
    );
}

#[test]
fn source_next_normal_queries_leave_rng_and_native_replay_unchanged() {
    let prefix = "options stop=victory crit=random;
        mint char lvl=80/80 awakening=0 talent=1;
        target hp=100000000 def=0 resist%=0; active mint;";
    let baseline = run(&format!(
        "{prefix} repeat 2 {{for let i=1; i<=5; i=i+1 {{mint attack;}}}}"
    ));
    let observed = run(&format!(
        "{prefix}
        repeat 2 {{
            for let i=1; i<=5; i=i+1 {{
                repeat 3 {{if .mint.normal!=i {{let assertion_failure=1/0;}}}}
                mint attack;
            }}
        }}"
    ));
    assert!(observed.report.success && observed.report.execution_completed);
    super::assert_same_combat(&observed.report, &baseline.report);
    let replay =
        crate::simulation::run_game_scenario_report(&observed.request, &Default::default())
            .unwrap();
    assert!(
        serde_json::to_value(&observed.report).unwrap() == serde_json::to_value(replay).unwrap()
    );
}

#[test]
fn source_next_normal_reads_owner_boundaries_and_modes_without_advancing_them() {
    use crate::characters::RuntimeState;
    for name in ["character:1021", "character:1020", "character:1025"] {
        let mut state = RuntimeState::new(name);
        match &mut state {
            RuntimeState::Edgar(s) => s.clock = Some(Default::default()),
            RuntimeState::Haniel(s) => s.clock = Some(Default::default()),
            RuntimeState::Hathor(s) => s.clock = Some(Default::default()),
            _ => unreachable!(),
        }
        let (stage, deadline) = state.normal_chain_fields().unwrap();
        *stage = 3;
        *deadline = Some(1_000_000);
        assert_eq!(state.next_normal(999_999, 999_999).unwrap(), 1, "{name}");
        assert_eq!(
            state.next_normal(1_000_000, 1_000_000).unwrap(),
            4,
            "{name}"
        );
        assert_eq!(
            state.next_normal(1_000_001, 1_000_001).unwrap(),
            1,
            "{name}"
        );
        let (stage, deadline) = state.normal_chain_fields().unwrap();
        assert_eq!((*stage, *deadline), (3, Some(1_000_000)));
    }
    let mut fadia = RuntimeState::new("character:1039");
    let state = fadia.fadia_mut().unwrap();
    state.normal_stage = 1;
    state.lilith_until_us = Some(2_000_000);
    state.lilith_stage = 4;
    assert_eq!(fadia.next_normal(1_999_999, 1_999_999).unwrap(), 5);
    assert_eq!(fadia.next_normal(2_000_000, 2_000_000).unwrap(), 2);
    assert_eq!(fadia.fadia_mut().unwrap().lilith_stage, 4);

    let mut hotori = RuntimeState::new("character:1052");
    hotori.hotori_mut().unwrap().timepiece.mode =
        Some(crate::characters::hotori::timepiece::Mode {
            entry_us: 1_000_000,
            end_us: 9_000_000,
            records_n: 0,
            root_command_index: 0,
            burst_coordinate: 0,
        });
    for (count, expected) in [(0, 1), (4, 5), (5, 1), (9, 5), (10, 6), (11, 1)] {
        hotori.hotori_mut().unwrap().timepiece.katana_count = count;
        assert_eq!(hotori.next_normal(1_000_000, 1_000_000).unwrap(), expected);
        assert_eq!(hotori.hotori_mut().unwrap().timepiece.katana_count, count);
    }
    assert_eq!(hotori.next_normal(9_000_000, 9_000_000).unwrap(), 1);
}

#[test]
fn counted_loops_preserve_adjacent_inputs_and_read_only_counters() {
    let source = "options stop=victory crit=fixed;
        haniel char lvl=80/80 awakening=0 talent=1;
        target hp=100000000 def=0 resist%=0; active haniel;";
    let direct = run(&format!("{source} haniel attack:3;"));
    for rotation in [
        "haniel attack; repeat 2 { haniel attack; }",
        "for i in 0..30 { if i==0 {haniel attack;} } haniel attack:2;",
        "let i=0; for i in 0..2 {for i in i..i+1 {if i>=0 {haniel attack;}}} haniel attack;",
        "haniel attack; if .time<1 {haniel attack:2;} else {for i in 0..200 {if i==199 {haniel skill;}}}",
        "haniel attack; if .time>=1 {for i in 0..200 {if i==199 {haniel skill;}}} else {haniel attack:2;}",
        "let n=2; haniel attack; if .time>=0 {repeat n { haniel attack; }}",
        "repeat 3 { repeat 1 { haniel attack; } }",
        "haniel attack; repeat 0 {wait(1);} for i in 3..1 {wait(1);} haniel attack:2;",
        "haniel attack; for i in 0..2 { haniel attack; }",
        "for i in 0..3 { haniel attack; }",
        "for i in 0..2 { for j in i..2 { if j>=i { haniel attack; } } }",
        "for i in 0..2 { haniel attack; } haniel attack;",
        "for i in -1..=1 { if i != 0 { haniel attack; } } haniel attack;",
        "let i=1; for i in 0..3 { if i<2 { haniel attack; } } if i==1 { haniel attack; }",
    ] {
        let result = run(&format!("{source} {rotation}"));
        super::support::assert_completed_source(&result);
        super::assert_same_combat(&result.report, &direct.report);
    }
    let held = run(&format!(
        "{source} haniel attack[hold=0], attack[hold=199999us];"
    ));
    let counted = run(&format!(
        "{source} for i in 0..2 {{ haniel attack[hold=i*199999us]; }}"
    ));
    super::support::assert_completed_source(&counted);
    super::assert_same_combat(&counted.report, &held.report);
}

#[test]
fn riposte_normal_opens_at_the_owner_gate_and_uses_the_previewed_stage() {
    for (name, variant, setup, stage, gate, packet) in [
        (
            "nanally",
            "",
            "",
            3,
            857_234,
            "GE_Player_Nanally_Melee3_Damage",
        ),
        (
            "mint",
            "",
            "",
            3,
            638_459,
            "GE_Player_Mint_Melee4_Damage_New",
        ),
        (
            "daffodil",
            "",
            "",
            3,
            803_736,
            "GE_Player_Daffodill_Melee3_Damage",
        ),
        (
            "blackbird",
            "",
            "",
            2,
            640_082,
            "GE_Player_BlackBird_Melee2_Damage",
        ),
        (
            "blackbird",
            "start_energy=100",
            "blackbird burst;",
            3,
            556_749,
            "GE_Player_BlackBird_Evolve_Melee3_Damage",
        ),
        (
            "zero",
            "gender=female",
            "",
            2,
            618_307,
            "GE_Player_Female051_Melee2_Damage",
        ),
        (
            "zero",
            "gender=male",
            "",
            1,
            618_307,
            "GE_Player_Female046_Melee1_Damage",
        ),
    ] {
        let opening = format!(
            "options stop=victory crit=fixed stamina_capacity=100 initial_stamina=100
            stamina_use_efficiency%=1 stamina_recovery_rate=10;
            {name} char lvl=80/80 awakening=0 talent=1 {variant};
            target hp=100000000 def=0 resist%=0; active {name};
            {setup} {name} dash[critical=true]; {name} attack;"
        );
        let result = run(&format!(
            "{opening} if .{name}.normal=={stage} {{ {name} attack; }}"
        ));
        assert!(
            result.report.execution_completed,
            "{packet} {:?}",
            result.diagnostic
        );
        let index = if setup.is_empty() { 2 } else { 3 };
        assert_eq!(result.request.actions.len(), index + 1, "{packet}");
        let start = result.request.actions[index - 1].timestamp_us();
        assert_eq!(
            result.request.actions[index].timestamp_us(),
            start + gate,
            "{packet}"
        );
        let first = result
            .report
            .hit_receipts
            .iter()
            .find(|h| h.command_index == Some(index))
            .unwrap();
        assert_eq!(
            result
                .report
                .hit_metadata(first)
                .unwrap()
                .packet
                .damage_effect_id,
            packet
        );
        super::assert_native_replay(&result);

        // A late tap still falls below the ordinary two-second chain timeout.
        let late = run(&format!("{opening} {name} attack[after=1500000us];"));
        assert!(
            late.report.execution_completed,
            "{packet} {:?}",
            late.diagnostic
        );
        let hit = late
            .report
            .hit_receipts
            .iter()
            .find(|h| h.command_index == Some(index))
            .unwrap();
        let effect = &late
            .report
            .hit_metadata(hit)
            .unwrap()
            .packet
            .damage_effect_id;
        assert!(
            effect.contains("_Melee1_Damage"),
            "{packet} restarted with {effect}"
        );
        super::assert_native_replay(&late);

        // These windows close before ordinary recovery.
        if let Some((end, recovery)) = match name {
            "daffodil" => Some((1_161_601, 1_171_201)),
            "zero" => Some((1_273_638, 1_323_147)),
            _ => None,
        } {
            let closed = run(&format!("{opening} {name} attack[after={end}us];"));
            let rejected = serde_json::to_value(closed.report.rejected_action).unwrap();
            assert_eq!(rejected["reason"]["until_us"], start + recovery, "{packet}");
        }

        let mut early = result.request;
        early.actions[index].set_timestamp_us(start + gate - 1);
        early.input_time_contexts.clear();
        let replay =
            crate::simulation::run_game_scenario_report(&early, &Default::default()).unwrap();
        let rejected = serde_json::to_value(replay.rejected_action).unwrap();
        assert_eq!(rejected["reason"]["until_us"], start + gate, "{packet}");
    }
}

#[test]
fn nanally_riposte_follow_up_respects_exact_presses_expiry_and_interruptions() {
    let opening = "options stop=victory crit=fixed stamina_capacity=100 initial_stamina=100
        stamina_use_efficiency%=1 stamina_recovery_rate=10;
        nanally char lvl=80/80 awakening=0 talent=1;
        target hp=100000000 def=0 resist%=0; active nanally;
        nanally dash[critical=true]; nanally attack[after=516666us];";
    let recorded = run(&format!(
        "{opening} nanally attack[after=941667us];
        if .nanally.normal==4 {{ nanally attack; }}"
    ));
    assert!(
        recorded.report.execution_completed,
        "{:?}",
        recorded.diagnostic
    );
    assert_eq!(recorded.request.actions.len(), 4);
    let riposte = recorded.request.actions[1].timestamp_us();
    let normal = recorded.request.actions[2].timestamp_us();
    assert_eq!(normal - riposte, 941_667);
    let hits = &recorded.report.hit_receipts;
    assert!(hits.len() >= 5);
    assert_eq!(hits[0].time_us, riposte + 267_562);
    assert_eq!(hits[1].time_us, normal + 232_926);
    for (hit, section) in
        hits.iter()
            .zip(["PerfectEvadeAttack", "Melee3", "Melee4", "Melee5", "Melee6"])
    {
        assert_eq!(
            recorded
                .report
                .hit_metadata(hit)
                .unwrap()
                .packet
                .damage_effect_id,
            format!("GE_Player_Nanally_{section}_Damage")
        );
    }
    super::assert_native_replay(&recorded);

    for (input, section) in [
        ("nanally attack[after=1291269us];", "Melee3"),
        ("nanally attack[after=1291270us];", "Melee1"),
        (
            "nanally jump[after=800000us]; nanally attack[after=150000us];",
            "Melee1",
        ),
    ] {
        let result = run(&format!("{opening} {input}"));
        assert!(
            result.report.execution_completed,
            "{input} {:?}",
            result.diagnostic
        );
        let hit = &result.report.hit_receipts[1];
        assert_eq!(
            result
                .report
                .hit_metadata(hit)
                .unwrap()
                .packet
                .damage_effect_id,
            format!("GE_Player_Nanally_{section}_Damage"),
            "{input}"
        );
        super::assert_native_replay(&result);
    }
}

#[test]
fn riposte_normal_window_excludes_daffodil_branch_and_mint_approach() {
    for (name, modifier, normal_gate, recovery, packet, impact) in [
        (
            "daffodil",
            "hold=200ms",
            803_736,
            1_171_201,
            "GE_Player_Daffodill_Branch5_Damage",
            104_054,
        ),
        (
            "mint",
            "approach=true",
            638_459,
            740_505,
            "GE_Player_Mint_Melee1_Damage_New",
            205_847,
        ),
    ] {
        let opening = format!(
            "options stop=victory crit=fixed stamina_capacity=100 initial_stamina=100
            stamina_use_efficiency%=1 stamina_recovery_rate=10;
            {name} char lvl=80/80 awakening=0 talent=1;
            target hp=100000000 def=0 resist%=0; active {name};
            {name} dash[critical=true]; {name} attack;"
        );
        let result = run(&format!("{opening} {name} attack[{modifier}];"));
        assert!(
            result.report.execution_completed,
            "{name} {:?}",
            result.diagnostic
        );
        let start = result.request.actions[1].timestamp_us();
        assert_eq!(
            result.request.actions[2].timestamp_us(),
            start + recovery,
            "{name}"
        );
        let hit = result
            .report
            .hit_receipts
            .iter()
            .find(|h| h.command_index == Some(2))
            .unwrap();
        assert_eq!(
            result
                .report
                .hit_metadata(hit)
                .unwrap()
                .packet
                .damage_effect_id,
            packet
        );
        assert_eq!(hit.time_us, start + recovery + impact);
        super::assert_native_replay(&result);

        let early = run(&format!(
            "{opening} {name} attack[{modifier},after={normal_gate}us];"
        ));
        let rejected = serde_json::to_value(&early.report.rejected_action).unwrap();
        assert_eq!(rejected["reason"]["until_us"], start + recovery, "{name}");
        super::assert_native_replay(&early);
    }
}
