mod burst;
mod chain;
mod talents;

use super::*;
use crate::simulation::tests::support::run_completed;
use serde_json::json;

use crate::simulation::tests::support::make_action;

fn request() -> GameScenarioRequest {
    super::support::action_request(
        "character:1046",
        make_action(
            0,
            0,
            "GA_Female046_Melee",
            "GE_Player_Female046_Melee1_Damage",
            0,
            0,
        ),
    )
}

#[test]
fn zero_normal_contact_and_followup_are_independent_of_admission_order() {
    let mut packet = serde_json::to_value(request()).unwrap();
    assert!(packet.get("action_timing").is_none());
    packet["actions"][0]["recovery_us"] = json!(900_000);
    packet["actions"][0]["hit_delay_us"] = json!(100_000);
    let mut second = packet["actions"][0].clone();
    second["timestamp_us"] = json!(282_772);
    packet["actions"].as_array_mut().unwrap().push(second);

    for order in ["scheduled", "after_settled_events"] {
        packet["action_admission_order"] = json!(order);
        for timing in [None, Some("explicit"), Some("source")] {
            let mut input = packet.clone();
            if let Some(timing) = timing {
                input["action_timing"] = json!(timing);
            }
            let req = serde_json::from_value(input).unwrap();
            let report = run_game_scenario_report(&req, &Default::default()).unwrap();
            if timing == Some("source") {
                assert!(report.execution_completed, "{:?}", report.halt_diagnostic);
                let contacts: Vec<_> = report.hit_receipts.iter().map(|hit| hit.time_us).collect();
                assert_eq!(contacts, [216_710, 466_566, 731_519]);
            } else {
                assert_eq!(report.quality, ntesim_contracts::Quality::Incomplete);
                assert_eq!(report.hit_receipts.len(), 1);
                assert_eq!(report.hit_receipts[0].time_us, 100_000);
                let rejected = report.rejected_action.unwrap();
                assert_eq!(rejected.command_index, 1);
                assert!(matches!(
                    rejected.reason,
                    GameAdmissionReason::Recovery { until_us: 900_000 }
                ));
            }
        }
    }
}

#[test]
fn zero_normal_two_jump_cancels_only_its_unissued_contact() {
    let result = PreparedSourceScenario::new(
        "options stop=victory crit=fixed;
        zero char lvl=80/80 awakening=0 talent=1,1,1 qte=1;
        target hp=100000000 def=0 resist%=0; active zero;
        zero attack:2; zero jump;",
        Default::default(),
        &Default::default(),
    )
    .unwrap()
    .run(42)
    .unwrap();
    assert!(result.report.execution_completed, "{:?}", result.diagnostic);
    assert_eq!(result.occurrences[2].started_us, 498_250);
    let contacts: Vec<_> = result
        .report
        .hit_receipts
        .iter()
        .map(|hit| hit.time_us)
        .collect();
    assert_eq!(contacts, [216_710, 466_566]);
    super::assert_native_replay(&result);
}

#[test]
fn zero_redirect_swaps_immediately_and_keeps_its_last_contact() {
    let result = PreparedSourceScenario::new(
        "options stop=victory crit=fixed;
        zero char lvl=80/80 awakening=0 talent=1,1,1 qte=1;
        hotori char lvl=80/80 awakening=0 talent=1,1,1 qte=1;
        target lvl=80 hp=100000000 def=0 resist%=0; active zero;
        zero skill; hotori swap; wait(2s);",
        Default::default(),
        &Default::default(),
    )
    .unwrap()
    .run(42)
    .unwrap();
    assert!(result.report.execution_completed, "{:?}", result.diagnostic);
    assert_eq!(result.occurrences[1].started_us, 0);
    let hits: Vec<_> = result
        .report
        .hit_receipts
        .iter()
        .filter(|hit| {
            result.report.hit_metadata(hit).unwrap().action.ability_id == "GA_Female046_Skill"
        })
        .map(|hit| (hit.time_us, hit.actor_index, hit.command_index))
        .collect();
    assert_eq!(
        hits,
        [147_581, 265_589, 382_343, 1_131_924].map(|time| (time, 0, Some(0)))
    );
    super::assert_native_replay(&result);
}

#[test]
fn zero_source_skill_and_burst_settle_the_armed_montage_contacts() {
    let result = PreparedSourceScenario::new(
        "options stop=victory crit=fixed;
        zero char lvl=80/80 awakening=0 talent=1,1,1 qte=1 start_energy=100;
        target hp=100000000 def=0 resist%=0; active zero;
        zero skill, burst, attack;",
        Default::default(),
        &Default::default(),
    )
    .unwrap()
    .run(42)
    .unwrap();
    assert!(result.report.execution_completed, "{:?}", result.diagnostic);
    assert_eq!(
        serde_json::to_value(&result.request).unwrap()["action_timing"],
        "source"
    );
    let starts: Vec<_> = result
        .occurrences
        .iter()
        .map(|action| action.started_us)
        .collect();
    assert_eq!(starts, [0, 1_640_747, 5_810_432]);
    let contacts = |ability: &str, cast| {
        result
            .report
            .hit_receipts
            .iter()
            .filter(|hit| result.report.hit_metadata(hit).unwrap().action.ability_id == ability)
            .map(|hit| hit.time_us - cast)
            .collect::<Vec<_>>()
    };
    assert_eq!(
        contacts("GA_Female046_Skill", starts[0]),
        [147_581, 265_589, 382_343, 1_131_924]
    );
    assert_eq!(
        contacts("GA_Female046_UltraSkill", starts[1]),
        [
            2_168_246, 2_322_894, 2_454_433, 2_609_182, 2_745_711, 2_854_089, 3_749_027
        ]
    );
    super::assert_native_replay(&result);
}

#[test]
fn zero_burst_swap_waits_for_the_switch_notify_after_ordinary_recovery() {
    let result = PreparedSourceScenario::new(
        "options stop=victory crit=fixed;
        zero char lvl=80/80 awakening=0 talent=1,1,1 qte=1 start_energy=100;
        mint char lvl=80/80 awakening=0 talent=1,1,1 qte=1;
        target hp=100000000 def=0 resist%=0; active zero;
        zero burst; mint swap;",
        Default::default(),
        &Default::default(),
    )
    .unwrap()
    .run(42)
    .unwrap();
    assert!(result.report.execution_completed, "{:?}", result.diagnostic);
    assert_eq!(result.occurrences[1].started_us, 4_169_965);
    assert_eq!(result.report.hit_receipts.len(), 7);
    super::assert_native_replay(&result);

    let mut early = result.request.clone();
    early.actions[1].set_timestamp_us(4_169_964);
    let rejected = run_game_scenario_report(&early, &Default::default()).unwrap();
    assert!(matches!(
        rejected.rejected_action.unwrap().reason,
        GameAdmissionReason::Recovery {
            until_us: 4_169_965
        },
    ));
}

#[test]
fn zero_a2_typed_energy_preserves_efficiency_carry_and_overflow_across_casts() {
    let mut req = request();
    req.actors[0].awakening = ntesim_data::AwakeningSelection::selected([2]).unwrap();
    req.actors[0].initial_energy = 98;
    req.actors[0]
        .gear_procs
        .push(GearProcConfig::ChargeEfficiency {
            multiplier: Ratio {
                numerator: 7,
                denominator: 5,
            },
        });
    req.actions = [0, 6_000_000]
        .into_iter()
        .map(|time| {
            make_action(
                time,
                0,
                "GA_Female046_Skill",
                "GE_Player_Female046_Skill1_Damage",
                0,
                6_000_000,
            )
        })
        .collect();
    req.relative_duration_us = 6_000_100;
    let report = run_completed(&req);
    assert_eq!(report["hits_settled"], 8);
    let a2: Vec<_> = report["trace"]
        .as_array()
        .unwrap()
        .iter()
        .filter(|event| event["event_kind"] == "zero_a2_energy_grant")
        .collect();
    assert_eq!(a2.len(), 2);
    assert_eq!(a2[0]["energy_change"]["gross"], 11);
    assert_eq!(a2[1]["energy_change"]["gross"], 11);
    // Per cast: (8 A2 + .587 + .587 + 3.683 + 3.944 hit charge) * 1.4.
    // Two casts generate 47.0428, retaining 2 whole units above initial 98;
    // the remaining 45 overflow and 107/2500 carry survive the second cast.
    let actor = &report["final_actor_states"][0];
    assert_eq!(actor["granted_energy"], 47);
    assert_eq!(actor["overflow_energy"], 45);
    assert_eq!(actor["energy"], 100);
    assert_eq!(actor["energy_conserved"], true);
    assert_eq!(actor["charge_remainder"], json!("107/2500"));
}

#[test]
fn zero_off_field_delivery_and_dead_target_boundary() {
    let mut req = request();
    req.actors[0].awakening = ntesim_data::AwakeningSelection::prefix(0);
    req.actors[0].talent_levels = Some([1, 1, 1]);

    let mut ally = req.actors[0].clone();
    ally.slot = 1;
    ally.character_id = "character:1019".into();
    req.actors.push(ally);
    req.actions = vec![
        make_action(
            0,
            0,
            "GA_Female046_Melee",
            "GE_Player_Female046_Melee1_Damage",
            0,
            0,
        ),
        GameActionCommand::SwitchActor {
            timestamp_us: 50,
            target_actor_index: 1,
            cooldown_us: 0,
        },
    ];
    req.relative_duration_us = 200;

    let off_field = run_game_scenario(&req, &ExecutionLimits::default()).unwrap();
    assert_eq!(off_field["hits_settled"], 1);
    assert_eq!(off_field["hit_receipts"][0]["actor_index"], 0);
    assert_eq!(
        off_field["hit_receipts"][0]["non_crit_damage"],
        json!("115/1")
    );

    let mut req_dead = request();
    req_dead.targets[0].hp_current = 0;
    let dead = run_game_scenario(&req_dead, &ExecutionLimits::default()).unwrap();
    assert_eq!(dead["hits_settled"], 0);

    let mut req_pending = request();
    req_pending.actions = vec![make_action(
        0,
        0,
        "GA_Female046_Skill",
        "GE_Player_Female046_Skill1_Damage",
        0,
        6_000_000,
    )];
    req_pending.relative_duration_us = 99;
    let pending = run_game_scenario(&req_pending, &ExecutionLimits::default()).unwrap();
    assert_eq!(pending["execution_completed"], true);
    assert_eq!(pending["hits_settled"], 0);
    assert_eq!(pending["pending_events"], 4);
    req_pending.relative_duration_us = 100;
    let settled = run_game_scenario(&req_pending, &ExecutionLimits::default()).unwrap();
    assert_eq!(settled["execution_completed"], true);
    assert_eq!(settled["hits_settled"], 4);

    let mut req_off_field = request();
    let mut ally = req_off_field.actors[0].clone();
    ally.slot = 1;
    ally.character_id = "character:1019".into();
    req_off_field.actors.push(ally);
    req_off_field.actions = vec![
        make_action(
            0,
            0,
            "GA_Female046_Skill",
            "GE_Player_Female046_Skill1_Damage",
            0,
            6_000_000,
        ),
        GameActionCommand::SwitchActor {
            timestamp_us: 50,
            target_actor_index: 1,
            cooldown_us: 0,
        },
    ];
    let off_field = run_game_scenario(&req_off_field, &ExecutionLimits::default()).unwrap();
    assert_eq!(off_field["hits_settled"], 10);
    assert!(
        off_field["hit_receipts"]
            .as_array()
            .unwrap()
            .iter()
            .filter(|receipt| receipt["actor_index"] == 0
                && crate::simulation::tests::support::hit_metadata(&off_field, receipt)["packet"]["damage_effect_id"] != "ntesim.reaction.blossom")
            .all(|receipt| {
                receipt["actor_index"] == 0
                    && crate::simulation::tests::support::hit_metadata(&off_field, receipt)["action"]["ability_id"] == "GA_Female046_Skill"
                    && receipt["target_index"] == 0
            })
    );

    let mut req_dead_skill = request();
    req_dead_skill.targets[0].hp_current = 0;
    req_dead_skill.actions = req_pending.actions.clone();
    let dead_skill = run_game_scenario(&req_dead_skill, &ExecutionLimits::default()).unwrap();
    assert_eq!(dead_skill["execution_completed"], true);
    assert_eq!(dead_skill["hits_settled"], 0);
}

#[test]
fn zero_secondary_actions_use_one_area_packet_and_native_resources() {
    let source = "options stop=victory crit=fixed stamina_capacity=100 initial_stamina=100
        stamina_use_efficiency%=1 stamina_recovery_rate=0;
        zero char lvl=80/80 awakening=0 talent=1,1,1 qte=1 start_energy=0;
        target hp=100000000 def=0 resist%=0 break_gauge=10 max_break_gauge=10 broken_duration=3;
        target hp=100000000 def=0 resist%=0 break_gauge=10 max_break_gauge=10 broken_duration=3;
        active zero; zero dash[back=true,critical=true]; zero attack;
        delay(217569us); zero jump; zero plunge[airtime=500ms,height_bonus%=1/2]; zero attack;";
    let prepared = crate::simulation::PreparedSourceScenario::new(
        source,
        Default::default(),
        &Default::default(),
    )
    .unwrap();
    let result = prepared.run(42).unwrap();
    assert!(result.report.execution_completed, "{:?}", result.diagnostic);
    assert!(result.report.success, "{:?}", result.diagnostic);
    super::assert_native_replay(&result);
    let report = serde_json::to_value(&result.report).unwrap();
    let hits = report["hit_receipts"].as_array().unwrap();
    let expected = [
        (
            "GE_Player_Female046_PerfectEvadeAttack_Damage",
            0,
            717_569,
            "3/2",
        ),
        (
            "GE_Player_Female046_PerfectEvadeAttack_Damage",
            1,
            717_569,
            "3/2",
        ),
        (
            "GE_Player_Female046_AirAttack_Damage",
            0,
            1_283_844,
            "39/40",
        ),
        (
            "GE_Player_Female046_AirAttack_Damage",
            1,
            1_283_844,
            "39/40",
        ),
        ("GE_Player_Female046_Melee1_Damage", 0, 1_710_271, "23/100"),
        ("GE_Player_Female046_Melee1_Damage", 1, 1_710_271, "23/100"),
    ];
    assert_eq!(hits.len(), expected.len());
    for (hit, (effect, target, time, rate)) in hits.iter().zip(expected) {
        assert_eq!(
            crate::simulation::tests::support::hit_metadata(&report, hit)["packet"]["damage_effect_id"],
            effect
        );
        assert_eq!(hit["target_index"], target);
        assert_eq!(hit["time_us"], time);
        assert_eq!(hit["scaling_rate"], rate);
    }
    assert_eq!(report["combat_stamina"]["total_spent"], "15/1");
    // One 3.8/6.3 Riposte grant, one 3.3/5.4 plunge grant, and one 1.151/1.914 Normal grant.
    let actor = &report["final_actor_states"][0];
    assert_eq!(actor["energy"], 8);
    assert_eq!(actor["charge_remainder"], "251/1000");
    assert_eq!(actor["cycle"]["current"], 13);
    assert_eq!(actor["cycle"]["carry"], "307/500");
    assert_eq!(
        report["final_target_states"][0]["break_state"]["gauge"],
        "821/125"
    );
    assert_eq!(
        report["final_target_states"][1]["break_state"]["gauge"],
        "821/125"
    );

    let early_jump = crate::simulation::PreparedSourceScenario::new(
        &source.replace("delay(217569us); ", ""),
        Default::default(),
        &Default::default(),
    )
    .unwrap()
    .run(42)
    .unwrap();
    assert!(
        early_jump.report.execution_completed,
        "{:?}",
        early_jump.diagnostic
    );
    assert!(early_jump.report.hit_receipts.iter().all(|hit| {
        early_jump
            .report
            .hit_metadata(hit)
            .unwrap()
            .packet
            .damage_effect_id
            != "GE_Player_Female046_PerfectEvadeAttack_Damage"
    }));
    super::assert_native_replay(&early_jump);

    let without_jump = source.replace("zero jump; ", "");
    let rejected = crate::simulation::PreparedSourceScenario::new(
        &without_jump,
        Default::default(),
        &Default::default(),
    )
    .unwrap()
    .run(42)
    .unwrap();
    assert!(!rejected.report.execution_completed);
    assert!(
        rejected
            .diagnostic
            .unwrap()
            .message
            .contains("requires a newly admitted Jump")
    );
    assert_eq!(rejected.report.hit_receipts.len(), 2);
}

#[test]
fn zero_female_shared_actions_keep_native_identities_and_variant_gates() {
    let source = "options stop=victory crit=fixed stamina_capacity=100 initial_stamina=100
        stamina_use_efficiency%=1 stamina_recovery_rate=0;
        zero char lvl=80/80 gender=female awakening=6 talent=9,10,10 qte=8;
        target lvl=80 hp=100000000 def=0 resist%=0; active zero;
        zero skill, burst; zero dash[critical=true]; zero attack;
        delay(200ms); zero jump; zero plunge[airtime=500ms,height_bonus%=1/2]; zero attack;";
    let result = support::run_exported_source(source);
    support::assert_completed_source(&result);
    let starts = &result.occurrences;
    assert_eq!(starts[1].started_us, 1_635_927);
    let hits = &result.report.hit_receipts;
    let effects: Vec<_> = hits
        .iter()
        .map(|hit| {
            let metadata = result.report.hit_metadata(hit).unwrap();
            metadata
                .packet
                .damage_effect_id
                .strip_prefix("GE_Player_Female051_")
                .unwrap()
        })
        .collect();
    assert_eq!(effects[1], "Skill_Kill_Damage_lv2");
    assert_eq!(effects[4], "Skill4_Damage");
    assert_eq!(hits[4].time_us, 1_100_000);
    assert_eq!(effects[11], "UltraSkill4_Damage");
    assert_eq!(effects[12], "PerfectEvadeAttack_Damage");
    assert_eq!(hits[12].time_us, starts[3].started_us + 199_513);
    assert_eq!(effects[13], "AirAttack_Damage");
    assert_eq!(
        hits[14].time_us - hits[13].time_us,
        183_741 + 59_400 + 224_086 - 66_275
    );
}
