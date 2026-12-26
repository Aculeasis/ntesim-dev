use crate::simulation::tests::support::run_source as run;

#[test]
fn source_skia_to_baicang_uses_actual_control_and_continuing_native_entry_state() {
    let result = run("options stop=victory crit=random;
        skia char lvl=80/80 awakening=0 talent=1;
        baicang char lvl=80/80 awakening=0 talent=1 start_hp=1000;
        target hp=100000000 def=0 resist%=0;
        target hp=100000000 def=0 resist%=0; active skia;
        for let i=0; i<2; i=i+1 {
            wait_until(i*33);
            skia skill;
            if !.skia.gnaw.active || .baicang.support.ready || .baicang.res.words {let assertion_failure=1/0;}
            baicang swap;
            if .skia.gnaw.active || !.baicang.onfield || .baicang.res.words {let assertion_failure=1/0;}
            wait(1);
            if .baicang.res.words!=1 || .baicang.normal!=1 {let assertion_failure=1/0;}
        }");
    assert!(
        result.report.success && result.report.execution_completed,
        "{:?}; {:?}",
        result.diagnostic,
        result.report.halt_diagnostic
    );
    let pulses = result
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
                == "GE_Player_Cang_Skia_Damage"
        })
        .collect::<Vec<_>>();
    assert_eq!(pulses.len(), 12);
    assert_eq!(
        pulses
            .iter()
            .take(6)
            .map(|hit| hit.time_us)
            .collect::<Vec<_>>(),
        vec![
            1_913_903, 1_913_903, 1_993_903, 1_993_903, 2_073_903, 2_073_903
        ]
    );
    // Below half MaxHP the native Word cost is1.5% current HP, once per entry
    // independent of the six AoE receipts:1000-15=985, then985-round(14.775)=970.
    assert!(result.request.actors[1].initial_hp_max >= 2000);
    assert_eq!(result.report.final_actor_states[1].hp, 970);
    super::assert_native_replay(&result);
}

#[test]
fn source_baicang_implicit_entry_selects_the_same_native_three_pulses() {
    let prefix = "options stop=victory crit=random;
        skia char lvl=80/80 awakening=0 talent=1;
        baicang char lvl=80/80 awakening=0 talent=1;
        target hp=100000000 def=0 resist%=0; active skia;
        skia skill; wait(0);";
    let implicit = run(&format!("{prefix} baicang attack;"));
    let explicit = run(&format!("{prefix} baicang swap; baicang attack;"));
    assert!(
        implicit.report.execution_completed,
        "{:?}",
        implicit.diagnostic
    );
    assert!(
        explicit.report.execution_completed,
        "{:?}",
        explicit.diagnostic
    );
    super::assert_same_combat(&implicit.report, &explicit.report);
    assert_eq!(
        implicit
            .report
            .hit_receipts
            .iter()
            .filter(|hit| implicit
                .report
                .hit_metadata(hit)
                .unwrap()
                .packet
                .damage_effect_id
                == "GE_Player_Cang_Skia_Damage")
            .count(),
        3
    );
    super::assert_native_replay(&implicit);
}

#[test]
fn source_off_field_baicang_assists_low_hp_fadia_before_any_cast() {
    let result = run("options stop=victory crit=fixed;
        baicang char lvl=80/80 awakening=0 talent=1;
        fadia char lvl=80/80 awakening=0 talent=1 start_hp=1000;
        target hp=1000000 def=0 resist%=0; active fadia;
        wait(2);");
    assert!(result.report.execution_completed, "{:?}", result.diagnostic);
    assert_eq!(
        result
            .report
            .hit_metadata(&result.report.hit_receipts[0])
            .unwrap()
            .packet
            .damage_effect_id,
        "GE_Player_Cang_Fadia_Damage"
    );
    assert_eq!(result.report.hit_receipts[0].time_us, 633_912);
    assert!(result.report.final_actor_states[1].hp > 1000);
    super::assert_native_replay(&result);
}

#[test]
fn linko_baicang_word_refreshes_only_the_synced_strike_target() {
    for (burning, aim, expected) in [(0, 1, None), (1, 1, Some(1)), (1, 0, None)] {
        let result = super::support::run_completed_source(&format!(
            r#"options strict=false duration=45 swap_delay=200ms;
               baicang char lvl=80/80 awakening=[1] talent=8;
               daffodil char lvl=80/80 awakening=[1] talent=8;
               linko char lvl=80/80 awakening=[] talent=8;
               target lvl=80 hp=1000000000 resist%=0.2 boss=true;
               target lvl=80 hp=1000000000 resist%=0.2 boss=true;
               active baicang;
               while .baicang.res.cycle < 100 {{ baicang attack[target=t{burning}]; }}
               daffodil swap[target=t{burning}]; daffodil attack:4;
               linko skill[target=t{aim},sync="baicang"];
               wait(.duration);"#
        ));
        let report = &result.report;
        let refreshes: Vec<_> = report
            .trace
            .iter()
            .filter(|event| event.event_kind == "baicang_scorch_refresh")
            .map(|event| event.data.as_ref().unwrap().target_index.unwrap())
            .collect();
        assert_eq!(refreshes, expected.as_slice());
        let ticks = report.hit_receipts.iter().filter(|hit| {
            report.hit_metadata(hit).unwrap().packet.damage_effect_id == "ntesim.reaction.scorch"
        });
        assert_eq!(ticks.count(), if burning == aim { 20 } else { 15 });
        super::assert_native_replay(&result);
    }
}

#[test]
fn source_baicang_support_word_refreshes_existing_scorch() {
    let result = run("options stop=victory crit=fixed;
        lacrimosa char lvl=80/80 awakening=0 talent=1 start_cycle=100;
        baicang char lvl=80/80 awakening=0 talent=1;
        target hp=1000000 def=0 resist%=0; active lacrimosa;
        baicang swap; wait_until(18);");
    assert!(result.report.execution_completed, "{:?}", result.diagnostic);
    assert_eq!(result.report.reaction_counts.get("Scorch"), Some(&2));
    let traces = &result.report.trace;
    assert_eq!(
        traces
            .iter()
            .filter(|event| event.event_kind == "baicang_scorch_refresh")
            .count(),
        1
    );
    assert!(result.report.hit_receipts.iter().any(|hit| {
        result
            .report
            .hit_metadata(hit)
            .unwrap()
            .packet
            .damage_effect_id
            == "ntesim.reaction.scorch"
            && hit.time_us > 15_000_000
    }));
    super::assert_native_replay(&result);
}

#[test]
fn source_baicang_support_direct_swap_uses_its_own_projected_lock() {
    let result = run("options duration=4 crit=fixed;
        lacrimosa char lvl=80/80 awakening=0 talent=1 start_cycle=100;
        baicang char lvl=80/80 awakening=0 talent=1;
        target hp=1000000 def=0 resist%=0; active lacrimosa;
        baicang swap; lacrimosa swap; wait_until(4);");
    assert!(result.report.execution_completed, "{:?}", result.diagnostic);
    assert_eq!(result.occurrences[1].started_us, 1_399_169);
    super::assert_native_replay(&result);
}

#[test]
fn source_baicang_ally_execute_credits_its_owner_and_links_the_triggering_hit() {
    let result = run("options stop=victory crit=fixed;
        baicang char lvl=80/80 awakening=6 talent=1 start_energy=120;
        mint char lvl=80/80 awakening=0 talent=1;
        target hp=103968 max_hp=1000000 def=0 resist%=0 boss=false;
        active baicang; baicang burst; mint swap; mint attack;");
    let report = &result.report;
    let trigger = &report.hit_receipts[1];
    let finish = &report.hit_receipts[2];
    assert_eq!(trigger.actor_index, 1);
    assert_eq!(finish.actor_index, 0);
    assert_eq!(finish.time_us, trigger.time_us);
    assert_eq!(finish.applied_hp_loss, 99_999);
    assert_eq!(finish.command_index, None);
    let event = &report.autonomous_events[finish.autonomous_event_index.unwrap()];
    assert_eq!((event.actor_index, event.active_actor_index), (0, 1));
    assert_eq!(
        event.trigger,
        crate::simulation::GameCausalTrigger::SettledHit { hit_index: 1 }
    );
    super::assert_native_replay(&result);
}

#[test]
fn source_baicang_burst_enables_execute_and_fatal_hit_interception() {
    let result = run("options stop=victory crit=fixed;
        baicang char lvl=80/80 awakening=0 talent=1 start_hp=1000 start_energy=120;
        target hp=10000 max_hp=100000 def=0 resist%=0;
        target hp=1000000 def=0 resist%=0;
        incoming baicang at=3 damage=1200;
        incoming baicang at=4 damage=500;
        active baicang; baicang burst; wait_until(8);");
    assert!(result.report.execution_completed, "{:?}", result.diagnostic);
    assert!(result.report.hit_receipts.iter().any(|hit| {
        result
            .report
            .hit_metadata(hit)
            .unwrap()
            .packet
            .damage_effect_id
            == "ntesim.baicang.execute"
            && hit.target_index == 0
    }));
    assert_eq!(result.report.incoming_damage_receipts[0].hp_after, 1);
    assert_eq!(result.report.incoming_damage_receipts[1].actual_hp_loss, 1);
    assert_eq!(result.report.incoming_damage_receipts[1].hp_after, 0);
    super::assert_native_replay(&result);
}

#[test]
fn shortened_baicang_domain_includes_a_due_tick_and_starts_debt_after_expiry() {
    for (incoming_us, action, ticks, first_debt) in [
        (999_999, "", 1, 7_854_958),
        (1_000_000, "", 2, 7_854_959),
        (1_000_001, "", 2, 7_854_960),
        (11_999_999, "", 6, 15_854_959),
        // The shortened field expires during Hotori's active stop.
        // World resumes at 19.183333 s. One World second later the debt is due.
        (1_000_000, "hotori burst;", 1, 20_183_333),
    ] {
        let result = run(&format!(
            "options stop=victory crit=fixed;
            baicang char lvl=80/80 awakening=0 talent=8 start_hp=1000 start_energy=120;
            hotori char lvl=80/80 awakening=0 talent=1 start_energy=120;
            target hp=100000000 def=0 resist%=0;
            incoming baicang at={incoming_us}us damage=2000;
            active baicang; baicang burst; hotori swap; wait_until(5); {action} wait(24);"
        ));
        let report = &result.report;
        assert!(report.execution_completed, "{:?}", result.diagnostic);
        assert_eq!(report.incoming_damage_receipts[0].hp_after, 1);
        let intercept = report
            .trace
            .iter()
            .find(|event| event.event_kind == "baicang_fatal_hit_intercepted")
            .unwrap();
        assert_eq!(
            intercept.data.as_ref().unwrap().duration_us,
            Some((12_000_000 - incoming_us).min(3_000_000))
        );
        assert_eq!(
            report
                .hit_receipts
                .iter()
                .filter(
                    |hit| report.hit_metadata(hit).unwrap().packet.damage_effect_id
                        == "GE_Player_Cang_UltraSkill_Damage"
                )
                .count(),
            ticks,
            "{incoming_us}: {action}"
        );
        let defeat = report
            .trace
            .iter()
            .find(|event| {
                event.data.as_ref().and_then(|data| data.reason.as_deref())
                    == Some("fatal_debt_installment")
            })
            .unwrap();
        assert_eq!(defeat.time_us, first_debt);
        super::assert_native_replay(&result);
    }
}
