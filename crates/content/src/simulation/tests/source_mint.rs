use crate::simulation::PreparedSourceScenario;
use serde_json::json;

use crate::simulation::tests::support::assert_completed_source as completed;
use crate::simulation::tests::support::run_exported_value as run;
fn source(actions: &str) -> String {
    format!(
        "options stop=victory crit=random seed=42 stamina_capacity=200 initial_stamina=200
        stamina_use_efficiency%=1 stamina_recovery_rate=0;
        mint char lvl=80/80 awakening=0 talent=8,8,8 qte=8;
        target hp=100000000 def=1080 resist%=0;
        target hp=100000000 def=1080 resist%=0; active mint; {actions}"
    )
}

#[test]
fn source_mint_equipped_ordinary_periods_keep_native_packets_and_energy_without_resets() {
    let script = include_str!("../../../../../examples/mint-native-cycles.nte");
    for (periods, dummies) in [(1, 1), (2, 2)] {
        let script = script
            .replace("repeat 2 {", &format!("repeat {periods} {{"))
            .replace("duration=120", &format!("duration={}", 60 * periods));
        let script = if dummies == 2 {
            script.replace(
                "active mint;",
                "target hp=24000000 def=1080 resist%=0.2; active mint;",
            )
        } else {
            script
        };
        let result = run(&script);
        completed(&result);
        assert_eq!(result.report.hits_settled, 83 * periods * dummies);
        assert_eq!(result.report.hit_receipts[0].time_us, 154636);
        // (596 character +555 weapon)*1.75 +420 flat =2434.25 ATK;
        // level8 .178 * ATK *1.10 set bonus *.5 DEF *.8 RES.
        assert_eq!(result.request.actors[0].static_stats.base_atk, 1151);
        assert_eq!(
            result.report.hit_receipts[0].non_crit_damage,
            crate::simulation::ExactFraction::new(9532523, 50000).unwrap()
        );
        let actor = serde_json::to_value(&result.report.final_actor_states[0]).unwrap();
        assert_eq!(actor["spent_energy"], 100 * periods);
        assert_eq!(actor["energy"], 0);
        assert_eq!(actor["overflow_energy"], 31 * periods);
        assert_eq!(
            actor["charge_remainder"],
            serde_json::to_value(
                crate::simulation::ExactFraction::new(291 * periods as u128, 1000).unwrap()
            )
            .unwrap()
        );
    }
}

#[test]
fn source_mint_following_normal_respects_the_held_prefix_until_release_or_begin() {
    // The first Normal's tap gate opens at 382463. With contact pause, Begin
    // is reached at 416533 and requires the button still to be held.
    for (hold, next) in [
        (100_000, 382_463),
        (416_532, 416_532),
        (416_533, 416_533),
        (416_534, 1_033_173),
        (1_500_000, 2_116_639),
        // Once Begin is active, its own AnySkill window can cancel Wind.
        (4_000_000, 2_383_779),
    ] {
        let result = run(&source(&format!(
            "mint attack[hold={hold}us]; mint attack;"
        )));
        completed(&result);
        assert_eq!(result.occurrences[1].started_us, next, "hold {hold}");
        super::assert_native_replay(&result);
    }
}

#[test]
fn source_mint_held_second_normal_reaches_all_three_openers_before_the_next_press() {
    let script = source("mint attack; mint attack[hold=1500ms]; if .mint.onfield { mint attack; }");
    for delay in [0, 100_000] {
        let result = run(&script.replace("seed=42", &format!("seed=42 input_delay={delay}us")));
        completed(&result);
        assert_eq!(result.occurrences[2].started_us, 2_499_102 + 2 * delay);
        let openers = result
            .report
            .hit_receipts
            .iter()
            .filter(|hit| {
                hit.command_index == Some(1)
                    && result
                        .report
                        .hit_metadata(hit)
                        .unwrap()
                        .packet
                        .damage_effect_id
                        == "GE_Player_Mint_Evade1_Damage"
            })
            .count();
        assert_eq!(openers, 6);
        super::assert_native_replay(&result);
    }
}

#[test]
fn source_mint_two_held_inputs_keep_actual_end_completion_and_one_paid_account() {
    let result = run(&source(
        "repeat 2 {
        let start=.time; mint attack[hold=7s]; wait_until(start+8);
    }",
    ));
    completed(&result);
    assert_eq!(result.request.hold_inputs.len(), 2);
    assert_eq!(result.report.hits_settled, 144);
    assert_eq!(result.occurrences[0].completed_us, Some(6591672));
    let report = serde_json::to_value(&result.report).unwrap();
    assert_eq!(report["combat_stamina"]["total_spent"], json!("120/1"));
    assert_eq!(
        report["combat_stamina"]["spends"].as_array().unwrap().len(),
        60
    );
}

#[test]
fn source_mint_continuing_paid_controls_bind_real_command_indices_and_airborne_profiles() {
    let result = run(&source(
        "let approach=1; repeat 2 {
        mint dash[critical=true], attack;
        wait(0);
        mint jump;
        mint plunge[airtime=500ms,height_bonus%=1/2,target=t1];
        mint attack[approach=approach];
        approach=1-approach; wait(1);
    }",
    ));
    completed(&result);
    assert_eq!(
        result
            .request
            .approach_inputs
            .iter()
            .copied()
            .collect::<Vec<_>>(),
        [5]
    );
    assert_eq!(
        result
            .request
            .plunge_inputs
            .keys()
            .copied()
            .collect::<Vec<_>>(),
        [4, 11]
    );
    for packet in [
        "GE_Player_Mint_PerfectEvadeAttack_Damage",
        "GE_Player_Mint_AirAttack1_Damage",
    ] {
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
                    == packet)
                .count(),
            4
        );
    }
    let report = serde_json::to_value(&result.report).unwrap();
    assert_eq!(report["combat_stamina"]["total_spent"], json!("30/1"));
    assert_eq!(result.report.hit_receipts[0].time_us, 227216);
}

#[test]
fn source_mint_parry_yields_at_delayed_back_skill_gate_without_a_free_riposte() {
    let result = run(&source(
        "repeat 2 {
        mint dash[parry=true]; mint skill; wait(6);
    }",
    ));
    completed(&result);
    assert_eq!(result.request.parry_events.len(), 2);
    assert_eq!(result.occurrences[0].completed_us, Some(468540));
    assert_eq!(result.report.hit_receipts[0].time_us, 668718);
    assert!(result.report.hit_receipts.iter().all(|hit| {
        result
            .report
            .hit_metadata(hit)
            .unwrap()
            .packet
            .damage_effect_id
            != "GE_Player_Mint_PerfectEvadeAttack_Damage"
    }));
}

#[test]
fn source_mint_approach_continues_to_normal_two_with_contact_pause() {
    let result = run(&source("mint attack[approach=true]; mint attack;"));
    completed(&result);
    assert_eq!(result.occurrences[0].completed_us, Some(382_464));
    assert_eq!(
        result
            .report
            .hit_receipts
            .iter()
            .find(|hit| result
                .report
                .hit_metadata(hit)
                .unwrap()
                .packet
                .damage_effect_id
                == "GE_Player_Mint_Melee3_Damage_New")
            .unwrap()
            .time_us,
        471_978
    );
}

#[test]
fn source_mint_landing_hold_retains_flight_and_hold_bindings_for_each_repetition() {
    let result = run(&source(
        "repeat 2 {
        mint jump; mint plunge[airtime=500ms,height_bonus%=0,hold=1700ms]; wait(1);
    }",
    ));
    completed(&result);
    assert_eq!(
        result
            .request
            .hold_inputs
            .keys()
            .copied()
            .collect::<Vec<_>>(),
        [1, 4]
    );
    assert_eq!(
        result
            .request
            .plunge_inputs
            .keys()
            .copied()
            .collect::<Vec<_>>(),
        [1, 4]
    );
    assert_eq!(result.report.hits_settled, 12);
    // Release during the second opener's connected pause retains its remaining
    // 31065us * .99 loss in End, then pays616639us recovery (ceil to us).
    assert_eq!(result.occurrences[1].completed_us, Some(2347394));
    let report = serde_json::to_value(&result.report).unwrap();
    assert!(
        report["combat_stamina"]["spends"]
            .as_array()
            .unwrap()
            .is_empty()
    );
}

#[test]
fn source_mint_qualified_switches_retain_support_and_unfunded_entry_without_hidden_normals() {
    let result = run("options stop=victory crit=random;
        zero char lvl=80/80 awakening=0 talent=8,8,8 qte=8 start_cycle=100;
        mint char lvl=80/80 awakening=0 talent=8,8,8 qte=8 start_cycle=100;
        hotori char lvl=80/80 awakening=0 talent=8,8,8 qte=8 start_cycle=100;
        target hp=100000000 def=1080 resist%=0; active zero;
        mint swap; wait_until(2); hotori swap;
        wait_until(5); mint swap; wait_until(7); zero swap;
        wait_until(10); mint swap; wait_until(10.5); mint attack;
    ");
    completed(&result);
    let support = result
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
                == "GE_Player_Mint_QTE1_Damage"
        })
        .collect::<Vec<_>>();
    assert_eq!(
        support.iter().map(|hit| hit.time_us).collect::<Vec<_>>(),
        [739424, 5739424]
    );
    let entry = result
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
                == "GE_Player_Mint_Melee1_Damage_New"
        })
        .unwrap();
    assert_eq!(entry.time_us, 10699890);
}

#[test]
fn source_mint_flight_and_approach_failures_keep_typed_admission_and_utf16_ranges() {
    let result = run(&source("mint plunge[airtime=500ms,height_bonus%=0];"));
    assert!(!result.report.success && !result.report.execution_completed);
    let report = serde_json::to_value(&result.report).unwrap();
    assert_eq!(report["rejected_action"]["reason"]["kind"], "other");
    assert!(
        result
            .diagnostic
            .as_ref()
            .unwrap()
            .message
            .contains("new admitted Jump")
    );
    super::assert_native_replay(&result);
    for (action, token) in [
        ("mint attack[approach=2]", "2"),
        ("mint skill[approach=false]", "false"),
    ] {
        let source = format!("# 🍃\n{}", source(&format!("if 0 {{{action};}}")));
        let diagnostics =
            PreparedSourceScenario::new(&source, Default::default(), &Default::default())
                .err()
                .unwrap();
        assert_eq!(
            diagnostics[0].code,
            crate::dsl::validation::DiagnosticCode::Configuration
        );
        let loc = &diagnostics[0].loc;
        assert_eq!(
            String::from_utf16(
                &source
                    .encode_utf16()
                    .skip(loc.offset)
                    .take(loc.length)
                    .collect::<Vec<_>>()
            )
            .unwrap(),
            token
        );
    }
}
