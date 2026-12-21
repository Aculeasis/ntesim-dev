use super::*;
use crate::simulation::tests::support::hit_metadata;
use serde_json::{Value, json};

use crate::simulation::tests::support::make_action;

pub(super) fn request() -> GameScenarioRequest {
    super::support::action_request(
        "character:1072",
        make_action(
            0,
            0,
            "GA_Radio072_Melee",
            "GE_Player_Radio072_Melee1_Damage",
            0,
            0,
        ),
    )
}

const NORMAL: &str = "GA_Radio072_Melee";
const SKILL: &str = "GA_Radio072_Skill";
const BURST: &str = "GA_Radio072_UltraSkill";
const ROCKET: &str = "GE_Player_Radio072_Skill1_Damage";
const ENTRY_ROW: &str = "GE_Player_Radio072_UltralSkillLTE_AOE_Level4_Damage";
const STRIKE: &str = "GE_Player_Radio072_LTE_Damage";
const WAVE: &str = "GE_Player_Radio072_UltraSkill2_Damage";
const FINISH: &str = "GE_Player_Radio072_UltraSkill3_Damage";

fn actions(report: &Value) -> &[Value] {
    assert_eq!(
        report["success"], true,
        "{:?} {:?}",
        report["rejected_action"], report["halt_diagnostic"]
    );
    assert_eq!(report["invariants_passed"], true);
    report["hit_receipts"].as_array().unwrap()
}

use crate::simulation::tests::support::run_json as run;

fn with_partner(req: &mut GameScenarioRequest, id: &str) {
    let mut teammate = req.actors[0].clone();
    teammate.slot = req.actors.len();
    teammate.character_id = format!("character:{id}");
    teammate.static_stats.atk = Ratio::one();
    teammate.static_stats.base_atk = 1;
    teammate.initial_energy = 0;
    req.actors.push(teammate);
}

#[test]
fn normal_chain_uses_native_damage_charge_cycle_and_break() {
    let mut req = request();
    req.actors[0].initial_energy = 0;
    req.actors[0].static_stats.crit_rate = Ratio::zero();
    req.actors[0].talent_levels = Some([8, 1, 1]);
    req.actions = [0, 400_000, 1_350_000, 1_800_000, 3_350_000]
        .map(|when| make_action(when, 0, NORMAL, "GE_Player_Radio072_Melee1_Damage", 0, 0))
        .into();
    let report = run(&req);
    let hits = actions(&report);
    assert_eq!(hits.len(), 13);
    assert_eq!(hits[0]["time_us"], 200_848);
    assert_eq!(hits[0]["non_crit_damage"], "425/1");
    assert_eq!(hits[2]["time_us"], 680_211);
    assert_eq!(hits[11]["time_us"], 3_183_177);
    let owner = &report["final_actor_states"][0];
    assert_eq!(owner["energy"], 21);
    assert_eq!(owner["charge_remainder"], "301/500");
    assert_eq!(owner["cycle"]["current"], 35);
    assert_eq!(owner["cycle"]["carry"], "903/1000");
    assert_eq!(
        owner["fractional_resources"]["linko.modulation"]["current"],
        "63307/2500"
    );
}

#[test]
fn skill_uses_linkos_support_level_element_choice_and_native_break() {
    let mut req = request();
    with_partner(&mut req, "1023");
    req.actors[0].initial_energy = 0;
    req.actors[0].purchased_qte_level = Some(8);
    req.actors[0].static_stats.crit_rate = Ratio::zero();
    req.actions = vec![make_action(0, 0, SKILL, ROCKET, 0, 12_000_000)];
    req.linko_sync_inputs.insert(0, vec![Some(1)]);
    let report = run(&req);
    let hits = actions(&report);
    assert_eq!(hits.len(), 5);
    for (hit, time) in hits.iter().zip([130_542, 281_632, 488_676, 783_425]) {
        assert_eq!(hit["time_us"], time);
    }
    let strike = &hits[4];
    assert_eq!(
        crate::simulation::tests::support::hit_metadata(&report, strike)["packet"]["damage_effect_id"],
        STRIKE
    );
    assert_eq!(strike["actor_index"], 0);
    assert_eq!(strike["active_actor_index"], 0);
    assert!(strike.get("command_index").is_none());
    let origin =
        &report["autonomous_events"][strike["autonomous_event_index"].as_u64().unwrap() as usize];
    assert_eq!(
        origin["trigger"],
        json!({"kind": "action", "command_index": 0})
    );
    assert_eq!(
        origin["ability_id"],
        crate::simulation::tests::support::hit_metadata(&report, strike)["action"]["ability_id"]
    );
    assert_eq!(strike["time_us"], 1_600_826);
    assert_eq!(strike["scaling_rate"], "8569/1000");
    assert_eq!(strike["non_crit_damage"], "42845/4");
    let metadata = hit_metadata(&report, strike);
    assert_eq!(metadata["packet"]["element"], "incantation");
    assert_eq!(metadata["packet"]["unbal_value"], "5/2");
    assert!(
        metadata["packet"]["semantic_tags"]
            .as_array()
            .unwrap()
            .contains(&json!("State.Damage.Followup"))
    );
    assert_eq!(report["final_actor_states"][0]["energy"], 8);
    assert_eq!(report["final_actor_states"][0]["cycle"]["current"], 14);
}

#[test]
fn solo_skill_always_chooses_xiaozhen_and_spends_modulation() {
    let mut req = request();
    req.actors[0].static_stats.crit_rate = Ratio::zero();
    req.actors[0].purchased_qte_level = Some(1);
    req.actions
        .push(make_action(500_000, 0, SKILL, ROCKET, 0, 12_000_000));
    let report = run(&req);
    let hits = actions(&report);
    let xiaozhen = &hits[5..];
    assert_eq!(xiaozhen.len(), 4);
    assert_eq!(xiaozhen[0]["time_us"], 1_868_046);
    assert_eq!(xiaozhen[3]["time_us"], 2_860_495);
    assert_eq!(xiaozhen[3]["scaling_rate"], "1/1");
    assert_eq!(
        report["final_actor_states"][0]["fractional_resources"]["linko.modulation"]["current"],
        "0/1"
    );
    assert_eq!(report["final_actor_states"][0]["cycle"]["current"], 19);
}

#[test]
fn solo_oversync_skips_strikes_and_settles_six_waves_then_explosion_per_target() {
    for awakening in [vec![], vec![2]] {
        let mut req = request();
        req.actors[0].initial_energy = 100;
        req.actors[0].static_stats.crit_rate = Ratio::zero();
        req.actors[0].awakening =
            ntesim_data::AwakeningSelection::selected(awakening.clone()).unwrap();
        let mut other = req.targets[0].clone();
        other.target_index = 1;
        req.targets.push(other);
        req.actions = vec![make_action(0, 0, BURST, ENTRY_ROW, 100, 20_000_000)];
        let report = run(&req);
        let hits = actions(&report);
        assert_eq!(hits.len(), 14);
        assert_eq!(hits[0]["time_us"], 4_328_235);
        assert!(hits[..12].iter().all(|hit| crate::simulation::tests::support::hit_metadata(&report, hit)["packet"]["damage_effect_id"] == WAVE));
        assert_eq!(hits[12]["time_us"], 5_154_017);
        assert_ne!(hits[12]["target_index"], hits[13]["target_index"]);
        if awakening.is_empty() {
            assert_eq!(
                crate::simulation::tests::support::hit_metadata(&report, &hits[12])["packet"]["damage_effect_id"],
                FINISH
            );
            assert_eq!(hits[12]["non_crit_damage"], "7353/2");
        } else {
            assert_eq!(
                crate::simulation::tests::support::hit_metadata(&report, &hits[12])["packet"]["damage_effect_id"],
                format!("{FINISH}_level2")
            );
            assert_eq!(hits[12]["non_crit_damage"], "9559/2");
        }
        assert_eq!(report["final_actor_states"][0]["spent_energy"], 100);
    }
}

#[test]
fn oversync_runs_the_author_selected_order_and_one_field_pulse_per_strike() {
    let mut req = request();
    with_partner(&mut req, "1023");
    with_partner(&mut req, "1054");
    req.actors[0].initial_energy = 100;
    req.actors[0].purchased_qte_level = Some(8);
    req.actions = vec![make_action(0, 0, BURST, ENTRY_ROW, 100, 20_000_000)];
    req.linko_sync_inputs.insert(0, vec![Some(2), Some(1)]);
    let report = run(&req);
    let hits = actions(&report);
    assert_eq!(hits.len(), 11);
    assert_eq!(hits[0]["time_us"], 3_617_401);
    assert_eq!(hits[2]["time_us"], 4_619_617);
    assert_eq!(
        crate::simulation::tests::support::hit_metadata(&report, &hits[0])["packet"]["damage_effect_id"],
        STRIKE
    );
    assert_eq!(
        crate::simulation::tests::support::hit_metadata(&report, &hits[1])["packet"]["damage_effect_id"],
        "GE_Player_Radio072_UltralSkillLTE_AOE_Damage"
    );
    assert_eq!(
        crate::simulation::tests::support::hit_metadata(&report, &hits[2])["packet"]["damage_effect_id"],
        STRIKE
    );
    assert_eq!(
        hit_metadata(&report, &hits[0])["packet"]["element"],
        "chaos"
    );
    assert_eq!(
        hit_metadata(&report, &hits[2])["packet"]["element"],
        "incantation"
    );
    assert!(hits.iter().all(|hit| hit["actor_index"] == 0));
    assert_eq!(report["final_actor_states"][0]["energy"], 0);
}

#[test]
fn a5_skill_triggers_adjacent_cycle_and_a6_allows_selected_support_charge() {
    let mut req = request();
    with_partner(&mut req, "1023");
    req.actors[0].initial_energy = 0;
    req.actors[0].purchased_qte_level = Some(1);
    req.actors[0].static_stats.crit_rate = Ratio::zero();
    req.actors[0].awakening = ntesim_data::AwakeningSelection::selected([5, 6]).unwrap();
    req.actions = vec![make_action(0, 0, SKILL, ROCKET, 0, 12_000_000)];
    req.linko_sync_inputs.insert(0, vec![Some(1)]);
    let mut other = req.targets[0].clone();
    other.target_index = 1;
    req.targets.push(other);
    req.aim_targets.insert(0, 1);
    let report = run(&req);
    let hits = actions(&report);
    assert_eq!(hits[0]["crit_rate"], "0/1");
    let strikes: Vec<_> = hits
        .iter()
        .filter(|hit| hit_metadata(&report, hit)["packet"]["damage_effect_id"] == STRIKE)
        .collect();
    assert_eq!(strikes.len(), 1);
    assert_eq!(strikes[0]["target_index"], 1);
    assert_eq!(strikes[0]["crit_rate"], "1/4");
    assert!(
        report["trace"]
            .as_array()
            .unwrap()
            .iter()
            .any(|entry| entry["event_kind"] == "reaction_hexed_applied"
                && entry["data"]["target_index"] == 1)
    );
    assert!(report["final_actor_states"][1]["energy"].as_u64().unwrap() > 5);
    assert_eq!(report["final_actor_states"][0]["cycle"]["spent"], 0);
}

#[test]
fn linko_a6_uses_the_selected_zero_support_opener_for_charge() {
    let mut req = request();
    with_partner(&mut req, "1046");
    req.actors[0].awakening = ntesim_data::AwakeningSelection::selected([6]).unwrap();
    req.actions = vec![make_action(0, 0, SKILL, ROCKET, 0, 12_000_000)];
    req.linko_sync_inputs.insert(0, vec![Some(1)]);
    for (gender, base) in [(None, "2899/1000"), (Some(ZeroGender::Female), "297/100")] {
        req.actors[1].gender = gender;
        let report = run(&req);
        let grant = report["trace"]
            .as_array()
            .unwrap()
            .iter()
            .find(|event| event["energy_fanout"]["source_actor_index"] == 1)
            .unwrap();
        assert_eq!(grant["energy_fanout"]["base"], base);
    }
}

#[test]
fn linko_plunge_rejection_keeps_the_settled_prefix_on_replay() {
    let source = "options stop=victory crit=fixed;
        linko char lvl=80/80 awakening=0 talent=1,1,1 qte=1;
        target hp=100000000 def=0 resist%=0; active linko;";
    let plunge = "linko plunge[airtime=500ms,height_bonus%=1/2];";
    for prior in ["linko attack;".to_owned(), format!("linko jump; {plunge}")] {
        let result = super::support::run_source(&format!("{source} {prior} {plunge}"));
        let rejected = result.report.rejected_action.as_ref().unwrap();
        assert_eq!(rejected.command_index + 1, result.request.actions.len());
        assert_eq!(result.report.hit_receipts.len(), 1);
        assert!(result.report.hit_receipts[0].command_index.unwrap() < rejected.command_index);
        let diagnostic = result.diagnostic.as_ref().unwrap();
        assert_eq!(
            diagnostic.code,
            crate::dsl::validation::DiagnosticCode::Admission
        );
        assert!(diagnostic.message.contains("new Jump"));
        super::assert_native_replay(&result);
    }
}

#[test]
fn linko_source_branch_plunge_and_riposte_use_native_normal_packets() {
    let source = r#"
options stop=victory stamina_capacity=100 initial_stamina=100 stamina_use_efficiency%=1 stamina_recovery_rate=10;
linko char lvl=80/80 awakening=[] talent=1,1,1 qte=1 start_energy=0;
target hp=100000000 def=0 resist%=0;
active linko;
linko attack;
linko attack[hold=300ms];
linko jump;
linko plunge[airtime=500ms,height_bonus%=1/2];
linko dash[critical=true];
linko attack;
"#;
    let result = run_source(source);
    let hits = &result.report.hit_receipts;
    assert_eq!(hits.len(), 7);
    assert_eq!(
        result
            .report
            .hit_metadata(&hits[1])
            .unwrap()
            .packet
            .damage_effect_id,
        "GE_Player_Radio072_Branch_Damage"
    );
    // Branch Jump can start after contact and before the delayed caster pause.
    assert_eq!(
        result.request.actions[2].timestamp_us(),
        result.request.actions[1].timestamp_us() + 300_000 + 398_500
    );
    assert_eq!(
        result
            .report
            .hit_metadata(&hits[2])
            .unwrap()
            .packet
            .damage_effect_id,
        "GE_Player_Radio072_AirAttack_Damage"
    );
    assert_eq!(
        hits[2].scaling_rate,
        Ratio {
            numerator: 33,
            denominator: 40
        }
    );
    assert!(hits[3..6].iter().all(|hit| {
        result
            .report
            .hit_metadata(hit)
            .unwrap()
            .packet
            .damage_effect_id
            == "GE_Player_Radio072_PerfectEvadeAttack_Damage"
    }));
    assert_eq!(
        result
            .report
            .hit_metadata(&hits[6])
            .unwrap()
            .packet
            .damage_effect_id,
        "GE_Player_Radio072_PerfectEvadeAttack_1_Damage"
    );
    super::assert_native_replay(&result);

    let cancelled = run_source(&format!("{source} linko jump;"));
    let scheduled = &cancelled.request.actions;
    assert_eq!(scheduled[6].timestamp_us(), scheduled[5].timestamp_us());
    assert_eq!(cancelled.report.hit_receipts.len(), 3);
    super::assert_native_replay(&cancelled);
}

fn run_source(source: &str) -> crate::simulation::SourceScenarioReport {
    let result = crate::simulation::PreparedSourceScenario::new(
        source,
        Default::default(),
        &Default::default(),
    )
    .unwrap()
    .run(42)
    .unwrap();
    assert!(
        result.report.success && result.report.execution_completed,
        "{:?} {:?}",
        result.diagnostic,
        result.report.halt_diagnostic
    );
    result
}

#[test]
fn linko_source_normal_four_separates_combo_recovery_and_jump() {
    let opening = "options stop=victory crit=fixed;
        linko char lvl=80/80 awakening=[] talent=1,1,1 qte=1;
        target hp=100000000 def=0 resist%=0; active linko;
        linko attack:4;";
    let combo = run_source(&format!("{opening} linko attack;"));
    let combo_offset =
        combo.request.actions[4].timestamp_us() - combo.request.actions[3].timestamp_us();
    assert_eq!(combo_offset, 1_580_369 + 69_300);
    assert_eq!(combo.report.hit_receipts.len(), 13);
    super::assert_native_replay(&combo);

    let jump = run_source(&format!("{opening} linko jump;"));
    let jump_offset =
        jump.request.actions[4].timestamp_us() - jump.request.actions[3].timestamp_us();
    assert_eq!(jump_offset, 135_418);
    assert_eq!(jump.report.hit_receipts.len(), 4);
    super::assert_native_replay(&jump);
}

#[test]
fn linko_a3_oversync_resets_the_running_barrage_cooldown() {
    let result = run_source(
        "options stop=victory crit=fixed;
        linko char lvl=80/80 awakening=[3] talent=1,1,1 qte=1;
        target hp=100000000 def=0 resist%=0; active linko;
        linko skill;
        if .linko.skill.ready || !.linko.skill.cd {let fail=1/0;}
        linko burst;
        if !.linko.skill.ready || .linko.skill.cd {let fail=1/0;}
        linko skill;",
    );
    assert!(result.report.success, "{:?}", result.diagnostic);
    super::assert_native_replay(&result);
}

#[test]
fn linko_source_barrage_jump_keeps_only_the_released_rocket() {
    let result = run_source(
        "options stop=victory crit=fixed;
        linko char lvl=80/80 awakening=[] talent=1,1,1 qte=1;
        target hp=100000000 def=0 resist%=0; active linko;
        linko skill[sync=\"xiaozhen\"]; linko jump;
        if .linko.skill.ready {let fail=1/0;}",
    );
    assert_eq!(result.request.actions[1].timestamp_us(), 178_339);
    assert_eq!(result.report.hit_receipts.len(), 1);
    assert_eq!(
        result
            .report
            .hit_metadata(&result.report.hit_receipts[0])
            .unwrap()
            .packet
            .damage_effect_id,
        ROCKET
    );
    assert_eq!(result.report.hit_receipts[0].time_us, 130_542);
    super::assert_native_replay(&result);

    let completed = run_source(
        "options stop=victory crit=fixed;
        linko char lvl=80/80 awakening=[] talent=1,1,1 qte=1;
        target hp=100000000 def=0 resist%=0; active linko;
        linko skill[sync=\"xiaozhen\"]; wait(0); linko jump;",
    );
    assert_eq!(
        completed.request.actions[1].timestamp_us(),
        783_425 + 1_884_081 + 148_500
    );
    assert_eq!(completed.report.hit_receipts.len(), 8);
    super::assert_native_replay(&completed);
}

#[test]
fn linko_skill_blocks_switching_through_selection_and_xiaozhen_recovery() {
    let result = run_source(
        "options stop=victory crit=fixed;
        linko char lvl=80/80 awakening=[] talent=1,1,1 qte=1;
        sakiri char lvl=80/80 awakening=[] talent=1,1,1 qte=1;
        target hp=100000000 def=0 resist%=0;
        target hp=100000000 def=0 resist%=0; active linko;
        linko skill[sync=\"xiaozhen\"]; sakiri swap; wait(4s);",
    );
    let recovery = 783_425 + 1_884_081 + 148_500;
    assert_eq!(result.request.actions[1].timestamp_us(), recovery);
    let pauses = result.report.timer_pauses.as_ref().unwrap();
    assert_eq!(pauses.len(), 1);
    assert_eq!(pauses[0].start_absolute_us, 783_425);
    assert_eq!(pauses[0].end_absolute_us, 783_425 + 1_782_790 + 148_500);
    super::assert_native_replay(&result);

    let mut request = result.request.clone();
    request.input_time_contexts.clear();
    for time in [0, 783_424, recovery - 1] {
        request.actions[1].set_timestamp_us(time);
        let report = run_game_scenario_report(&request, &Default::default()).unwrap();
        let rejected = report.rejected_action.unwrap();
        assert!(matches!(
            rejected.reason,
            GameAdmissionReason::Recovery { .. }
        ));
    }
}

#[test]
fn linko_source_switch_uses_qte_and_burst_release_gates() {
    let qte = "options stop=victory crit=fixed;
        sakiri char lvl=80/80 awakening=[] talent=1,1,1 qte=1 start_cycle=100;
        linko char lvl=80/80 awakening=[] talent=1,1,1 qte=1;
        target hp=100000000 def=0 resist%=0; active sakiri; linko swap;";
    for (input, gate) in [("sakiri swap", 1_015_911), ("linko attack", 1_044_023)] {
        let result = run_source(&format!("{qte} {input};"));
        assert_eq!(result.request.actions[1].timestamp_us(), gate + 120_000);
        assert!(result.report.hit_receipts.iter().any(|hit| {
            result
                .report
                .hit_metadata(hit)
                .unwrap()
                .packet
                .damage_effect_id
                == "GE_Player_Radio072_QTE_Damage"
                && hit.time_us == 817_401
        }));
        super::assert_native_replay(&result);
    }

    let burst = run_source(
        "options stop=victory crit=fixed;
        linko char lvl=80/80 awakening=[] talent=1,1,1 qte=1 start_energy=100;
        sakiri char lvl=80/80 awakening=[] talent=1,1,1 qte=1;
        target hp=100000000 def=0 resist%=0;
        target hp=100000000 def=0 resist%=0; active linko;
        linko burst[sync=\"sakiri\"]; sakiri swap;",
    );
    let final_start = 2_800_000 + 1_002_216;
    assert_eq!(
        burst.request.actions[1].timestamp_us(),
        final_start + 2_566_559 + 280_000
    );
    let finisher_hits = burst.report.hit_receipts.iter().filter(|hit| {
        burst
            .report
            .hit_metadata(hit)
            .unwrap()
            .packet
            .damage_effect_id
            == FINISH
            && hit.time_us == final_start + 2_354_017
    });
    assert_eq!(finisher_hits.count(), 2);
    super::assert_native_replay(&burst);
}
