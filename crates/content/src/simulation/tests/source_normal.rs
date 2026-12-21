use crate::simulation::tests::support::run_source as run;

#[test]
fn source_next_normal_tracks_two_continuing_chains_for_every_released_owner() {
    let unknown = "character:9999";
    let mut generic = crate::characters::RuntimeState::new(unknown);
    assert!(crate::registry::lookup_kit(unknown).is_none());
    assert!(generic.kit().is_none());
    assert!(generic.normal_chain_fields().is_none());
    assert!(generic.next_normal(0).is_err());
    for owner in crate::registry::character_descriptors().unwrap() {
        let name = owner.slug;
        let length = if matches!(name, "aurelia" | "akane") {
            4
        } else {
            5
        };
        let result = run(&format!(
            "options stop=victory crit=fixed;
            {name} char lvl=80/80 awakening=0 talent=1,1,1 qte=1;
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
            {owner} char lvl=80/80 awakening=0 talent=1,1,1 qte=1;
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
fn haniel_second_section_closes_before_ordinary_recovery() {
    let opening = "options stop=victory crit=fixed;
        haniel char lvl=80/80 awakening=0 talent=1,1,1 qte=1;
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
        aurelia char lvl=80/80 awakening=0 talent=1,1,1 qte=1;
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
        mint char lvl=80/80 awakening=0 talent=1,1,1 qte=1;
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
        mint char lvl=80/80 awakening=0 talent=1,1,1 qte=1;
        zero char lvl=80/80 awakening=0 talent=1,1,1 qte=1;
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
        mint char lvl=80/80 awakening=0 talent=1,1,1 qte=1;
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
        assert_eq!(state.next_normal(999_999).unwrap(), 1, "{name}");
        assert_eq!(state.next_normal(1_000_000).unwrap(), 4, "{name}");
        assert_eq!(state.next_normal(1_000_001).unwrap(), 1, "{name}");
        let (stage, deadline) = state.normal_chain_fields().unwrap();
        assert_eq!((*stage, *deadline), (3, Some(1_000_000)));
    }
    let mut fadia = RuntimeState::new("character:1039");
    let state = fadia.fadia_mut().unwrap();
    state.normal_stage = 1;
    state.lilith_until_us = Some(2_000_000);
    state.lilith_stage = 4;
    assert_eq!(fadia.next_normal(1_999_999).unwrap(), 5);
    assert_eq!(fadia.next_normal(2_000_000).unwrap(), 2);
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
        assert_eq!(hotori.next_normal(1_000_000).unwrap(), expected);
        assert_eq!(hotori.hotori_mut().unwrap().timepiece.katana_count, count);
    }
    assert_eq!(hotori.next_normal(9_000_000).unwrap(), 1);
}

#[test]
fn counted_loops_preserve_adjacent_inputs_and_read_only_counters() {
    let source = "options stop=victory crit=fixed;
        haniel char lvl=80/80 awakening=0 talent=1,1,1 qte=1;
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
