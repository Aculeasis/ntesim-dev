use super::*;
use crate::simulation::PlayerInput;
use crate::simulation::tests::support::run_completed;
use serde_json::json;

fn reaction_actor(
    req: &mut GameScenarioRequest,
    slot: usize,
    character_id: &str,
    cycle: u64,
    lvl: u32,
) {
    let mut base = req.actors[0].clone();
    base.slot = slot;
    base.character_id = character_id.into();
    base.character_level = lvl;
    base.character_max_level = Some(lvl);
    base.awakening = ntesim_data::AwakeningSelection::prefix(0);
    base.talent_levels = Some([1, 1, 1]);
    base.purchased_qte_level = Some(1);
    base.initial_energy = 0;
    base.energy_capacity = 100;
    base.initial_cycle = cycle;
    base.initial_resources = Default::default();
    base.static_stats.base_atk = 1000;
    base.static_stats.atk = Ratio {
        numerator: 1000,
        denominator: 1,
    };
    base.static_stats.damage_bonus = Ratio::zero();
    base.static_stats.elemental_bonus = Ratio::zero();
    base.static_stats.elemental_bonuses.clear();
    base.static_stats.crit_rate = Ratio::zero();
    base.weapon_id.clear();
    base.set_id = None;
    base.gear_procs.clear();
    while req.actors.len() <= slot {
        req.actors.push(base.clone());
    }
    req.actors[slot] = base;
}

use crate::simulation::tests::support::switch;

fn dsl_run(script: &str) -> crate::simulation::SourceScenarioReport {
    crate::simulation::PreparedSourceScenario::new(script, Default::default(), &Default::default())
        .unwrap()
        .run(42)
        .unwrap()
}

#[test]
fn shinku_defiant_spirit_ignores_charge_efficiency_and_ordinary_ally_hits() {
    // Off-field ally attacks grant 0 Defiant Spirit; Shinku's own hits (Normal = 18,
    // Skill = 5, Watch = 3.75, QTE = 5.3) are unscaled by ce%=1 (CE = 2.0).
    let result = dsl_run(
        "options stop=victory crit=fixed;
        shinku char lvl=80/80 awakening=0 talent=1,1,1 qte=1 start_energy=0;
        shinku add stats ce%=1;
        mint char lvl=80/80 awakening=0 talent=1,1,1 qte=1 start_energy=0 start_cycle=0;
        target hp=100000000 def=0 resist%=0;
        active mint;
        mint attack:5;
        if .shinku.energy!=0 {let assertion_failure=1/0;}
        shinku swap;
        if .shinku.energy!=0 {let assertion_failure=1/0;}
        shinku attack:5;
        if .shinku.energy!=18 {let assertion_failure=1/0;}
        shinku skill;
        if .shinku.energy!=23 {let assertion_failure=1/0;}
        wait(2.5);
        while .shinku.res.menacing_gaze < 1 { wait(0.1); }
        if .shinku.res.menacing_gaze!=1 {let assertion_failure=1/0;}
        shinku attack;
        // Normal(18) + Skill(5) + Watch(3.75) + Melee1_1(0.76 * 45/44) = 27 + 29/55.
        if .shinku.energy!=27 {let assertion_failure=1/0;}",
    );
    assert!(
        result.report.success && result.report.execution_completed,
        "{:?}; {:?}",
        result.diagnostic,
        result.report.halt_diagnostic
    );
    assert_eq!(
        serde_json::to_value(&result.report).unwrap()["final_actor_states"][0]["charge_remainder"],
        "29/55"
    );
    // Verify QTE grants exact 5.3 = 53/10 Defiant Spirit, even with ce%=1.
    let mut qte_req = request();
    qte_req.actors[0].initial_energy = 0;
    qte_req.actors[0]
        .gear_procs
        .push(crate::simulation::GearProcConfig::ChargeEfficiency {
            multiplier: Ratio {
                numerator: 2,
                denominator: 1,
            },
        });
    qte_req.actions = vec![make_action(
        0,
        0,
        "GA_Shinku_QTE",
        "GE_Player_Shinku_QTE_Damage",
        0,
        0,
    )];
    let qte_report = run_game_scenario(&qte_req, &ExecutionLimits::default()).unwrap();
    assert_eq!(qte_report["execution_completed"], true, "{qte_report}");
    assert_eq!(qte_report["final_actor_states"][0]["energy"], 5);
    assert_eq!(
        qte_report["final_actor_states"][0]["charge_remainder"],
        "3/10"
    );
    // Burst must reject when Defiant Spirit < 60.
    let reject = dsl_run(
        "options stop=victory crit=fixed;
        shinku char lvl=80/80 awakening=0 talent=1,1,1 qte=1 start_energy=59;
        target hp=100000000 def=0 resist%=0;
        active shinku;
        shinku burst;",
    );
    assert!(!reject.report.execution_completed);
    let diag = reject.diagnostic.expect("burst admission rejection");
    assert!(
        diag.message.contains("energy") || diag.message.contains("60"),
        "unexpected rejection: {diag:?}"
    );
}

#[test]
fn shinku_two_gaze_skills_fund_support_while_spirit_remains_below_burst_cost() {
    let result = dsl_run(
        "options stop=victory crit=fixed;
        shinku char lvl=80/80 awakening=[] talent=1,1,1 qte=1 start_energy=0 start_cycle=0;
        mint char lvl=80/80 awakening=[] talent=1,1,1 qte=1 start_cycle=0;
        target hp=100000000 def=0 resist%=0; active shinku;
        set shinku.res.menacing_gaze = 8;
        shinku skill;
        if .shinku.energy!=35 || .shinku.res.cycle!=64 {let fail=1/0;}
        wait_until(3);
        set shinku.res.menacing_gaze = 5;
        shinku skill;
        if .shinku.energy!=58 || .shinku.burst.ready || .shinku.res.cycle!=100 {let fail=1/0;}
        mint swap;",
    );
    assert!(result.report.success, "{:?}", result.diagnostic);
    let cycle = result.report.final_actor_states[0].cycle.as_ref().unwrap();
    assert_eq!((cycle.granted, cycle.overflow, cycle.spent), (111, 11, 100));
    assert_eq!(cycle.carry, ExactFraction::new(3, 20).unwrap());
    super::super::assert_native_replay(&result);
}

#[test]
fn shinku_charge_team_can_cast_five_scarlet_descents_during_one_stance() {
    let result = dsl_run(
        "options stop=victory crit=fixed;
        hathor char lvl=80/80 awakening=[] talent=1,1,1 qte=1 start_cycle=100;
        shinku char lvl=80/80 awakening=[] talent=1,1,1 qte=1 start_energy=60 start_cycle=100;
        iroi char lvl=80/80 awakening=[] talent=1,1,1 qte=1 start_cycle=0;
        elyms char lvl=80/80 awakening=[] talent=1,1,1 qte=1;
        target hp=100000000 def=0 resist%=0; active hathor;
        shinku swap;
        iroi swap;
        shinku swap;
        set shinku.res.menacing_gaze = 8;
        shinku burst;
        if .shinku.res.fading_reason!=12 {let fail=1/0;}
        # Elyms refreshes Remora for Iroi's copied pistils after the original Bud ends.
        repeat 5 {
            while !.shinku.skill.ready && .shinku.surging_crimson.active {
                shinku attack;
            }
            if !.shinku.surging_crimson.active {let fail=1/0;}
            shinku skill;
        }",
    );
    let descent_times = result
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
                == "GE_Player_Shinku_Skill1_Rage_Damage"
        })
        .map(|hit| hit.time_us)
        .collect::<Vec<_>>();
    assert_eq!(
        descent_times.len(),
        5,
        "{:?}; hit times: {descent_times:?}",
        result.diagnostic
    );
    assert!(result.report.success, "{:?}", result.diagnostic);
    super::super::assert_native_replay(&result);
}

#[test]
fn shinku_descent_can_repeat_before_three_seconds_but_never_a_sixth_time() {
    let script = "options stop=victory crit=fixed;
        shinku char lvl=80/80 awakening=[] talent=1,1,1 qte=1 start_energy=60;
        target hp=100000000 def=0 resist%=0; active shinku;
        shinku skill;
        if .shinku.skill.ready || .shinku.skill.cd+.time!=3 {let fail=1/0;}
        set shinku.res.menacing_gaze = 8;
        shinku burst;
        repeat 5 {
            if !.shinku.skill.ready || .shinku.skill.cd {let fail=1/0;}
            let last=.time;
            shinku skill;
            if .shinku.res.fading_reason || .shinku.skill.ready || .shinku.skill.cd {let fail=1/0;}
            set shinku.res.menacing_gaze = 4;
            shinku attack;
            if .time-last>=3 || .shinku.res.fading_reason!=12 {let fail=1/0;}
        }
        if !.shinku.surging_crimson.active || .shinku.res.crimson_judgment!=3
            || .shinku.skill.ready || .shinku.skill.cd {let fail=1/0;}";
    let result = dsl_run(script);
    assert!(result.report.success, "{:?}", result.diagnostic);
    super::super::assert_native_replay(&result);
    let rejected = dsl_run(&format!("{script} shinku skill;"));
    let diag = rejected.diagnostic.expect("sixth Descent rejected");
    assert!(diag.message.contains("maximum 5 casts"), "{diag:?}");
}

#[test]
fn shinku_source_replay_rejects_scarlet_descent_outside_the_stance() {
    let result = dsl_run(
        "options stop=victory crit=fixed;
        shinku char lvl=80/80 awakening=0 talent=1,1,1 qte=1;
        target hp=100000000 def=0 resist%=0; active shinku;
        shinku skill;
        set shinku.res.menacing_gaze = 8;
        shinku burst;
        shinku skill;",
    );
    assert!(result.report.success, "{:?}", result.diagnostic);
    let mut request = result.request;
    let mut descent = request.actions.last().unwrap().clone();
    descent.set_timestamp_us(0);
    request.actions[0] = descent;
    let replay =
        crate::simulation::run_game_scenario_report(&request, &Default::default()).unwrap();
    assert_eq!(replay.rejected_action.unwrap().command_index, 0);
    assert!(replay.halt_diagnostic.unwrap().contains("current stance"));
}

#[test]
fn shinku_fourth_descent_cannot_refill_a_spent_judgment() {
    let result = dsl_run(
        "options stop=victory crit=fixed;
        shinku char lvl=80/80 awakening=[] talent=1,1,1 qte=1 start_energy=60;
        target hp=100000000 def=0 resist%=0; active shinku;
        set shinku.res.menacing_gaze = 8;
        shinku burst;
        let stance_start=.time;
        shinku skill;
        set shinku.res.menacing_gaze = 4;
        shinku attack;
        wait(stance_start+3.1-.time);
        shinku skill;
        set shinku.res.menacing_gaze = 4;
        shinku attack;
        wait(stance_start+6.2-.time);
        shinku skill;
        set shinku.res.menacing_gaze = 4;
        shinku attack;
        wait(stance_start+9.05-.time);
        shinku burst;
        if .shinku.res.crimson_judgment!=2 {let fail=1/0;}
        shinku skill;
        if .shinku.res.crimson_judgment!=2 {let fail=1/0;}",
    );
    assert!(result.report.success, "{:?}", result.diagnostic);
}

#[test]
fn shinku_tidal_assault_scarlet_descent_cost_and_verdict_end_of_stance() {
    let result = dsl_run(
        "options stop=victory crit=fixed;
        shinku char lvl=80/80 awakening=5 talent=8,8,8 qte=8 start_energy=60;
        target hp=100000000 def=0 resist%=0;
        active shinku;
        shinku burst;
        if !.shinku.surging_crimson.active || .shinku.energy!=0 {let assertion_failure=1/0;}
        // 5 stages of Tidal Assault fill Fading Reason cleanly to 12.
        shinku attack:5;
        if .shinku.res.fading_reason!=12 {let assertion_failure=1/0;}
        shinku skill;
        if .shinku.res.fading_reason!=0 || .shinku.res.crimson_judgment!=1 {let assertion_failure=1/0;}
        if .shinku.burst.ready || .shinku.burst.cd!=.shinku.mods.surging_crimson-4 {let fail=1/0;}
        wait(.shinku.burst.cd-0.000001);
        if .shinku.burst.ready || .shinku.burst.cd!=0.000001 {let fail=1/0;}
        wait(0.000001);
        if !.shinku.burst.ready || .shinku.burst.cd {let fail=1/0;}
        shinku burst;
        if .shinku.res.crimson_judgment!=0 || !.shinku.surging_crimson.active {let assertion_failure=1/0;}
        shinku burst;
        // Immediately after Verdict settles, Surging Crimson and A5 DEF are cleared.
        if .shinku.surging_crimson.active || .shinku.mods.surging_crimson!=0 {let assertion_failure=1/0;}",
    );
    assert!(
        result.report.success && result.report.execution_completed,
        "{:?}; {:?}",
        result.diagnostic,
        result.report.halt_diagnostic
    );
    let report = serde_json::to_value(&result.report).unwrap();
    let hits = report["hit_receipts"].as_array().unwrap();
    let verdict_flurry = hits
        .iter()
        .find(|h| crate::simulation::tests::support::hit_metadata(&report, h)["packet"]["damage_effect_id"] == "GE_Player_Shinku_UltraSkill_Rage_Damage")
        .expect("Verdict flurry hit");
    // Lv9 UltraSkill_Rage (370/1000) * 636 ATK * (1 + 0.30 Surging Crimson + 0.30 R3 + 0.50 Passive 2 = 21/10)
    // * (12/11 A2 -10% Cosmos RES) = 741258/1375!
    assert_eq!(verdict_flurry["scaling_rate"], json!("37/100"));
    assert_eq!(verdict_flurry["non_crit_damage"], json!("741258/1375"));

    for (id, count, period) in [
        ("GE_Player_Shinku_UltraSkillPre_Rage_Damage", 4, 60_000),
        ("GE_Player_Shinku_UltraSkill_Rage_Damage", 10, 100_000),
    ] {
        let times: Vec<_> = result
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
                    == id
            })
            .map(|hit| hit.time_us)
            .collect();
        assert_eq!(times.len(), count);
        assert!(times.windows(2).all(|pair| pair[1] - pair[0] == period));
    }
    crate::simulation::tests::assert_native_replay(&result);

    // The second input lacks Fading Reason even though no timer is running.
    let resource_reject = dsl_run(
        "options stop=victory crit=fixed;
        shinku char lvl=80/80 awakening=0 talent=1,1,1 qte=1 start_energy=60;
        target hp=100000000 def=0 resist%=0;
        active shinku;
        shinku burst;
        shinku attack:5;
        shinku skill;
        if .shinku.skill.ready || .shinku.skill.cd {let fail=1/0;}
        shinku skill;",
    );
    assert!(!resource_reject.report.execution_completed);
    let diag = resource_reject
        .diagnostic
        .expect("Scarlet Descent resource rejection");
    assert!(diag.message.contains("12 Fading Reason"), "{diag:?}");
}

#[test]
fn lone_stride_survives_switch_but_is_canceled_on_defeat() {
    for (switch, incoming, expected_hits) in [
        ("hathor swap;", "", 1),
        ("", "incoming shinku at=4800ms damage=99999;", 0),
        ("hathor swap;", "incoming shinku at=4800ms damage=99999;", 0),
    ] {
        let result = dsl_run(&format!(
            "options duration=6 crit=fixed;
            hathor char lvl=80/80 awakening=[] talent=1,1,1 qte=1 start_cycle=100;
            shinku char lvl=80/80 awakening=[] talent=1,1,1 qte=1 start_energy=0 start_cycle=100;
            iroi char lvl=80/80 awakening=[] talent=1,1,1 qte=1;
            target hp=100000000 def=0 resist%=0; active hathor;
            {incoming}
            shinku swap; iroi swap; shinku swap;
            wait_until(4.7); {switch} wait(.duration);"
        ));
        let report = &result.report;
        assert!(report.success, "{:?}", result.diagnostic);
        assert!(
            report
                .trace
                .iter()
                .any(|e| e.event_kind == "shinku_passive1_back_charge" && e.time_us == 4_637_430)
        );
        let hits = report.hit_receipts.iter().filter(|hit| {
            report.hit_metadata(hit).unwrap().packet.damage_effect_id
                == "GE_Player_Shinku_ReactionAOE_Damage"
        });
        assert_eq!(hits.count(), expected_hits);
        super::super::assert_native_replay(&result);
    }
}

#[test]
fn lone_stride_waits_through_burst_and_credits_the_stance_at_impact() {
    let result = dsl_run(
        "options duration=7 crit=fixed;
        hathor char lvl=80/80 awakening=[] talent=1,1,1 qte=1 start_cycle=100;
        shinku char lvl=80/80 awakening=[] talent=1,1,1 qte=1 start_energy=60 start_cycle=100;
        iroi char lvl=80/80 awakening=[] talent=1,1,1 qte=1;
        target hp=100000000 def=0 resist%=0; active hathor;
        shinku swap; iroi swap; shinku swap;
        wait_until(4.8); shinku burst;
        wait_until(12.387426);
        if .shinku.res.fading_reason!=7.5 {let fail=1/0;}
        wait_until(12.387428);
        if .shinku.res.fading_reason!=12 {let fail=1/0;}
        wait(.duration);",
    );
    assert!(result.report.success, "{:?}", result.diagnostic);
    // The first flower connects at World 4.637430. The Q cinematic suspends the cue.
    let hit = result
        .report
        .hit_receipts
        .iter()
        .find(|h| {
            result
                .report
                .hit_metadata(h)
                .unwrap()
                .packet
                .damage_effect_id
                == "GE_Player_Shinku_ReactionAOE_Damage"
        })
        .unwrap();
    assert_eq!(hit.time_us, 5_137_430 + 7_249_997);
    super::super::assert_native_replay(&result);
}

#[test]
fn shinku_passive1_lone_stride_back_charge_aoe_and_atk_stacks() {
    // Two dummies, one Charge and two recipients of Back Charge.
    // BT >= 2 Shinku: BackChargeMul = 1.0 grants 10 energy to living off-field teammates,
    // emits ReactionAOE across both dummies once per 1.0s ICD, and applies +5% ATK stacks (max 10).
    let mut req = crate::simulation::tests::research_request();
    req.targets[0].resistance = Ratio::zero();
    req.action_metadata.clear();
    let mut target2 = req.targets[0].clone();
    target2.target_index = 1;
    req.targets.push(target2);
    reaction_actor(&mut req, 0, "character:1008", 100, 80); // Skia (Lakshana)
    reaction_actor(&mut req, 1, "character:1019", 0, 80); // Mint (Nature, no QTE into Shinku)
    reaction_actor(&mut req, 2, "character:1076", 100, 80); // Shinku (Cosmos, BT 5 >= 2)
    req.actors[2].talent_levels = Some([8, 1, 1]); // Normal Lv8 -> ReactionAOE 685.5%
    req.active_actor_index = 0;
    // Remora entry commits Shinku's QTE. Its direct switch prohibition outlasts the hit and ability gate.
    req.actions = vec![switch(0, 2), switch(1_353_038, 1), switch(3_006_277, 2)];
    req.relative_duration_us = 10_000_000;
    let locked = run_game_scenario(&req, &ExecutionLimits::default()).unwrap();
    assert_eq!(locked["execution_completed"], false);
    assert_eq!(locked["rejected_action"]["reason"]["until_us"], 1_353_039);

    // Mint triggers Blossom at the legal boundary. Return to Shinku before Charge lands.
    req.actions[1] = switch(1_353_039, 1);

    let report = run_completed(&req);
    let qte_hit = report["hit_receipts"]
        .as_array()
        .unwrap()
        .iter()
        .find(|hit| crate::simulation::tests::support::hit_metadata(&report, hit)["packet"]["damage_effect_id"] == "GE_Player_Shinku_QTE_Damage")
        .expect("Shinku QTE hit");
    assert_eq!(qte_hit["time_us"], 749_846);
    let aoe_hits: Vec<_> = report["hit_receipts"]
        .as_array()
        .unwrap()
        .iter()
        .filter(|h| crate::simulation::tests::support::hit_metadata(&report, h)["packet"]["damage_effect_id"] == "GE_Player_Shinku_ReactionAOE_Damage")
        .collect();
    // 2 living targets hit cleanly on the first Charge while Shinku is active.
    assert_eq!(aoe_hits.len(), 2);
    assert_eq!(aoe_hits[0]["target_index"], 0);
    assert_eq!(aoe_hits[1]["target_index"], 1);
    // Lv8 ReactionAOE = 6.855 ATK, +5% ATK stack (1 stack active -> 1050 ATK),
    // target defense=1080 -> 1/2 DEF, resistance=0 -> 1050 * 6.855 * 1/2 = 28791/8!
    assert_eq!(aoe_hits[0]["non_crit_damage"], json!("28791/8"));

    // Verify BackChargeMul = 1.0 granted off-field Charge energy to Skia and Mint,
    // and ReactionAOE (ChargeAdd = 10.0, shared energy group) distributed 0.6x = 6 once (not per target).
    let back_charge_times: Vec<_> = report["trace"]
        .as_array()
        .unwrap()
        .iter()
        .filter(|e| e["event_kind"] == "shinku_passive1_back_charge")
        .map(|e| e["time_us"].as_u64().unwrap())
        .collect();
    assert_eq!(back_charge_times.len(), 2);
    let charge = back_charge_times[0];
    assert_eq!(back_charge_times[1], charge);
    assert!(
        aoe_hits
            .iter()
            .all(|hit| hit["time_us"] == charge + 500_000)
    );
    let mut before_hit = req.clone();
    before_hit.relative_duration_us = charge + 499_999;
    let pending = run_completed(&before_hit);
    assert_eq!(pending["final_actor_states"][2]["energy"], 5);
    assert!(
        crate::simulation::tests::support::final_buffs(&pending)
            .iter()
            .any(|buff| buff["id"] == "shinku.lone_stride_atk" && buff["stacks"] == 1)
    );
    // Skia and Mint get 3 from Shinku's Support, 10 from Back Charge and
    // 6 from ReactionAOE. Mint's Support adds 8.4 to herself and 5.04 to peers.
    assert_eq!(report["final_actor_states"][0]["energy"], 24);
    assert_eq!(report["final_actor_states"][1]["energy"], 27);
    // Shinku receives 5.3 from her Support and 10 from ReactionAOE.
    assert_eq!(report["final_actor_states"][2]["energy"], 15);
    assert_eq!(report["final_actor_states"][2]["charge_remainder"], "3/10");

    // Breakthrough < 2 (level 1/20): neither BackChargeMul nor ReactionAOE/ATK buff triggers.
    let mut low_bt = req.clone();
    reaction_actor(&mut low_bt, 2, "character:1076", 100, 1);
    low_bt.actors[2].character_max_level = Some(20);
    let low_report = run_game_scenario(&low_bt, &ExecutionLimits::default()).unwrap();
    assert_eq!(low_report["execution_completed"], true);
    let low_aoe = low_report["hit_receipts"]
        .as_array()
        .unwrap()
        .iter()
        .filter(|h| crate::simulation::tests::support::hit_metadata(&low_report, h)["packet"]["damage_effect_id"] == "GE_Player_Shinku_ReactionAOE_Damage")
        .count();
    assert_eq!(low_aoe, 0);
    assert_eq!(low_report["final_actor_states"][0]["energy"], 8);
    assert_eq!(low_report["final_actor_states"][1]["energy"], 11);
    assert_eq!(low_report["final_actor_states"][2]["energy"], 5);
}

#[test]
fn shinku_passive2_wrathscale_applies_only_bt4_and_non_boss() {
    for (lvl, is_boss, expected_num, expected_den) in [
        // Lv80/80 (BT 5 >= 4), non-boss: +30% Surging Crimson + +50% Wrathscale = 9/5 -> 185 * 9 / 10
        (80, false, 333, 2),
        // Lv80/80 (BT 5 >= 4), boss: +30% Surging Crimson only -> 185 * 13 / 20 = 481/4
        (80, true, 481, 4),
        // Lv40/40 (BT < 4), non-boss: +30% Surging Crimson only; level DEF = 140/(140+180) = 7/16 -> 3367/32
        (40, false, 3367, 32),
    ] {
        let mut req = request();
        req.actors[0].character_level = lvl;
        req.actors[0].character_max_level = Some(lvl);
        req.actors[0].purchased_qte_level = Some(1);
        req.actors[0].initial_energy = 60;
        req.targets[0].is_boss = is_boss;
        req.actions = vec![make_action(
            0,
            0,
            "GA_Shinku_UltraSkill",
            "GE_Player_Shinku_UltraSkill1_Damage",
            0,
            20_000_000,
        )];
        let report = run_game_scenario(&req, &ExecutionLimits::default()).unwrap();
        assert_eq!(report["execution_completed"], true);
        assert_eq!(
            report["hit_receipts"][0]["non_crit_damage"],
            fraction_json(expected_num, expected_den),
            "lvl={lvl} is_boss={is_boss}"
        );
    }
}

#[test]
fn shinku_instant_strike_adds_stacks_to_damage_and_cycle_but_has_fixed_break() {
    let cases = [
        (0, None, 8, 70),
        (1, Some(3998), 21, 20),
        (5, Some(11994), 46, 20),
        (8, Some(17991), 64, 95),
    ];
    for (stacks, expected_milli, whole, hundredths) in cases {
        let result = dsl_run(&format!(
            "options stop=victory crit=fixed;
            shinku char lvl=80/80 awakening=[] talent=10,1,1 qte=1;
            target hp=100000000 def=0 resist%=0 break_gauge=50 broken_duration=1; active shinku;
            set shinku.res.menacing_gaze = {stacks};
            shinku skill;"
        ));
        assert!(result.report.success, "{:?}", result.diagnostic);
        let mut rates = result.report.hit_receipts.iter().filter_map(|hit| {
            let packet = &result.report.hit_metadata(hit).unwrap().packet;
            (packet.damage_effect_id == "GE_Player_Shinku_Watch_Damage")
                .then(|| ExactFraction::from_ratio(hit.scaling_rate).unwrap())
        });
        assert_eq!(
            rates.next(),
            expected_milli.map(|rate| ExactFraction::new(rate, 1000).unwrap()),
            "stacks={stacks}"
        );
        assert_eq!(rates.next(), None);
        let cycle = result.report.final_actor_states[0].cycle.as_ref().unwrap();
        assert_eq!(cycle.current, whole);
        assert_eq!(cycle.carry, ExactFraction::new(hundredths, 100).unwrap());
        // The three Skill packets remove 0.999 before the optional 1.0 from Watch.
        let target = &result.report.final_target_states[0];
        let remaining = if stacks == 0 { 49_001 } else { 48_001 };
        assert_eq!(
            target.break_state.as_ref().unwrap().gauge,
            ExactFraction::new(remaining, 1000).unwrap()
        );
    }
}

#[test]
fn shinku_gaze_preserves_world_phase_across_switches() {
    for (awakening, rotation) in [
        // The opening cinematic consumes no idle time. Missed A0 ticks earn nothing.
        (
            0,
            "active mint;
            mint burst;
            wait(4.75-.time);
            if .shinku.menacing_gaze.active || .shinku.res.menacing_gaze {let fail=1/0;}
            shinku swap;
            if !.shinku.menacing_gaze.active || .shinku.res.menacing_gaze {let fail=1/0;}
            wait(0.249999);
            if .shinku.res.menacing_gaze {let fail=1/0;}
            wait(0.000001);
            if .shinku.res.menacing_gaze!=1 {let fail=1/0;}
            wait(1);
            if .shinku.res.menacing_gaze!=2 {let fail=1/0;}",
        ),
        // The cast shifts the phase. The old activation and the re-entry timer must not double tick.
        (
            0,
            "active shinku;
            wait(0.25);
            shinku skill;
            mint swap;
            wait_until(1.75);
            shinku swap;
            wait_until(2.249999);
            if .shinku.menacing_gaze.active {let fail=1/0;}
            wait_until(2.25);
            if !.shinku.menacing_gaze.active {let fail=1/0;}
            wait_until(3.249999);
            if .shinku.res.menacing_gaze {let fail=1/0;}
            wait_until(3.25);
            if .shinku.res.menacing_gaze!=1 {let fail=1/0;}",
        ),
        // The cap stops scheduled ticks. Entry exactly on a boundary waits a full period.
        (
            0,
            "active shinku;
            wait(10.5);
            if .shinku.res.menacing_gaze!=8 {let fail=1/0;}
            mint swap;
            wait_until(12);
            shinku swap;
            if !.shinku.menacing_gaze.active || .shinku.res.menacing_gaze {let fail=1/0;}
            wait_until(13);
            if .shinku.res.menacing_gaze!=1 {let fail=1/0;}",
        ),
        (
            3,
            "active mint;
            wait(4);
            if !.shinku.menacing_gaze.active || .shinku.res.menacing_gaze!=2 {let fail=1/0;}
            shinku swap;
            wait(1);
            if .shinku.res.menacing_gaze!=3 {let fail=1/0;}",
        ),
    ] {
        let result = dsl_run(&format!(
            "options stop=victory crit=fixed;
            shinku char lvl=80/80 awakening={awakening} talent=1,1,1 qte=1;
            mint char lvl=80/80 awakening=0 talent=1,1,1 qte=1 start_energy=100;
            target hp=100000000 def=0 resist%=0;
            {rotation}"
        ));
        assert!(
            result.report.success && result.report.execution_completed,
            "{rotation}\n{:?} {:?}",
            result.diagnostic,
            result.report.halt_diagnostic
        );
    }
}

#[test]
fn shinku_passive3_menacing_gaze_critical_dodge_a3_and_a4_watch_ex() {
    // 1. A0: 2s idle -> Menacing Gaze active -> 3 ticks + 1 Critical Dodge = 4 stacks.
    // Switching off-field clears A0 stacks.
    let mut a0_req = request();
    a0_req.actors[0].initial_energy = 0;
    a0_req.combat_stamina = Some(crate::simulation::CombatStaminaProfile {
        capacity: Ratio {
            numerator: 200,
            denominator: 1,
        },
        initial: Ratio {
            numerator: 200,
            denominator: 1,
        },
        use_efficiency: Ratio::one(),
        recovery_rate: Ratio {
            numerator: 10,
            denominator: 1,
        },
    });
    let mut ally = a0_req.actors[0].clone();
    ally.slot = 1;
    ally.character_id = "character:1019".into();
    ally.initial_resources = Default::default();
    a0_req.actors.push(ally);
    a0_req.actions = vec![
        // WatchStart at 2.0s; ticks at 3.0, 4.0, 5.0 -> 3 stacks; Dash(crit) at 5.2s -> 4 stacks.
        GameActionCommand::PlayerInput {
            timestamp_us: 5_200_000,
            actor_index: 0,
            input: PlayerInput::Dash,
            critical_success: true,
        },
        make_action(
            5_800_000,
            0,
            "GA_Shinku_Melee",
            "GE_Player_Shinku_Melee1_1_Damage",
            0,
            0,
        ),
    ];
    let a0_report = run_game_scenario(&a0_req, &ExecutionLimits::default()).unwrap();
    assert_eq!(a0_report["execution_completed"], true, "{a0_report}");
    let watch = a0_report["hit_receipts"]
        .as_array()
        .unwrap()
        .iter()
        .find(|h| crate::simulation::tests::support::hit_metadata(&a0_report, h)["packet"]["damage_effect_id"] == "GE_Player_Shinku_Watch_Damage")
        .expect("Watch hit present");
    // (1 + 4 stacks) * 1.0 Lv1 ATK * 1000 * 1/2 DEF = 2500/1.
    assert_eq!(watch["non_crit_damage"], json!("2500/1"));
    assert_eq!(a0_report["final_actor_states"][0]["cycle"]["current"], 32); // 1.266 + 5 * 6.250
    assert_eq!(a0_report["final_actor_states"][0]["energy"], 15);
    assert_eq!(
        a0_report["final_actor_states"][0]["charge_remainder"],
        "171/220" // 0.76 * 45/44 + 4 * 3.75 = 15 + 171/220
    );

    // 2. A3 retains stacks & ticks off-field; A4 raises cap to 16 and triggers WatchEx at 16 stacks.
    let mut a4_req = request();
    a4_req.actors[0].awakening = ntesim_data::AwakeningSelection::prefix(4);
    let two = Ratio {
        numerator: 2,
        denominator: 1,
    };
    a4_req.actors[0].static_stats.break_efficiency_multiplier = two;
    a4_req.targets[0].break_profile = Some(crate::simulation::GameTargetBreakProfileConfig {
        capacity: two,
        current_gauge: two,
        broken_duration_us: 1_000_000,
        discord_fraction: None,
    });
    let mut ally2 = a4_req.actors[0].clone();
    ally2.slot = 1;
    ally2.character_id = "character:1019".into();
    ally2.awakening = ntesim_data::AwakeningSelection::prefix(0);
    ally2.initial_resources = Default::default();
    a4_req.actors.push(ally2);
    a4_req.actions = vec![
        switch(100_000, 1), // Mint on-field while Shinku keeps ticking off-field via A3!
        switch(18_500_000, 0), // 16 stacks built while off-field [2s + 16s = 18s]
        make_action(
            18_600_000,
            0,
            "GA_Shinku_Melee",
            "GE_Player_Shinku_Melee1_1_Damage",
            0,
            0,
        ),
    ];
    let a4_report = run_game_scenario(&a4_req, &ExecutionLimits::default()).unwrap();
    assert_eq!(a4_report["execution_completed"], true, "{a4_report}");
    let watch_16 = a4_report["hit_receipts"]
        .as_array()
        .unwrap()
        .iter()
        .find(|h| crate::simulation::tests::support::hit_metadata(&a4_report, h)["packet"]["damage_effect_id"] == "GE_Player_Shinku_Watch_Damage")
        .expect("Watch 16-stack hit");
    let watch_ex = a4_report["hit_receipts"]
        .as_array()
        .unwrap()
        .iter()
        .find(|h| crate::simulation::tests::support::hit_metadata(&a4_report, h)["packet"]["damage_effect_id"] == "GE_Player_Shinku_WatchEx_Damage")
        .expect("WatchEx 16-stack A4 hit");
    // A4 has A1 (12% DEF ignore -> 25/47) + R3 (+1 level: Watch Lv2 = 1.08, WatchEx Lv2 = 0.216).
    assert_eq!(watch_16["scaling_rate"], json!("459/25")); // 1.08 * 17 = 18.36
    assert_eq!(watch_ex["scaling_rate"], json!("459/125")); // 0.216 * 17 = 3.672
    assert_eq!(watch_ex["non_crit_damage"], json!("91800/47")); // 1000 * (459/125) * (25/47)
    assert_eq!(a4_report["final_actor_states"][0]["cycle"]["current"], 100);
    let watch_cycle: Vec<_> = a4_report["trace"]
        .as_array()
        .unwrap()
        .iter()
        .filter(|e| e["event_kind"] == "packet_cycle_grant")
        .map(|e| &e["data"]["exact_raw"])
        .collect();
    assert_eq!(watch_cycle, [&json!("633/500"), &json!("425/4")]);
    // At 2x efficiency, Normal removes 0.151 × 2, Watch 0.5 × (2 + 1), WatchEx zero.
    assert_eq!(
        a4_report["final_target_states"][0]["break_state"]["gauge"],
        "99/500"
    );

    // 3. DSL A0 switch clears Menacing Gaze whereas A3 preserves it.
    let swap_check = dsl_run(
        "options stop=victory crit=fixed;
        shinku char lvl=80/80 awakening=0 talent=1,1,1 qte=1;
        mint char lvl=80/80 awakening=0 talent=1,1,1 qte=1;
        target hp=100000000 def=0 resist%=0;
        active shinku;
        wait(4.5);
        if !.shinku.menacing_gaze.active || .shinku.res.menacing_gaze!=2 {let assertion_failure=1/0;}
        mint swap;
        if .shinku.menacing_gaze.active || .shinku.res.menacing_gaze!=0 {let assertion_failure=1/0;}",
    );
    assert!(
        swap_check.report.success && swap_check.report.execution_completed,
        "{:?}",
        swap_check.diagnostic
    );

    // 4. Rage bonus class split: Watch inside Surging Crimson gets +0% without R3 and +30% with R3.
    let watch_rage_a0 = dsl_run(
        "options stop=victory crit=fixed;
        shinku char lvl=80/80 awakening=0 talent=1,1,1 qte=1 start_energy=60;
        target hp=100000000 def=0 resist%=0;
        active shinku;
        shinku burst;
        wait(3.5);
        shinku attack;",
    );
    let watch_rage_r3 = dsl_run(
        "options stop=victory crit=fixed;
        shinku char lvl=80/80 awakening=3 talent=1,1,1 qte=1 start_energy=60;
        target hp=100000000 def=0 resist%=0;
        active shinku;
        shinku burst;
        wait(3.5);
        shinku attack;",
    );
    let watch_damage = |report: &GameScenarioReport| {
        let hit = report
            .hit_receipts
            .iter()
            .find(|hit| {
                report.hit_metadata(hit).unwrap().packet.damage_effect_id
                    == "GE_Player_Shinku_Watch_Damage"
            })
            .unwrap();
        json!(hit.non_crit_damage)
    };
    let r0_hit = watch_damage(&watch_rage_a0.report);
    let r3_hit = watch_damage(&watch_rage_r3.report);
    assert_eq!(r0_hit, json!("1272/1")); // 636 * 2 * 1.0 * (1 + 0% Rage)
    // 636 * 2 * 1.08 (Lv2) * (1 + 0.30 R3 Rage) * (12/11 A2 -10% Cosmos RES)
    assert_eq!(r3_hit, json!("2678832/1375"));
}

#[test]
fn shinku_a5_def_percent_in_surging_crimson_and_scarlet_descent_heal() {
    let mid_surge = dsl_run(
        "options stop=victory crit=fixed;
        shinku char lvl=80/80 awakening=5 talent=1,1,1 qte=1 start_energy=60 start_hp=1000;
        target hp=100000000 def=0 resist%=0;
        active shinku;
        shinku burst;",
    );
    assert!(
        mid_surge.report.execution_completed,
        "{:?}; {:?}",
        mid_surge.diagnostic, mid_surge.report.halt_diagnostic
    );
    let mid_report = serde_json::to_value(&mid_surge.report).unwrap();
    let a5_buff = crate::simulation::tests::support::final_buffs(&mid_report)
        .into_iter()
        .find(|b| b["id"] == "shinku.a5_def")
        .expect("shinku.a5_def active during Surging Crimson");
    assert_eq!(a5_buff["stat_modifiers"]["def_percent"], json!("1/2"));

    let source = "options stop=victory crit=fixed;
        shinku char lvl=80/80 awakening=5 talent=1,1,1 qte=1 start_energy=60 start_hp=1000;
        mint char lvl=80/80 awakening=0 talent=1,1,1 qte=1;
        target hp=100000000 def=0 resist%=0;
        active shinku;
        shinku burst;
        shinku attack:5;
        shinku skill;
        mint swap; wait(1);";
    let result = dsl_run(source);
    assert!(
        result.report.success && result.report.execution_completed,
        "{:?}; {:?}",
        result.diagnostic,
        result.report.halt_diagnostic
    );
    let report = serde_json::to_value(&result.report).unwrap();
    // Scarlet Descent healed 3.0 * BaseATK!
    let heals = report["healing_receipts"].as_array().unwrap();
    assert_eq!(heals.len(), 1);
    let a5_heal = report["trace"]
        .as_array()
        .unwrap()
        .iter()
        .find(|e| e["event_kind"] == "shinku_a5_scarlet_descent_heal")
        .expect("A5 heal trace present");
    assert_eq!(a5_heal["data"]["gross"], heals[0]["gross"]);
    let second = result.request.actions[6].timestamp_us() + 666_714;
    assert_eq!(a5_heal["time_us"], second);
    super::super::assert_native_replay(&result);
    let interrupted = dsl_run(&source.replace(
        "active shinku;",
        &format!("interrupt shinku at={}us; active shinku;", second - 1),
    ));
    crate::simulation::tests::support::assert_completed_source(&interrupted);
    assert_eq!(
        interrupted.report.interrupt_receipts[0].cancelled_hit_deliveries,
        1
    );
    assert!(interrupted.report.healing_receipts.is_empty());
    // mint swap cleared Surging Crimson & shinku.a5_def buff.
    assert!(
        !crate::simulation::tests::support::final_buffs(&report)
            .iter()
            .any(|b| b["id"] == "shinku.a5_def")
    );
}
