use crate::simulation::SourceOccurrenceKind;

fn source(actions: &str) -> String {
    format!(
        "options stop=victory crit=random seed=42 stamina_capacity=60 initial_stamina=60
        stamina_use_efficiency%=1 stamina_recovery_rate=0;
        daffodil char lvl=80/80 awakening=0 talent=8,8,8 qte=8 start_energy=0;
        target hp=100000000 def=1080 resist%=0;
        target hp=100000000 def=1080 resist%=0; active daffodil; {actions}"
    )
}

use crate::simulation::tests::support::run_exported_source as run;

use crate::simulation::tests::support::assert_completed_source as completed;

#[test]
fn redirect_swap_keeps_daffodil_skill_off_field_until_actual_interruption() {
    let rotation = "daffodil skill; lacrimosa swap; delay(900ms); daffodil swap; wait(2s);";
    let script = source(rotation).replacen(
        "target hp=",
        "lacrimosa char lvl=80/80 awakening=0 talent=1,1,1 qte=1; target hp=",
        1,
    );
    let result = run(&script);
    completed(&result);
    assert_eq!(result.occurrences[1].started_us, 0);
    let trace = &result.report.trace;
    assert!(
        trace.iter().any(|e| e.event_kind == "switch_actor"
            && e.time_us == 900_000
            && e.to_actor == Some(0))
    );
    let casts: Vec<_> = result
        .report
        .hit_receipts
        .iter()
        .filter(|hit| hit.command_index == Some(0) && hit.target_index == 0)
        .map(|hit| (hit.time_us, hit.actor_index))
        .collect();
    assert_eq!(
        casts,
        [
            196_675, 331_903, 670_029, 749_890, 832_625, 916_519, 1_000_193, 1_105_589
        ]
        .map(|time| (time, 0))
    );

    let stopped = run(&script.replacen(
        "active daffodil;",
        "interrupt daffodil at=400ms; active daffodil;",
        1,
    ));
    completed(&stopped);
    let interrupt = &stopped.report.interrupt_receipts[0];
    assert_eq!(interrupt.interrupted_command_index, Some(0));
    assert_eq!(interrupt.skill_cooldown_before_us, Some(16_182_290));
    assert_eq!(
        interrupt.skill_cooldown_after_us,
        interrupt.skill_cooldown_before_us
    );
    assert_eq!(
        stopped
            .report
            .hit_receipts
            .iter()
            .filter(|hit| hit.command_index == Some(0))
            .count(),
        4
    );
}

#[test]
fn returning_during_resonance_keeps_the_same_skill_open_for_another_switch() {
    let result = run("options stop=victory crit=fixed;
        daffodil char lvl=80/80 awakening=0 talent=8,8,8 qte=8;
        lacrimosa char lvl=80/80 awakening=0 talent=8,8,8 qte=8;
        zero char lvl=80/80 awakening=0 talent=8,8,8 qte=8;
        target hp=1000000000 def=0 resist%=0; active daffodil;
        daffodil skill; delay(50ms); lacrimosa swap; delay(900ms);
        daffodil swap; zero swap; wait(2s);");
    completed(&result);
    let switches = result
        .report
        .trace
        .iter()
        .filter(|event| event.event_kind == "switch_actor")
        .map(|event| (event.time_us, event.to_actor.unwrap()))
        .collect::<Vec<_>>();
    assert_eq!(switches, [(50_000, 1), (950_000, 0), (950_000, 2)]);
    let remaining = result
        .report
        .hit_receipts
        .iter()
        .filter(|hit| hit.command_index == Some(0) && hit.time_us > 950_000)
        .map(|hit| hit.time_us)
        .collect::<Vec<_>>();
    assert_eq!(remaining, [1_000_193, 1_105_589]);
    super::assert_native_replay(&result);
}

#[test]
fn resonance_keeps_cast_progress_but_not_world_cooldown_during_elyms_pauses() {
    for (setup, action) in [
        ("active daffodil;", "burst"),
        (
            "active elyms; elyms skill; daffodil swap; wait(2s);",
            "skill",
        ),
    ] {
        let result = run(&format!(
            "options stop=victory crit=fixed;
            daffodil char lvl=80/80 awakening=0 talent=8,8,8 qte=8;
            elyms char lvl=80/80 awakening=0 talent=8,8,8 qte=8 start_energy=100;
            target hp=1000000000 def=0 resist%=0;
            {setup} let start = .time; daffodil skill; delay(267ms); elyms swap; elyms {action}; wait(2s);
            if .daffodil.skill.cd + .time - start != 16.182290 {{ let failure = 1/0; }}"
        ));
        completed(&result);
        let pauses = result.report.timer_pauses.as_ref().unwrap();
        assert_eq!(pauses.len(), 1);
        let cast = pauses[0].start_absolute_us - 267_000;
        let hits: Vec<_> = result
            .report
            .hit_receipts
            .iter()
            .filter(|h| h.actor_index == 0)
            .map(|h| h.time_us - cast)
            .collect();
        assert_eq!(
            hits,
            [
                196_675, 331_903, 670_029, 749_890, 832_625, 916_519, 1_000_193, 1_105_589
            ]
        );
        assert!(cast + hits[7] < pauses[0].end_absolute_us);
        super::assert_native_replay(&result);
    }
}

#[test]
fn source_daffodil_followup_expressions_use_the_next_action_scope_and_live_state() {
    let literal = run(&source("daffodil attack:2, attack[hold=200ms];"));
    completed(&literal);
    for rotation in [
        "let duration=100ms; daffodil attack:2, attack[hold=duration*2];",
        "let duration=200ms; repeat 1 {let duration=0; daffodil attack:2;}
         daffodil attack[hold=duration];",
        "let duration=200ms; repeat 1 {let duration=0; daffodil attack:2;}
         if .time<1 {daffodil attack[hold=duration];}",
    ] {
        let result = run(&source(rotation));
        completed(&result);
        assert_eq!(result.occurrences[2].started_us, 415_335, "{rotation}");
        assert_eq!(result.report.hits_settled, 22);
        super::assert_same_combat(&literal.report, &result.report);
    }

    let literal = run(&source("daffodil attack:2, dash[back=true];"));
    let live = run(&source("daffodil attack:2, dash[back=.time>0.3];"));
    completed(&literal);
    completed(&live);
    assert_eq!(live.occurrences[2].started_us, 863_975);
    assert_eq!(
        live.request.dash_directions,
        literal.request.dash_directions
    );
    super::assert_same_combat(&literal.report, &live.report);
}

#[test]
fn source_daffodil_held_combo_uses_the_native_jump_gate_and_cancels_only_future_contacts() {
    let result = run(&source(
        "repeat 2 {daffodil attack, attack[window=hold], attack[hold=200ms]; wait(2.000001);}",
    ));
    completed(&result);
    assert_eq!(result.occurrences[1].completed_us, Some(415_335));
    assert_eq!(result.occurrences[2].started_us, 415_335);
    assert_eq!(result.occurrences[2].completed_us, Some(1_967_458));
    assert_eq!(result.report.hit_receipts.len(), 44);
    assert!(!result.report.hit_receipts.iter().any(|hit| {
        result
            .report
            .hit_metadata(hit)
            .unwrap()
            .packet
            .damage_effect_id
            == "GE_Player_Daffodill_Melee2_1_Damage"
    }));
    for occurrence in [&result.occurrences[2], &result.occurrences[6]] {
        let command = occurrence.command_indices[0];
        let hits: Vec<_> = result
            .report
            .hit_receipts
            .iter()
            .filter(|hit| hit.command_index == Some(command))
            .collect();
        assert_eq!(hits.len(), 18);
        assert_eq!(hits[0].time_us, occurrence.started_us + 104_054);
    }
    // An observer alone neither consumes the montage nor cancels its second packet.
    let observed = run(&source(
        "daffodil attack, attack[window=hold]; wait_until(1);",
    ));
    let ordinary = run(&source("daffodil attack:2; wait_until(1);"));
    super::assert_same_combat(&observed.report, &ordinary.report);
}

#[test]
fn source_daffodil_front_dodge_preserves_normal_progress_without_an_unrelated_hold_input() {
    let result = run(&source(
        "repeat 2 {daffodil attack, attack[window=dash], dash, attack; wait(2.000001);}",
    ));
    completed(&result);
    assert!(result.request.hold_inputs.is_empty());
    assert_eq!(result.occurrences[1].completed_us, Some(415_335));
    assert_eq!(result.occurrences[2].completed_us, Some(1_747_918));
    assert_eq!(result.report.hit_receipts.len(), 36);
    for occurrence in [&result.occurrences[1], &result.occurrences[6]] {
        let command = occurrence.command_indices[0];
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
                .hit_metadata(hits[1])
                .unwrap()
                .packet
                .damage_effect_id,
            "GE_Player_Daffodill_Melee2_1_Damage"
        );
        // The Dodge adds exactly its1.014541s pause to the already admitted packet.
        assert_eq!(hits[1].time_us, occurrence.started_us + 1_359_994);
    }
    assert_eq!(result.report.hit_receipts[6].time_us, 1_934_044);
    let value = serde_json::to_value(&result.report).unwrap();
    assert_eq!(
        value["combat_stamina"]["total_spent"],
        serde_json::json!("30/1")
    );
    // The observed Front gate cannot waive the later Back gate or pay its cost.
    let rejected = run(&source(
        "daffodil attack, attack[window=dash], dash[back=true];",
    ));
    assert!(!rejected.report.success && !rejected.report.execution_completed);
    assert_eq!(rejected.occurrences[2].started_us, 415_335);
    assert_eq!(rejected.occurrences[2].completed_us, None);
    let rejected_value = serde_json::to_value(&rejected.report).unwrap();
    assert_eq!(
        rejected_value["rejected_action"]["reason"]["until_us"],
        854_075
    );
    assert_eq!(
        rejected_value["combat_stamina"]["total_spent"],
        serde_json::json!("0/1")
    );
    super::assert_native_replay(&rejected);

    let back = run(&source("daffodil attack:2, dash[back=true];"));
    completed(&back);
    // The later Back gate lets the second contact add 9,900 µs of hitstop.
    assert_eq!(back.occurrences[2].started_us, 863_975);
}

#[test]
fn source_daffodil_jump_ends_suspension_without_delivering_the_cancelled_normal_packet() {
    let result = run(&source(
        "repeat 2 {
            daffodil attack, attack[window=dash], dash[window=jump], jump, attack;
            wait(2.000001);
        }",
    ));
    completed(&result);
    assert_eq!(result.occurrences[2].completed_us, Some(497_879));
    assert_eq!(result.occurrences[3].started_us, 497_879);
    assert_eq!(result.report.hit_receipts.len(), 12);
    assert!(!result.report.hit_receipts.iter().any(|hit| {
        result
            .report
            .hit_metadata(hit)
            .unwrap()
            .packet
            .damage_effect_id
            == "GE_Player_Daffodill_Melee2_1_Damage"
    }));
    assert_eq!(result.report.hit_receipts[4].time_us, 683_187);
    assert_eq!(
        result
            .report
            .hit_metadata(&result.report.hit_receipts[4])
            .unwrap()
            .packet
            .damage_effect_id,
        "GE_Player_Daffodill_Melee1_Damage"
    );
    completed(&run(include_str!(
        "../../../../../examples/daffodil-input-windows.nte"
    )));
}

#[test]
fn source_daffodil_skill_window_preserves_notify_cooldown_and_continuing_energy() {
    let result = run(&source(
        "let end=20;
        repeat 2 {
            daffodil attack, attack, skill;
            if .daffodil.skill.cd!=end-20+16.873042-.time {let assertion_failure=1/0;}
            wait_until(end); end=end+20;
        }",
    ));
    completed(&result);
    assert_eq!(result.occurrences[1].completed_us, Some(690_752));
    assert_eq!(result.report.hit_receipts.len(), 44);
    let first = result
        .report
        .hit_receipts
        .iter()
        .find(|hit| hit.command_index == Some(2))
        .unwrap();
    assert_eq!(first.time_us, 887_427);
}

#[test]
fn source_daffodil_neutral_dodge_uses_the_ordinary_montage_in_both_directions() {
    for (dash, recovery_us) in [("dash", 383_193), ("dash[back=true]", 382_595)] {
        let attack = run(&source(&format!("daffodil {dash}, attack;")));
        completed(&attack);
        assert_eq!(attack.occurrences[1].started_us, recovery_us);
        assert_eq!(attack.report.hit_receipts[0].time_us, recovery_us + 185_308);
        assert_eq!(
            attack
                .report
                .hit_metadata(&attack.report.hit_receipts[0])
                .unwrap()
                .packet
                .damage_effect_id,
            "GE_Player_Daffodill_Melee1_Damage"
        );

        let skill = run(&source(&format!("daffodil {dash}, skill;")));
        completed(&skill);
        assert_eq!(skill.occurrences[1].started_us, 0);
        assert_eq!(skill.report.hit_receipts[0].time_us, 196_675);
    }

    let jump = run(&source("daffodil dash[back=true], jump;"));
    completed(&jump);
    assert_eq!(jump.occurrences[1].started_us, 164_091);

    let after_recovery = run(&source(
        "daffodil attack; wait(2.000001); daffodil dash, attack;",
    ));
    completed(&after_recovery);
    let mut followups = after_recovery
        .occurrences
        .iter()
        .filter(|occurrence| occurrence.kind == SourceOccurrenceKind::Action)
        .skip(1);
    let dash = followups.next().unwrap();
    let attack = followups.next().unwrap();
    assert_eq!(attack.started_us, dash.started_us + 383_193);
    let hit = after_recovery
        .report
        .hit_receipts
        .iter()
        .find(|hit| hit.command_index == Some(attack.command_indices[0]))
        .unwrap();
    assert_eq!(
        after_recovery
            .report
            .hit_metadata(hit)
            .unwrap()
            .packet
            .damage_effect_id,
        "GE_Player_Daffodill_Melee1_Damage"
    );
    assert_eq!(hit.time_us, attack.started_us + 185_308);
}
