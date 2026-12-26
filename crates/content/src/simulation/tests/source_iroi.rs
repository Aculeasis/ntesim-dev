mod regression;

use crate::simulation::{GameActionCommand, GameCausalTrigger, PreparedSourceScenario};

use crate::simulation::tests::support::run_exported_value as run;

use crate::simulation::tests::support::assert_completed_source as completed;

fn source(actions: &str) -> String {
    format!(
        "options stop=victory crit=fixed seed=42 stamina_capacity=200 initial_stamina=200
        stamina_use_efficiency%=1 stamina_recovery_rate=0;
        iroi char lvl=80/80 awakening=0 talent=8 start_energy=0;
        target hp=100000000 def=1080 resist%=0;
        active iroi; {actions}"
    )
}

#[test]
fn source_iroi_voluntary_regression_held_skill_spends_cooldown_and_switch_lock() {
    let text = "options stop=victory crit=fixed;
        iroi char lvl=80/80 awakening=0 talent=8 start_energy=0 start_cycle=100;
        zero char lvl=80/80 awakening=0 talent=8 start_energy=0;
        adler char lvl=80/80 awakening=0 talent=8 start_energy=0;
        target hp=100000000 def=1080 resist%=0;
        active iroi;
        iroi skill[hold=400ms]; wait(1); zero swap;";
    let result = run(text);
    completed(&result);

    // Verify tap skill packets were not delivered
    let receipts = &result.report.hit_receipts;
    assert!(!receipts.iter().any(|h| {
        result
            .report
            .hit_metadata(h)
            .unwrap()
            .packet
            .damage_effect_id
            == "GE_Player_Oneiroi_Skill_Damage"
            || result
                .report
                .hit_metadata(h)
                .unwrap()
                .packet
                .damage_effect_id
                == "GE_Player_Oneiroi_Skill_Gun_Damage"
            || result
                .report
                .hit_metadata(h)
                .unwrap()
                .packet
                .damage_effect_id
                == "GE_Player_Oneiroi_Skill_Syringe_Damage"
            || result
                .report
                .hit_metadata(h)
                .unwrap()
                .packet
                .damage_effect_id
                == "GE_Player_Oneiroi_Skill_Trumpet_Damage"
    }));

    // Verify early switch before 600ms is rejected
    let mut req_switch_early = result.request.clone();
    req_switch_early.input_time_contexts.clear();
    req_switch_early.actions.truncate(1);
    req_switch_early
        .actions
        .push(crate::simulation::GameActionCommand::SwitchActor {
            timestamp_us: 500_000,
            target_actor_index: 1,
            cooldown_us: 1_000_000,
        });
    let failed =
        crate::simulation::run_game_scenario(&req_switch_early, &Default::default()).unwrap();
    assert_eq!(failed["execution_completed"], false);

    // Verify skill before 12s cooldown is rejected
    let early_skill = text.replace("zero swap;", "iroi skill;");
    let early_skill_res =
        PreparedSourceScenario::new(&early_skill, Default::default(), &Default::default())
            .unwrap()
            .run(42)
            .unwrap();
    assert!(!early_skill_res.report.execution_completed);
}

#[test]
fn source_iroi_daydream_stage3_spends_moon_and_delivers_branch_damage() {
    let script = source("iroi attack[hold=2s]; wait(3);");
    let script = script.replace("start_energy=0;", "start_energy=0 start_moon=50;");
    let result = run(&script);
    completed(&result);

    let receipts = &result.report.hit_receipts;
    assert!(receipts.iter().any(|h| {
        result
            .report
            .hit_metadata(h)
            .unwrap()
            .packet
            .damage_effect_id
            == "GE_Player_Oneiroi_Branch3_Damage"
    }));
}

#[test]
fn source_iroi_daydream_falls_back_to_normal1_when_moon_insufficient() {
    let script = source("iroi attack[hold=1s]; wait(2);");
    let script = script.replace("start_energy=0;", "start_energy=0 start_moon=10;");
    let result = run(&script);
    completed(&result);

    let receipts = &result.report.hit_receipts;
    assert!(receipts.iter().any(|h| {
        result
            .report
            .hit_metadata(h)
            .unwrap()
            .packet
            .damage_effect_id
            == "GE_Player_Oneiroi_Melee1_Damage"
    }));
    assert!(!receipts.iter().any(|h| {
        result
            .report
            .hit_metadata(h)
            .unwrap()
            .packet
            .damage_effect_id
            .contains("Branch")
    }));
}

#[test]
fn source_iroi_daydream_and_fallback_carry_the_late_skill_gun_pause() {
    // At 1,749,905 the Gun slowdown has 48,922 µs left at 10% speed.
    let lost = 44_030;
    for (moon, input, first, recovery) in [
        (0, "attack", 316_667, 476_652 + 29_700),
        (0, "attack[hold=500ms]", 316_667, 476_652 + 29_700),
        (
            30,
            "attack[hold=2.2s]",
            2_376_751 + 250_000,
            2_799_293 + 3 * 29_700,
        ),
    ] {
        let script = source(&format!("iroi skill; delay(300ms); iroi {input}, attack;")).replace(
            "start_energy=0;",
            &format!("start_energy=0 start_moon={moon};"),
        );
        let result = run(&script);
        completed(&result);
        let actions = &result.request.actions;
        let press = actions[1].timestamp_us();
        assert_eq!(press, 1_749_905);
        let hit = result
            .report
            .hit_receipts
            .iter()
            .find(|hit| hit.command_index == Some(1))
            .unwrap();
        assert_eq!(hit.time_us - press, first + lost, "{input}");
        assert_eq!(
            actions[2].timestamp_us() - press,
            recovery + lost,
            "{input}"
        );
    }
}

#[test]
fn source_iroi_lucid_dream_stops_at_release_after_contact_pauses() {
    // Five hits delay the sixth launch from 1,498,395 to 1,646,895 µs.
    for (hold, count, last) in [
        ("1.5s", 5, 1_453_249),
        ("1646895us", 6, 1_646_895),
        ("8s", 35, 7_342_974),
    ] {
        let script = source(&format!(
            "iroi attack:4; iroi attack[hold={hold}]; iroi skill;"
        ))
        .replace("start_energy=0;", "start_energy=0 start_moon=30;");
        let result = run(&script);
        completed(&result);
        let actions = &result.request.actions;
        let press = actions[4].timestamp_us();
        let shots = result
            .report
            .hit_receipts
            .iter()
            .filter(|h| {
                result
                    .report
                    .hit_metadata(h)
                    .unwrap()
                    .packet
                    .damage_effect_id
                    == "GE_Player_Oneiroi_Branch5_Damage"
            })
            .collect::<Vec<_>>();
        assert_eq!(shots.len(), count, "{hold}");
        assert_eq!(shots[count - 1].time_us - press, last);
        assert_eq!(
            actions[5].timestamp_us() - press,
            7_104_511 + count as u64 * 29_700
        );
    }
}

#[test]
fn source_iroi_dash_critical_riposte_and_jump_plunge() {
    let script = source(
        "iroi dash[critical=true]; wait(0.4); iroi attack; wait(0);
        iroi jump; iroi plunge[airtime=500ms,height_bonus%=1/2]; iroi jump;
        wait(2);",
    );
    let result = run(&script);
    completed(&result);

    let receipts = &result.report.hit_receipts;
    let riposte = receipts
        .iter()
        .find(|h| {
            result
                .report
                .hit_metadata(h)
                .unwrap()
                .packet
                .damage_effect_id
                == "GE_Player_Oneiroi_PerfectEvadeAttack_Damage"
        })
        .unwrap();
    let plunge = receipts
        .iter()
        .find(|h| {
            result
                .report
                .hit_metadata(h)
                .unwrap()
                .packet
                .damage_effect_id
                == "GE_Player_Oneiroi_AirAttack_Damage"
        })
        .unwrap();
    let actions = &result.request.actions;
    let riposte_start = actions[riposte.command_index.unwrap()].timestamp_us();
    let plunge_start = actions[plunge.command_index.unwrap()].timestamp_us();
    let last_jump = result
        .report
        .trace
        .iter()
        .rev()
        .find(|event| event.event_kind == "jump")
        .unwrap();
    assert_eq!(riposte.time_us, riposte_start + 301_596);
    assert_eq!(plunge.time_us, plunge_start + 617_335);
    assert_eq!(last_jump.time_us, plunge_start + 633_479);
}

#[test]
fn source_iroi_riposte_skill_and_jump_cancel_unissued_impact() {
    for input in ["skill[after=0ms]", "jump"] {
        let result = run(&source(&format!(
            "iroi dash[critical=true]; wait(0.4); iroi attack, {input}; wait(2);"
        )));
        completed(&result);
        let inputs = result
            .request
            .actions
            .iter()
            .filter(|command| !matches!(command, GameActionCommand::Wait { .. }))
            .collect::<Vec<_>>();
        assert_eq!(inputs[1].timestamp_us(), inputs[2].timestamp_us());
        assert!(!result.report.hit_receipts.iter().any(|hit| {
            result
                .report
                .hit_metadata(hit)
                .unwrap()
                .packet
                .damage_effect_id
                == "GE_Player_Oneiroi_PerfectEvadeAttack_Damage"
        }));
    }
}

#[test]
fn source_iroi_qualified_sheep_support_on_switch_to_regressed_ally() {
    let script = "options stop=victory crit=fixed;
        iroi char lvl=80/80 awakening=0 talent=8 start_energy=0 start_cycle=100;
        zero char lvl=80/80 awakening=0 talent=8 start_energy=0;
        daffodil char lvl=80/80 awakening=0 talent=8 start_energy=0;
        target hp=100000000 def=1080 resist%=0;
        active iroi;
        iroi skill[hold=400ms]; wait(1);
        if !.zero.support.ready {let fail=1/0;}
        let used=.time;
        zero swap;
        set iroi.res.cycle = 100;
        wait_until(used+0.999999);
        if .zero.support.ready {let fail=1/0;}
        wait(0.000001);
        set iroi.res.cycle = 99;
        if .zero.support.ready {let fail=1/0;}
        set iroi.res.cycle = 100;
        if !.zero.support.ready {let fail=1/0;}
        zero swap;
        set iroi.res.cycle = 100;
        if .zero.support.ready || !.daffodil.support.ready {let fail=1/0;}
        let second=.time;
        daffodil swap;
        set iroi.res.cycle = 100;
        wait_until(second+5.999999);
        if !.zero.support.ready || .daffodil.support.ready {let fail=1/0;}
        wait(0.000001);
        if !.daffodil.support.ready {let fail=1/0;}
        daffodil swap;";
    let result = run(script);
    completed(&result);

    let value = serde_json::to_value(&result.report).unwrap();
    // 100 Cycle deducted on Iroi
    assert_eq!(value["final_actor_states"][0]["cycle"]["current"], 0);
    // Active actor remains Iroi because sheep support keeps Iroi active
    assert_eq!(value["final_buff_state"]["active_actor_index"], 0);
    // Sheep support reaction hit delivered
    let receipts = &result.report.hit_receipts;
    assert!(receipts.iter().any(|h| {
        result
            .report
            .hit_metadata(h)
            .unwrap()
            .packet
            .damage_effect_id
            .contains("Guang")
            || result
                .report
                .hit_metadata(h)
                .unwrap()
                .packet
                .damage_effect_id
                .contains("Zhou")
            || result
                .report
                .hit_metadata(h)
                .unwrap()
                .packet
                .damage_effect_id
                .contains("AI")
            || result
                .report
                .hit_metadata(h)
                .unwrap()
                .packet
                .damage_effect_id
                .contains("Sheep")
    }));
}

#[test]
fn source_iroi_sheep_support_cannot_deliver_an_entry_parry() {
    // An explicit fill makes the unchanged Cycle ledger visible even on rejection.
    let script = "options stop=victory crit=fixed;
        iroi char lvl=80/80 awakening=0 talent=8 start_energy=100 start_moon=100;
        daffodil char lvl=80/80 awakening=0 talent=8 start_energy=0;
        target hp=100000000 def=1080 resist%=0; active iroi;
        set iroi.res.cycle = 100; iroi skill[hold=0.4]; wait(1); daffodil swap[parry=true];";
    let rejected = run(script);
    super::source_parry::assert_rejected_entry(&rejected);
    let control = run(&script.replace("[parry=true]", ""));
    completed(&control);
    for (report, spent) in [(&rejected.report, 0), (&control.report, 100)] {
        assert_eq!(report.final_buff_state.active_actor_index, 0);
        let cycle = report.final_actor_states[0].cycle.as_ref().unwrap();
        assert_eq!((cycle.spent, cycle.current), (spent, 100 - spent));
        assert!(report.parry_receipts.is_empty());
        assert!(
            report
                .trace
                .iter()
                .all(|event| event.event_kind != "actor_parry")
        );
    }
    let support = control
        .report
        .trace
        .iter()
        .find(|event| event.event_kind == "iroi_sheep_support")
        .unwrap();
    assert_eq!(support.time_us, 1_250_875);
    assert_eq!(rejected.report.absolute_elapsed_us, support.time_us);
    assert!(rejected.report.hit_receipts.is_empty());
    assert!(
        rejected
            .report
            .trace
            .iter()
            .all(|event| event.event_kind != "iroi_sheep_support")
    );

    let short = run(&script.replace("= 100", "= 99"));
    assert!(
        short
            .diagnostic
            .unwrap()
            .message
            .contains("INSUFFICIENT_CYCLE")
    );
}

#[test]
fn source_iroi_ivory_revival_on_switch_in_ivory_dream() {
    let script = "options stop=victory crit=fixed;
        iroi char lvl=80/80 awakening=0 talent=8 start_energy=100 start_moon=100;
        zero char lvl=80/80 awakening=0 talent=8 start_energy=0;
        target hp=100000000 def=1080 resist%=0;
        active iroi;
        iroi skill[hold=400ms]; wait(1); iroi burst;
        wait_until(17.6);
        set iroi.res.cycle = 100;
        repeat 2 { if !.zero.support.ready {let fail=1/0;} }
        zero swap; wait(12);";
    let result = run(script);
    completed(&result);

    let revival = result
        .report
        .trace
        .iter()
        .find(|event| event.event_kind == "switch_actor" && event.active_actor == 1)
        .unwrap();

    let (burst_index, _) = result
        .request
        .actions
        .iter()
        .enumerate()
        .find(|(_, action)| {
            matches!(action, GameActionCommand::InvokeAbility { ability_id, .. }
                if ability_id == "GA_Oneiroi_UltraSkill")
        })
        .unwrap();
    let (end_index, end) = result
        .report
        .autonomous_events
        .iter()
        .enumerate()
        .find(|(_, event)| {
            event.ability_id == "GA_Oneiroi_UltraSkill"
                && event.time_us > revival.time_us
                && event.trigger
                    == (GameCausalTrigger::Action {
                        command_index: burst_index,
                    })
        })
        .unwrap();
    let first_post_dream_hit = result
        .report
        .hit_receipts
        .iter()
        .find(|hit| {
            hit.time_us >= end.time_us
                && result
                    .report
                    .hit_metadata(hit)
                    .unwrap()
                    .packet
                    .damage_effect_id
                    .contains("GunAI")
        })
        .unwrap();
    // The old timer would reach the restored ally before this new 1.5-second cooldown.
    assert_eq!(
        result
            .report
            .hit_metadata(first_post_dream_hit)
            .unwrap()
            .packet
            .damage_effect_id,
        "GE_Player_Oneiroi_GunAI_Skill1_Damage"
    );
    assert_eq!(first_post_dream_hit.time_us, end.time_us + 1_500_000);
    let lamb =
        &result.report.autonomous_events[first_post_dream_hit.autonomous_event_index.unwrap()];
    assert_eq!(
        lamb.trigger,
        GameCausalTrigger::OwnerDeadline {
            autonomous_event_index: end_index,
        }
    );
}

#[test]
fn source_iroi_regression_lamb_ai_and_qte_use_skill_talent_and_single_moon() {
    // At talent=8, GunAI_Skill1 coefficient is 0.951 (not 1.0) and grants 3 Moon once per shot.
    // Sheep Support QTE Guang/Zhou coefficient is 3.428 (not 1.0) and grants 5 Moon once.
    let script = "options stop=victory crit=fixed seed=42;
        iroi char lvl=80/80 awakening=0 talent=8 start_energy=0 start_cycle=100;
        zero char lvl=80/80 awakening=0 talent=8 start_energy=0;
        target hp=100000000 def=0 resist%=0;
        target hp=100000000 def=0 resist%=0;
        active iroi;
        iroi skill[hold=400ms]; wait(1); zero swap; wait(0.8);
        if .iroi.res.moon!=8 {let assertion_failure=1/0;}";
    let result = run(script);
    completed(&result);

    let gun1: Vec<_> = result
        .report
        .hit_receipts
        .iter()
        .filter(|h| {
            result
                .report
                .hit_metadata(h)
                .unwrap()
                .packet
                .damage_effect_id
                == "GE_Player_Oneiroi_GunAI_Skill1_Damage"
        })
        .collect();
    assert_eq!(gun1.len(), 2); // 1 shot across 2 living dummies
    assert_eq!(
        gun1[0].scaling_rate,
        ntesim_core::formula::Ratio {
            numerator: 951,
            denominator: 1000
        }
    );
    assert!(gun1[0].autonomous_event_index.is_some());
    assert!(gun1[0].command_index.is_none());

    let qte: Vec<_> = result
        .report
        .hit_receipts
        .iter()
        .filter(|h| {
            result
                .report
                .hit_metadata(h)
                .unwrap()
                .packet
                .damage_effect_id
                .contains("AI_QTE_Guang_Damage")
                || result
                    .report
                    .hit_metadata(h)
                    .unwrap()
                    .packet
                    .damage_effect_id
                    .contains("AI_QTE_Zhou_Damage")
        })
        .collect();
    assert_eq!(qte.len(), 2); // 1 sheep QTE across 2 living dummies
    for hit in gun1.iter().chain(&qte) {
        let packet = &result.report.metadata_catalog[hit.metadata_id].packet;
        assert!(packet.semantic_tags.contains("State.Damage.Summon"));
        let Some(crate::simulation::metadata::NormalizedMetadataProvenance::Native { evidence_id }) =
            packet.semantic_provenance
        else {
            panic!("a lamb summon tag needs native asset evidence");
        };
        let evidence = &result.report.evidence_catalog[evidence_id];
        assert_eq!(
            evidence.row,
            result
                .report
                .hit_metadata(hit)
                .unwrap()
                .packet
                .damage_effect_id
        );
        assert!(
            evidence
                .pointer
                .ends_with("/InheritableAssetTags/CombinedTags/1")
        );
    }
    assert_eq!(
        qte[0].scaling_rate,
        ntesim_core::formula::Ratio {
            numerator: 857,
            denominator: 250
        } // 3.428
    );
}
