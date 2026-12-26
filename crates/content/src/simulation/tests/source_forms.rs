use crate::simulation::PreparedSourceScenario;

use crate::simulation::tests::support::run_source as run;

#[test]
fn source_set_menacing_gaze_preserves_passive_timing_and_feeds_the_next_hit() {
    let result = run("options stop=victory crit=fixed;
        shinku char lvl=80/80 awakening=[] talent=1;
        target hp=100000000 def=0 resist%=0; active shinku;
        set shinku.res.menacing_gaze = 7;
        if .shinku.menacing_gaze.active || .shinku.res.menacing_gaze!=7 {let fail=1/0;}
        wait_until(3);
        if !.shinku.menacing_gaze.active || .shinku.res.menacing_gaze!=8 {let fail=1/0;}
        set shinku.res.menacing_gaze = 0;
        if !.shinku.menacing_gaze.active || .shinku.res.menacing_gaze!=0 {let fail=1/0;}
        set shinku.res.menacing_gaze = 8;
        shinku attack;
        if .shinku.res.menacing_gaze!=0 {let fail=1/0;}");
    assert!(result.report.success, "{:?}", result.diagnostic);
    assert_eq!(result.occurrences[0].completed_us, Some(0));
    let hit = result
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
                == "GE_Player_Shinku_Watch_Damage"
        })
        .unwrap();
    assert_eq!(
        super::ExactFraction::from_ratio(hit.scaling_rate).unwrap(),
        super::ExactFraction::new(9, 1).unwrap()
    );
    super::assert_native_replay(&result);
}

#[test]
fn source_set_menacing_gaze_checks_presence_field_and_selected_awakenings() {
    let script = "options stop=victory crit=fixed;
        shinku char lvl=80/80 awakening=[3,4] talent=1;
        mint char lvl=80/80 awakening=[] talent=1;
        target hp=100000000 def=0 resist%=0; active mint;
        set shinku.res.menacing_gaze = 16;
        if .shinku.onfield || .shinku.res.menacing_gaze!=16 {let fail=1/0;}
        shinku swap; shinku attack;";
    let result = run(script);
    assert!(result.report.success, "{:?}", result.diagnostic);
    assert!(result.report.hit_receipts.iter().any(|hit| {
        result
            .report
            .hit_metadata(hit)
            .unwrap()
            .packet
            .damage_effect_id
            == "GE_Player_Shinku_WatchEx_Damage"
    }));
    super::assert_native_replay(&result);

    for (nodes, stacks, diagnostic) in [
        ("[4]", 0, "requires A3"),
        ("[3]", 9, "0 through 8"),
        ("[3,4]", 17, "0 through 16"),
    ] {
        let result = run(&script.replace("[3,4]", nodes).replace(
            "set shinku.res.menacing_gaze = 16",
            &format!("set shinku.res.menacing_gaze = {stacks}"),
        ));
        assert!(!result.report.success);
        assert!(
            result
                .diagnostic
                .as_ref()
                .unwrap()
                .message
                .contains(diagnostic)
        );
        assert_eq!(result.occurrences[0].completed_us, None);
        super::assert_native_replay(&result);
    }

    let missing = "options stop=victory; mint char lvl=80/80 awakening=[] talent=1;
        target hp=100000000 def=0 resist%=0; active mint; set shinku.res.menacing_gaze = 0;";
    let errors = PreparedSourceScenario::new(missing, Default::default(), &Default::default())
        .err()
        .unwrap();
    assert!(errors[0].message.contains("requires Shinku in the party"));
}

#[test]
fn zankou_a4_bloodfeast_waits_for_the_paid_burst_cost() {
    let source = "options stop=victory;
        zankou char lvl=80/80 awakening=[4] talent=8 start_energy=90;
        target hp=1000000000 lvl=80 resist%=0.2; active zankou;
        while !.zankou.bloodfeast.active { zankou attack; }
        if .zankou.burst.ready { zankou burst; }
        if .zankou.free_inferno.active { zankou burst; }";
    let result = run(source);
    let ready = run(&source.replace(".zankou.bloodfeast.active", ".zankou.burst.ready"));
    assert_eq!(result.report.final_actor_states[0].spent_energy, 120);
    super::assert_same_combat(&result.report, &ready.report);
    super::assert_native_replay(&result);
}

#[test]
fn source_zankou_live_permissions_and_readiness_drive_two_complete_legal_rotations() {
    let source="options stop=victory crit=random;
        zankou char lvl=80/80 awakening=[4] talent=1 start_energy=120;
        zankou add stats ce%=1;
        target hp=1000000000 def=0 resist%=0;active zankou;
        if !.zankou.bloodfeast.active || !.zankou.burst.ready {let assertion_failure=1/0;}
        repeat 2 {
            zankou attack[hold=200ms];
            if !.zankou.enhanced_entry.active || !.zankou.skill.ready {let assertion_failure=1/0;}
            zankou skill;
            if !.zankou.illusion.active || .zankou.mods.illusion<=0 {let assertion_failure=1/0;}
            while !.zankou.enhanced_soulcross.active {zankou attack;}
            if !.zankou.skill.ready {let assertion_failure=1/0;}
            zankou skill;
            if !.zankou.bloodfeast.active || !.zankou.burst.ready {let assertion_failure=1/0;}
            zankou burst;
            if !.zankou.free_inferno.active || !.zankou.burst.ready || .zankou.burst.cd || .zankou.mods.free_inferno<=0 {let assertion_failure=1/0;}
            zankou burst;
            if .zankou.free_inferno.active || .zankou.burst.ready || .zankou.burst.cd<=0 {let assertion_failure=1/0;}
            zankou attack:20;
        }";
    let result = run(source);
    assert!(
        result.report.execution_completed,
        "{:?}; {:?}",
        result.diagnostic, result.report.halt_diagnostic
    );
    assert_eq!(result.report.final_actor_states[0].spent_energy, 240);
    assert_eq!(
        result
            .report
            .trace
            .iter()
            .filter(|e| e.event_kind == "zankou_form_transition")
            .count(),
        4
    );
    super::assert_native_replay(&result);
}

#[test]
fn source_zankou_free_finisher_queries_expire_on_the_same_real_microsecond_as_admission() {
    let result=run("options stop=victory;zankou char lvl=80/80 awakening=[4] talent=1 start_energy=120;target hp=100000000 def=0 resist%=0;active zankou;
        zankou burst;let end=.time+.zankou.mods.free_inferno;
        if end!=5 {let assertion_failure=1/0;}
        wait(end-.time-0.000001);
        if !.zankou.free_inferno.active || !.zankou.burst.ready || .zankou.mods.free_inferno!=0.000001 {let assertion_failure=1/0;}
        wait(0.000001);
        if .zankou.free_inferno.active || .zankou.burst.ready || .zankou.mods.free_inferno {let assertion_failure=1/0;}");
    assert!(
        result.report.execution_completed,
        "{:?}; {:?}",
        result.diagnostic, result.report.halt_diagnostic
    );
    super::assert_native_replay(&result);
}

#[test]
fn source_chaos_native_periods_preserve_paid_verdicts_across_form_expiry() {
    let source = include_str!("../../../../../examples/chaos-native-cycles.nte");
    for (periods, horizon, energy_carry, energy_overflow, crime_overflow) in
        [(1, 75, 229, 16, 2574), (2, 150, 208, 90, 5530)]
    {
        let source = source
            .replace("repeat 2 {", &format!("repeat {periods} {{"))
            .replace("duration=150", &format!("duration={horizon}"));
        let result = run(&source);
        assert!(
            result.report.success && result.report.execution_completed,
            "{:?}; {:?}",
            result.diagnostic,
            result.report.halt_diagnostic
        );
        assert_eq!(result.request.actors[0].initial_energy, 0);
        assert_eq!(result.request.hold_inputs.len(), 2 * periods);
        assert_eq!(result.report.hits_settled, 111 * periods);
        let actor = serde_json::to_value(&result.report.final_actor_states[0]).unwrap();
        assert_eq!(actor["spent_energy"], 100 * periods);
        assert_eq!(actor["energy"], 57);
        assert_eq!(
            actor["charge_remainder"],
            serde_json::to_value(crate::simulation::ExactFraction::new(energy_carry, 250).unwrap())
                .unwrap()
        );
        assert_eq!(actor["overflow_energy"], energy_overflow);
        let crime = &actor["fractional_resources"]["chaos.crime"];
        for (field, value) in [
            ("current", 382),
            ("spent", 2000 * periods),
            ("overflow", crime_overflow),
        ] {
            assert_eq!(
                crime[field],
                serde_json::json!(format!("{}/{}", value, 1)),
                "{field}"
            );
        }
        assert_eq!(crime["conserved"], true);
        // Level8 .312 ATK * compiled2530.5 * (1 + set .10 + weapon .20) * DEF .5.
        assert_eq!(
            result.report.hit_receipts[0].non_crit_damage,
            crate::simulation::ExactFraction::new(2_565_927, 5000).unwrap()
        );
        assert_eq!(result.report.hit_receipts[0].time_us, 214_573);
        let full: Vec<_> = result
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
                    == "GE_Player_Chaos_Branch2_Damage_Ultra"
            })
            .collect();
        assert_eq!(full.len(), 4 * periods);
        for period in 0..periods {
            // The second captured transformed Verdict outlives the form's
            // World-frozen form's51.802493s end, without resetting Crime or cancelling stage2.
            let times: Vec<_> = full
                .iter()
                .filter(|hit| {
                    (period as u64 * 75_000_000 + 51_802_493
                        ..period as u64 * 75_000_000 + 54_000_000)
                        .contains(&hit.time_us)
                })
                .map(|hit| hit.time_us - period as u64 * 75_000_000)
                .collect();
            assert_eq!(times, [52_615_298, 53_165_886]);
        }
        super::assert_native_replay(&result);
    }
}

#[test]
fn source_blackbird_selects_transformed_plunge_skill_and_finisher_over_two_cycles() {
    let result = run("options stop=victory crit=random;
        blackbird char lvl=80/80 awakening=0 talent=8 start_energy=100;
        blackbird add weapon=fork_twinbirds refine=1;
        blackbird add stats ce%=1.1;
        target hp=100000000 def=0 resist%=0; active blackbird;
        repeat 2 {
            if !.blackbird.burst.ready {let assertion_failure=1/0;}
            blackbird burst;
            if !.blackbird.transformed.active || .blackbird.skill.ready || .blackbird.skill.cd || .blackbird.burst.cd {let assertion_failure=1/0;}
            blackbird plunge[airtime=600ms,height_bonus%=1/2];
            blackbird attack:5;
            if !.blackbird.skill.ready {let assertion_failure=1/0;}
            blackbird skill;
            if .blackbird.skill.ready {let assertion_failure=1/0;}
            blackbird attack:5;
            if !.blackbird.burst.ready {let assertion_failure=1/0;}
            blackbird burst;
            if .blackbird.transformed.active {let assertion_failure=1/0;}
            repeat 4 {blackbird attack:5;}
        }");
    assert!(
        result.report.success && result.report.execution_completed,
        "{:?}; {:?}; energy={}; inputs={:?}",
        result.diagnostic,
        result.report.halt_diagnostic,
        result.report.final_actor_states[0].energy,
        result
            .request
            .actions
            .iter()
            .map(|command| command.timestamp_us())
            .collect::<Vec<_>>()
    );
    for ability in [
        "GA_BlackBird_UltraSkill",
        "GA_BlackBird_Evolve_UltraSkill",
        "GA_BlackBird_Evolve_Skill",
    ] {
        assert_eq!(result.request.actions.iter().filter(|command| matches!(command,
            crate::simulation::GameActionCommand::InvokeAbility{ability_id,..} if ability_id == ability)).count(), 2, "{ability}");
    }
    let bursts: Vec<_> = result
        .request
        .actions
        .iter()
        .filter_map(|command| match command {
            crate::simulation::GameActionCommand::InvokeAbility {
                ability_id,
                timestamp_us,
                ..
            } if matches!(
                ability_id.as_str(),
                "GA_BlackBird_UltraSkill" | "GA_BlackBird_Evolve_UltraSkill"
            ) =>
            {
                Some(*timestamp_us)
            }
            _ => None,
        })
        .collect();
    let twinflight_grants: Vec<_> = result
        .report
        .trace
        .iter()
        .filter(|event| event.event_kind == "twinbirds_crit_damage")
        .map(|event| event.time_us)
        .collect();
    assert_eq!(twinflight_grants, bursts);
    let plunges: Vec<_> = result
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
                == "GE_Player_BlackBird_Evolve_AirAttack_Damage"
        })
        .collect();
    assert_eq!(plunges.len(), 2);
    for hit in plunges {
        assert_eq!(
            hit.time_us,
            result.request.actions[hit.command_index.unwrap()].timestamp_us() + 700_643
        );
    }
    assert_eq!(result.report.final_actor_states[0].spent_energy, 200);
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
                == "GE_Player_BlackBird_Evolve_UltraSkill_Damage")
            .count(),
        14
    );
    super::assert_native_replay(&result);
}

#[test]
fn source_shinku_crimson_refreshes_and_expires_across_two_continuing_cycles() {
    let result = run("options stop=victory crit=random;
        shinku char lvl=80/80 awakening=0 talent=1 start_energy=60;
        mint char lvl=80/80 awakening=0 talent=1;
        target hp=100000000 def=0 resist%=0; active shinku;
        if .shinku.surging_crimson.active || .shinku.mods.surging_crimson {let assertion_failure=1/0;}
        let burst_start=.time;
        shinku burst;
        if !.shinku.surging_crimson.active || .shinku.mods.surging_crimson!=burst_start+13-.time {let assertion_failure=1/0;}
        wait(.shinku.mods.surging_crimson-1);
        shinku attack;
        if .shinku.normal!=2 {let assertion_failure=1/0;}
        wait(.shinku.mods.surging_crimson-0.000001);
        if .shinku.mods.surging_crimson!=0.000001 {let assertion_failure=1/0;}
        wait(0.000001);
        if .shinku.surging_crimson.active || .shinku.mods.surging_crimson || .shinku.normal!=1 {let assertion_failure=1/0;}
        if .shinku.burst.cd!=7 {let assertion_failure=1/0;}
        repeat 4 {shinku attack:5;}
        if .shinku.energy!=60 {let assertion_failure=1/0;}
        shinku burst;
        if !.shinku.surging_crimson.active {let assertion_failure=1/0;}
        mint swap;
        if .shinku.onfield || .shinku.surging_crimson.active || .shinku.mods.surging_crimson {let assertion_failure=1/0;}");
    assert!(
        result.report.success && result.report.execution_completed,
        "{:?}; {:?}",
        result.diagnostic,
        result.report.halt_diagnostic
    );
    assert_eq!(result.report.final_actor_states[0].spent_energy, 120);
    super::assert_native_replay(&result);
}

#[test]
fn source_shinku_skill_to_normal_uses_the_montage_for_each_stance() {
    use crate::simulation::GameActionCommand::InvokeAbility;

    let expected = [[842_716, 299_995], [766_776, 383_513]];
    let result = run("options stop=victory crit=fixed;
            shinku char lvl=80/80 awakening=0 talent=1 start_energy=60;
            target hp=100000000 def=0 resist%=0 boss=true; active shinku;
            shinku skill, attack:2;
            shinku burst;
            while .shinku.surging_crimson.active && !.shinku.skill.ready { shinku attack; }
            if !.shinku.surging_crimson.active { let fail=1/0; }
            shinku skill, attack:2;");
    assert!(
        result.report.success && result.report.execution_completed,
        "{:?}",
        result.diagnostic
    );
    let offsets: Vec<_> = result
        .request
        .actions
        .windows(3)
        .filter_map(|pair| match pair {
            [
                InvokeAbility {
                    ability_id: from,
                    timestamp_us: start,
                    ..
                },
                InvokeAbility {
                    ability_id: next,
                    timestamp_us: pre,
                    ..
                },
                InvokeAbility {
                    ability_id: chained,
                    timestamp_us: second,
                    ..
                },
            ] if from == "GA_Shinku_Skill"
                && next == "GA_Shinku_Melee"
                && chained == "GA_Shinku_Melee" =>
            {
                Some([pre - start, second - pre])
            }
            _ => None,
        })
        .collect();
    assert_eq!(offsets, expected);
    super::assert_native_replay(&result);
}

#[test]
fn source_shinku_return_keeps_the_skill_normal_gate_only_in_the_same_stance() {
    for (setup, gate, recovery) in [
        ("", 900_000, 1_100_763),
        (
            "set shinku.res.menacing_gaze = 8; shinku burst;",
            983_251,
            1_100_024,
        ),
    ] {
        let result = run(&format!(
            "options stop=victory crit=fixed;
            shinku char lvl=80/80 awakening=0 talent=8 start_energy=60;
            mint char lvl=80/80 awakening=0 talent=8;
            target hp=100000000 def=0 resist%=0; active shinku;
            {setup} shinku skill; mint swap; wait(900ms); shinku attack;"
        ));
        assert!(result.report.execution_completed, "{:?}", result.diagnostic);
        let [.., skill, _, _, _, attack] = result.request.actions.as_slice() else {
            panic!("missing Skill or return");
        };
        assert_eq!(attack.timestamp_us() - skill.timestamp_us(), gate);
        assert!(matches!(
            attack,
            crate::simulation::GameActionCommand::InvokeAbility { recovery_us, .. }
                if *recovery_us == recovery
        ));
        super::assert_native_replay(&result);
    }
}

#[test]
fn source_shinku_judgment_direct_swap_waits_for_the_switch_fallback() {
    use crate::simulation::GameActionCommand;

    let result = run("options stop=victory crit=fixed;
        shinku char lvl=80/80 awakening=[] talent=1 start_energy=60;
        mint char lvl=80/80 awakening=[] talent=1;
        target hp=100000000 def=0 resist%=0; active shinku;
        set shinku.res.menacing_gaze = 8;
        shinku burst; shinku skill;
        wait(.shinku.mods.surging_crimson-4);
        shinku burst; mint swap;");
    assert!(result.report.execution_completed, "{:?}", result.diagnostic);
    let judgment = result
        .request
        .actions
        .iter()
        .find_map(|action| match action {
            GameActionCommand::InvokeAbility {
                timestamp_us,
                damage_effect_id,
                ..
            } if damage_effect_id == "GE_Player_Shinku_UltraSkillPre_Rage_Damage" => {
                Some(*timestamp_us)
            }
            _ => None,
        })
        .expect("Crimson Judgment admission");
    assert!(result.request.actions.iter().any(|action| matches!(
        action,
        GameActionCommand::SwitchActor { timestamp_us, target_actor_index: 1, .. }
            if *timestamp_us == judgment + 2_916_667
    )));
    super::assert_native_replay(&result);
}

#[test]
fn source_shinku_queries_preserve_rng_and_unknown_names_diagnose_at_the_source() {
    let prefix = "options stop=victory crit=random;
        shinku char lvl=80/80 awakening=0 talent=1 start_energy=60;
        target hp=100000000 def=0 resist%=0; active shinku;";
    let baseline = run(&format!("{prefix} shinku burst; shinku attack:5;"));
    let observed = run(&format!(
        "{prefix}
        if .shinku.mods.surging_crimson {{let assertion_failure=1/0;}}
        shinku burst;
        if !.shinku.surging_crimson.active {{let assertion_failure=1/0;}}
        shinku attack:5;"
    ));
    assert!(
        observed.report.execution_completed,
        "{:?}",
        observed.diagnostic
    );
    assert_eq!(observed.report.rng, baseline.report.rng);
    assert_eq!(
        serde_json::to_value(&observed.report.hit_receipts).unwrap(),
        serde_json::to_value(&baseline.report.hit_receipts).unwrap()
    );
    for (field, message) in [
        ("mods.crimson", "Unknown timed modifier"),
        ("crimson.active", "Unknown state"),
        ("res.surging_crimson", "Unknown resource"),
        ("resources.cycle", "Unsupported live field"),
    ] {
        let result = run(&format!("{prefix}\nwait(.shinku.{field});"));
        let diagnostic = result.diagnostic.unwrap();
        assert!(diagnostic.message.contains(message), "{diagnostic:?}");
        assert!(diagnostic.message.contains(&format!(".shinku.{field}")));
        assert_eq!(diagnostic.loc.line, 4);
        assert!(diagnostic.loc.length > 0);
        assert!(!result.report.execution_completed);
    }
}

#[test]
fn source_skia_gnaw_observes_actual_entry_and_clears_on_field_exit() {
    let result = run("options stop=victory crit=random;
        skia char lvl=80/80 awakening=0 talent=1;
        mint char lvl=80/80 awakening=0 talent=1;
        target hp=100000000 def=0 resist%=0; active skia;
        if .skia.gnaw.active || .skia.mods.gnaw {let assertion_failure=1/0;}
        for let i=0; i<2; i=i+1 {
            wait_until(i*16);
            skia skill;
            if !.skia.gnaw.active || .skia.mods.gnaw!=i*16+6.048984-.time {let assertion_failure=1/0;}
            mint swap;
            if .skia.gnaw.active || .skia.mods.gnaw || .skia.onfield {let assertion_failure=1/0;}
            wait(2);
            skia swap;
            if .skia.gnaw.active || .skia.mods.gnaw {let assertion_failure=1/0;}
        }");
    assert!(
        result.report.success && result.report.execution_completed,
        "{:?}; {:?}",
        result.diagnostic,
        result.report.halt_diagnostic
    );
    let entries = result
        .report
        .trace
        .iter()
        .filter(|event| event.event_kind == "skia_gnaw_enter")
        .map(|event| event.time_us)
        .collect::<Vec<_>>();
    assert_eq!(entries, vec![1_048_984, 17_048_984]);
    super::assert_native_replay(&result);
}

#[test]
fn source_zankou_kindling_is_generated_by_qualified_switch_and_spent_by_burst() {
    let result = run("options stop=victory crit=random;
        zankou char lvl=80/80 awakening=[2] talent=1 start_energy=120;
        zankou add stats ce%=1;
        mint char lvl=80/80 awakening=0 talent=1 start_cycle=100;
        target hp=100000000 def=0 resist%=0; active zankou;
        if .zankou.res.kindling || .zankou.hunt.active || .zankou.mods.scorch_enhancement
            || .zankou.scorch_enhancement.active {let assertion_failure=1/0;}
        mint swap; zankou attack:20; mint swap;
        if .zankou.res.kindling!=1 {let assertion_failure=1/0;}
        repeat 2 {
            wait(2); zankou burst;
            if .zankou.res.kindling {let assertion_failure=1/0;}
            zankou attack:20; mint swap;
            if .zankou.res.kindling!=1 {let assertion_failure=1/0;}
        }");
    assert!(
        result.report.success && result.report.execution_completed,
        "{:?}; {:?}",
        result.diagnostic,
        result.report.halt_diagnostic
    );
    assert_eq!(result.report.final_actor_states[0].spent_energy, 240);
    super::assert_native_replay(&result);
}

#[test]
fn source_mint_riposte_guard_reads_its_native_cooldown_reset_gate() {
    let result = run(
        "options stop=victory crit=random stamina_capacity=100 initial_stamina=100
        stamina_use_efficiency%=1 stamina_recovery_rate=20;
        mint char lvl=80/80 awakening=1 talent=1;
        target hp=100000000 def=0 resist%=0; active mint;
        if .mint.mods.riposte_guard || .mint.riposte_guard.active {let assertion_failure=1/0;}
        repeat 2 {
            mint skill;
            mint dash[critical=true]; mint attack;
            if !.mint.skill.ready || .mint.skill.cd || !.mint.riposte_guard.active || .mint.mods.riposte_guard<=0 {let assertion_failure=1/0;}
            wait(.mint.mods.riposte_guard);
            if .mint.riposte_guard.active || .mint.mods.riposte_guard {let assertion_failure=1/0;}
        }",
    );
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
            .filter(|event| event.event_kind == "mint_a1_skill_cooldown_reset")
            .count(),
        2
    );
    super::assert_native_replay(&result);
}

#[test]
fn source_skia_natural_gnaw_expiry_uses_the_actual_grant_deadline() {
    let result = run("options stop=victory crit=random;
        skia char lvl=80/80 awakening=0 talent=1;
        target hp=100000000 def=0 resist%=0; active skia;
        skia skill;
        wait_until(6.048983);
        if !.skia.gnaw.active || .skia.mods.gnaw!=0.000001 {let assertion_failure=1/0;}
        wait(0.000001);
        if .skia.gnaw.active || .skia.mods.gnaw {let assertion_failure=1/0;}");
    assert!(
        result.report.success && result.report.execution_completed,
        "{:?}; {:?}",
        result.diagnostic,
        result.report.halt_diagnostic
    );
    super::assert_native_replay(&result);
}

#[test]
fn source_owner_defeat_clears_shinku_and_skia_timed_states_immediately() {
    for (owner, start_param, state, action, check_at) in [
        (
            "shinku",
            "start_energy=60",
            "surging_crimson",
            "shinku burst;",
            13,
        ),
        ("skia", "start_energy=100", "gnaw", "skia skill;", 6),
    ] {
        let result = run(&format!(
            "options stop=victory crit=random;
            {owner} char lvl=80/80 awakening=0 talent=1 {start_param};
            mint char lvl=80/80 awakening=0 talent=1;
            target hp=100000000 def=0 resist%=0; active {owner};
            incoming {owner} at=4 damage=100000000;
            {action}
            if !.{owner}.{state}.active {{let assertion_failure=1/0;}}
            wait_until({check_at});
            if .{owner}.hp || .{owner}.{state}.active || .{owner}.mods.{state} {{let assertion_failure=1/0;}}"
        ));
        assert!(
            result.report.success && result.report.execution_completed,
            "{owner}: {:?}; {:?}",
            result.diagnostic,
            result.report.halt_diagnostic
        );
        super::assert_native_replay(&result);
    }
}

#[test]
fn source_zankou_scorch_kill_exposes_the_native_r6_interval_and_kindling() {
    let result = run("options stop=victory crit=random;
        zankou char lvl=80/80 awakening=6 talent=1;
        lacrimosa char lvl=80/80 awakening=0 talent=1;
        target hp=2000 def=0 resist%=0;
        target hp=100000000 def=0 resist%=0; active zankou;
        lacrimosa swap;
        wait_until(2);
        if .target.hp || !.zankou.scorch_enhancement.active || .zankou.res.kindling!=1 {let assertion_failure=1/0;}
        let end=.time+.zankou.mods.scorch_enhancement;
        if end!=61.920483 {let assertion_failure=1/0;}
        wait(end-.time-0.000001);
        if .zankou.mods.scorch_enhancement!=0.000001 {let assertion_failure=1/0;}
        wait(0.000001);
        if .zankou.scorch_enhancement.active || .zankou.mods.scorch_enhancement
            || .zankou.res.kindling!=1 {let assertion_failure=1/0;}");
    assert!(
        result.report.success && result.report.execution_completed,
        "{:?}; {:?}",
        result.diagnostic,
        result.report.halt_diagnostic
    );
    super::assert_native_replay(&result);
}

#[test]
fn source_zankou_missed_free_inferno_discards_uncaptured_kindling_at_expiry() {
    let result = run("options stop=victory crit=fixed;
        zankou char lvl=80/80 awakening=[2] talent=1 start_energy=120 start_kindling=1;
        target hp=100000000 def=0 resist%=0; active zankou;
        zankou skill; wait(4); zankou skill; zankou burst;
        if !.zankou.free_inferno.active || .zankou.res.kindling!=1 {let assertion_failure=1/0;}
        wait(.zankou.mods.free_inferno-0.000001);
        if .zankou.res.kindling!=1 {let assertion_failure=1/0;}
        wait(0.000001);
        if .zankou.free_inferno.active || .zankou.res.kindling {let assertion_failure=1/0;}");
    assert!(
        result.report.execution_completed,
        "{:?}; {:?}",
        result.diagnostic, result.report.halt_diagnostic
    );
    super::assert_native_replay(&result);
}

#[test]
fn source_zankou_r6_refreshes_on_a_second_scorched_target_defeat_without_extra_kindling() {
    let result=run("options stop=victory crit=fixed;
        zankou char lvl=80/80 awakening=6 talent=1;
        lacrimosa char lvl=80/80 awakening=0 talent=1;
        target hp=100000000 def=0 resist%=0;target hp=5000 def=0 resist%=0;target hp=20000 def=0 resist%=0;
        active zankou;lacrimosa swap;zankou skill;zankou attack;wait_until(6);
        let end=.time+.zankou.mods.scorch_enhancement;
        if end<=60.99 || end>66 || .zankou.res.kindling!=1 {let assertion_failure=1/0;}
        wait(end-.time-0.000001);
        if .zankou.mods.scorch_enhancement!=0.000001 {let assertion_failure=1/0;}
        wait(0.000001);
        if .zankou.scorch_enhancement.active || .zankou.res.kindling!=1 {let assertion_failure=1/0;}");
    assert!(
        result.report.execution_completed,
        "{:?}; {:?}",
        result.diagnostic, result.report.halt_diagnostic
    );
    let events = result
        .report
        .trace
        .iter()
        .filter(|e| e.event_kind == "zankou_r6_scorch_kill_enhancement")
        .collect::<Vec<_>>();
    assert_eq!(
        events.len(),
        2,
        "events={events:?}; targets={:?}",
        result.report.final_target_states
    );
    assert!(events[1].time_us > events[0].time_us);
    assert!(
        events
            .iter()
            .all(|e| e.data.as_ref().unwrap().duration_us == Some(60_000_000))
    );
    super::assert_native_replay(&result);
}

#[test]
fn shinku_tidal_assault_checks_stance_at_each_contact() {
    let source = "options stop=victory crit=fixed;
        shinku char lvl=80/80 awakening=[] talent=1 start_energy=60;
        target hp=100000000 def=0 resist%=0; active shinku;
        shinku burst; wait(.shinku.mods.surging_crimson-REMAINING); shinku attack;";
    let damages = |remaining: &str| {
        let result = run(&source.replace("REMAINING", remaining));
        super::support::assert_completed_source(&result);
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
                    .starts_with("GE_Player_Shinku_Melee1")
            })
            .map(|hit| hit.non_crit_damage)
            .collect::<Vec<_>>()
    };
    let active = damages("0.3");
    let expires = damages("0.2");
    assert_eq!(active.len(), 2);
    assert_eq!(expires.len(), 2);
    assert_eq!(active[0], expires[0]);
    assert_ne!(active[1], expires[1]);
}
