use super::chaos_actions::request;
use super::*;
use crate::simulation::tests::support::make_action;
use serde_json::json;

const SUPPORT_AT: u64 = 31_000_000;
const BURST_AT: u64 = 32_500_000;
const CONTINUE_AT: u64 = BURST_AT + 5_100_000;

fn assert_chaos_continuation_damage(report: &serde_json::Value) {
    assert_eq!(
        report["execution_completed"], true,
        "{} {}",
        report["halt_diagnostic"], report["rejected_action"]
    );
    assert_eq!(report["hits_settled"], 72);
    let receipts = report["hit_receipts"].as_array().unwrap();
    assert_eq!(receipts.len(), 72);
    assert_eq!(receipts[0]["time_us"], 214_573);
    assert_eq!(
        crate::simulation::tests::support::hit_metadata(report, &receipts[65])["packet"]["damage_effect_id"],
        "GE_Player_Chaos_QTE1_Damage"
    );
    assert_eq!(receipts[65]["time_us"], SUPPORT_AT + 704_643);
    assert_eq!(receipts[65]["non_crit_damage"], json!("1300/1"));
    assert_eq!(
        crate::simulation::tests::support::hit_metadata(report, &receipts[66])["packet"]["damage_effect_id"],
        "GE_Player_Chaos_UltraSkill1_Damage"
    );
    assert_eq!(
        crate::simulation::tests::support::hit_metadata(report, &receipts[70])["packet"]["damage_effect_id"],
        "GE_Player_Chaos_UltraSkill2_Damage"
    );
    assert_eq!(receipts[70]["time_us"], BURST_AT + 4_792_259);
    assert_eq!(
        crate::simulation::tests::support::hit_metadata(report, &receipts[71])["packet"]["damage_effect_id"],
        "GE_Player_Chaos_Melee1_Damage_Ultra"
    );
    assert_eq!(receipts[71]["time_us"], CONTINUE_AT + 214_573);
    assert_eq!(receipts[71]["non_crit_damage"], json!("15379/100"));
    let total_damage: ExactFraction = receipts
        .iter()
        .try_fold(ExactFraction::new(0, 1).unwrap(), |acc, receipt| {
            acc.add(
                serde_json::from_value::<ExactFraction>(receipt["non_crit_damage"].clone())
                    .map_err(|err| err.to_string())?,
            )
        })
        .unwrap();
    // Five full A0 chains, then the first three Normals of the sixth.
    // The qualified swap's Stain multiplies Support, all five Burst contacts,
    // and the Dread Echo Normal by 1.30. Warrant also applies after Support.
    assert_eq!(total_damage, ExactFraction::new(3_563_527, 200).unwrap());
}

fn assert_chaos_continuation_energy(report: &serde_json::Value) {
    let ordinary_grants: Vec<_> = report["trace"]
        .as_array()
        .unwrap()
        .iter()
        .filter(|event| event["energy_fanout"]["source"] == "chaos_hit")
        .collect();
    let qte_grants: Vec<_> = report["trace"]
        .as_array()
        .unwrap()
        .iter()
        .filter(|event| event["event_kind"] == "chaos_qte_direct_packet_energy_grant")
        .collect();
    assert_eq!(ordinary_grants.len(), 67);
    assert!(ordinary_grants.iter().all(|event| {
        event["energy_fanout"]["recipients"]
            .as_array()
            .unwrap()
            .len()
            == 3
    }));
    assert_eq!(qte_grants.len(), 1);
    let qte_fanout = &qte_grants[0]["energy_fanout"];
    assert_eq!(qte_fanout["source"], "chaos_hit");
    assert_eq!(qte_fanout["base"], json!("32/5"));
    let qte_recipients = qte_fanout["recipients"].as_array().unwrap();
    assert_eq!(qte_recipients.len(), 3);
    assert_eq!(qte_recipients[0]["energy_before"], 96);
    assert_eq!(qte_recipients[0]["energy_after"], 100);
    assert_eq!(qte_recipients[0]["retained"], 4);
    assert_eq!(qte_recipients[0]["overflow"], 2);
    for (recipient, gross) in [(0, 6), (1, 4), (2, 4)] {
        assert_eq!(
            qte_recipients[recipient]["recipient_actor_index"],
            recipient
        );
        assert_eq!(qte_recipients[recipient]["gross"], gross);
    }
    assert_eq!(report["final_actor_states"][0]["spent_energy"], 100);
    assert_eq!(report["final_actor_states"][0]["energy"], 1);
    assert_eq!(report["final_actor_states"][1]["energy"], 62);
    assert_eq!(report["final_actor_states"][2]["energy"], 62);
}

#[test]
fn chaos_zero_start_qte_burst_and_normal_continuation_reconciles_damage_and_energy() {
    // The qualified Psyche-to-Lakshana entry supplies the last 6.4 Charge.
    let mut req = request();
    req.actors[0].talent_levels = Some([1; 3]);
    req.actors[0].initial_energy = 0;
    req.actors[0].energy_capacity = 100;
    req.actors[0].purchased_qte_level = Some(1);
    req.actors[0].cycle_gain_efficiency = Ratio::zero();
    for (slot, id) in [(1, "character:1042"), (2, "character:1003")] {
        let mut ally = req.actors[0].clone();
        ally.slot = slot;
        ally.character_id = id.into();
        ally.initial_cycle = if slot == 1 { 100 } else { 0 };
        req.actors.push(ally);
    }

    req.actions.clear();
    let mut time = 0;
    for _ in 0..6 {
        super::chaos_crime::chain(&mut req, &mut time);
    }
    req.actions.truncate(28);
    req.actions.extend([
        super::support::switch(29_200_000, 1),
        super::support::switch(SUPPORT_AT, 0),
        make_action(
            BURST_AT,
            0,
            "GA_Chaos071_UltraSkill",
            "GE_Player_Chaos_UltraSkill1_Damage",
            100,
            0,
        ),
        make_action(
            CONTINUE_AT,
            0,
            "GA_Chaos071_Melee",
            "GE_Player_Chaos_Melee1_Damage",
            0,
            0,
        ),
    ]);
    req.relative_duration_us = 45_000_000;
    let report = run_game_scenario(&req, &ExecutionLimits::default()).unwrap();
    assert_chaos_continuation_damage(&report);
    assert_chaos_continuation_energy(&report);
}
