use super::*;
use crate::characters::blackbird::bird::PACKET;
use serde_json::{Value, json};

pub(super) fn request(times: &[u64]) -> GameScenarioRequest {
    let mut req = super::blackbird_actions::request();
    req.relative_duration_us = 20_000_000;
    req.actors[0].initial_energy = 0;
    req.actors[0].initial_cycle = 0;
    req.actors[0].cycle_gain_efficiency = Ratio::zero();
    let mut ally = req.actors[0].clone();
    ally.character_id = "character:1023".into();
    ally.slot = 1;
    req.actors.push(ally);
    for target_index in 1..3 {
        let mut target = req.targets[0].clone();
        target.target_index = target_index;
        req.targets.push(target);
    }
    for target in &mut req.targets {
        target.hp_current = 100_000_000;
        target.hp_max = 100_000_000;
    }
    req.actions = vec![
        super::blackbird_actions::skill(0),
        super::support::switch(1_500_000, 1),
    ];
    for &time in times {
        req.actions.push(GameActionCommand::InvokeAbility {
            timestamp_us: time,
            actor_index: 1,
            ability_id: "GA_Cang_Melee".into(),
            array_index: 0,
            damage_effect_id: "GE_Player_Cang_Melee1_Damage".into(),
            atk_rate: Ratio::one(),
            scaling_stat: crate::simulation::NativeScalingStat::Atk,
            energy_cost: 0,
            recovery_us: 0,
            cooldown_us: 0,
            hit_delay_us: 0,
        });
    }
    req
}

fn birds(report: &Value) -> Vec<&Value> {
    report["hit_receipts"]
        .as_array()
        .unwrap()
        .iter()
        .filter(|h| {
            crate::simulation::tests::support::hit_metadata(report, h)["packet"]["damage_effect_id"]
                == PACKET
        })
        .collect()
}
use crate::simulation::tests::support::run_json as run;

#[test]
fn blackbird_bird_has_one_shared_five_count_inclusive_icd_full_aoe_and_real_causes() {
    let req = request(&[
        2_000_000, 4_200_000, 6_400_000, 8_600_000, 10_800_000, 13_000_000,
    ]);
    let expected = [2_184_377, 4_399_754, 6_566_255, 8_733_698, 11_164_066];
    let report = run(&req);
    assert_eq!(
        report["execution_completed"], true,
        "{} {}",
        report["halt_diagnostic"], report["rejected_action"]
    );
    let hits = birds(&report);
    assert_eq!(hits.len(), 15);
    for (index, (group, time)) in hits.chunks(3).zip(expected).enumerate() {
        for (target, hit) in group.iter().enumerate() {
            assert_eq!(hit["time_us"], time);
            assert_eq!(hit["target_index"], target);
            assert_eq!(hit["non_crit_damage"], json!("1000/1"));
            assert!(hit["command_index"].is_null());
            assert_eq!(hit["autonomous_event_index"], index);
        }
    }
    for event in report["autonomous_events"].as_array().unwrap() {
        assert_eq!(event["actor_index"], 0);
        assert_eq!(event["active_actor_index"], 1);
        assert_eq!(event["trigger"]["kind"], "coordinated_hit");
        assert_eq!(event["trigger"]["cast_command_index"], 0);
        let parent =
            &report["hit_receipts"][event["trigger"]["hit_index"].as_u64().unwrap() as usize];
        assert_eq!(parent["actor_index"], 1);
        assert_eq!(parent["time_us"], event["time_us"]);
        assert_ne!(parent["applied_hp_loss"], 0);
    }
    // Five native bird packets grant 2 Charge each, independently of AoE fanout.
    let bird_grants = report["trace"]
        .as_array()
        .unwrap()
        .iter()
        .filter(|event| {
            event["energy_fanout"]["source"] == "blackbird_hit"
                && event["energy_fanout"]["base"] == "2/1"
        })
        .collect::<Vec<_>>();
    assert_eq!(bird_grants.len(), 5);
    for (grant, time) in bird_grants.into_iter().zip(expected) {
        assert_eq!(grant["time_us"], time);
        assert_eq!(grant["energy_fanout"]["source_actor_index"], 0);
    }
    // Cang's second Normal has a 199754us lead-in. Probe one us before readiness and at readiness.
    for (second, count) in [(3_984_622, 3), (3_984_623, 6)] {
        let report = super::support::run_completed(&request(&[2_000_000, second]));
        assert_eq!(birds(&report).len(), count);
    }
}

#[test]
fn blackbird_bird_mark_expiry_and_zero_hp_filter_prevent_invented_requests() {
    // The fourth Skill packet at 990873 refreshes the 15 s mark.
    for (at, count) in [(15_806_495, 3), (15_806_496, 0)] {
        let req = request(&[at]);
        let report = super::support::run_completed(&req);
        assert_eq!(birds(&report).len(), count);
    }
    let mut immune = request(&[2_000_000]);
    for target in &mut immune.targets {
        target.resistance = Ratio::one();
    }
    let resisted = super::support::run_completed(&immune);
    assert!(birds(&resisted).is_empty());
    assert!(birds(&super::support::run_completed(&request(&[]))).is_empty());
}

#[test]
fn blackbird_a6_bird_malice_is_once_per_packet_and_stays_separate_from_charge() {
    let mut req = request(&[2_000_000, 4_000_000]);
    req.actors[0].awakening = ntesim_data::AwakeningSelection::prefix(6);
    let report = super::support::run_completed(&req);
    assert_eq!(birds(&report).len(), 6);
    let pool = &report["final_actor_states"][0]["fractional_resources"]["blackbird.malice"];
    assert_eq!(pool["granted"], json!("68/1"));
    assert_eq!(pool["overflow"], json!("8/1"));
    assert_eq!(pool["current"], json!("60/1"));
    assert_eq!(pool["conserved"], true);
}

#[test]
fn blackbird_bird_recast_rearms_once_and_retains_new_cast_causality() {
    let mut req = request(&[
        2_000_000, 4_200_000, 6_400_000, 8_600_000, 10_800_000, 13_000_000,
    ]);
    req.relative_duration_us = 30_000_000;
    req.actions.push(super::support::switch(16_000_000, 0));
    let mut skill = req.actions[0].clone();
    if let GameActionCommand::InvokeAbility { timestamp_us, .. } = &mut skill {
        *timestamp_us = 16_000_000;
    }
    let cast = req.actions.len();
    req.actions.push(skill);
    req.actions.push(super::support::switch(17_500_000, 1));
    let mut ally = req.actions[2].clone();
    if let GameActionCommand::InvokeAbility { timestamp_us, .. } = &mut ally {
        *timestamp_us = 18_000_000;
    }
    req.actions.push(ally);
    let report = run(&req);
    assert_eq!(
        report["execution_completed"], true,
        "{} {}",
        report["halt_diagnostic"], report["rejected_action"]
    );
    assert_eq!(
        birds(&report).len(),
        18,
        "last cast and allied contact: {:?}",
        report["hit_receipts"]
            .as_array()
            .unwrap()
            .iter()
            .filter(|hit| { hit["time_us"].as_u64().unwrap() >= 16_000_000 })
            .map(|hit| (
                &hit["time_us"],
                &crate::simulation::tests::support::hit_metadata(&report, hit)["packet"]["damage_effect_id"],
                &hit["actor_index"]
            ))
            .collect::<Vec<_>>()
    );
    assert_eq!(
        report["autonomous_events"][5]["trigger"]["cast_command_index"],
        cast
    );
}

#[test]
fn blackbird_bird_ignores_native_burst_ticks_after_their_owner_leaves() {
    let mut req = request(&[]);
    req.actors[1].initial_energy = 120;
    req.actors[1].energy_capacity = 120;
    req.actions.push(super::support::make_action(
        2_000_000,
        1,
        "GA_Cang_UltraSkill",
        "GE_Player_Cang_UltraSkill2_Damage",
        120,
        20_000_000,
    ));
    let on_field = super::support::run_completed(&req);
    assert!(birds(&on_field).len() > 3);

    req.actions.push(super::support::switch(5_000_000, 0));
    let off_field = super::support::run_completed(&req);
    let ticks = off_field["hit_receipts"]
        .as_array()
        .unwrap()
        .iter()
        .filter(|hit| {
            crate::simulation::tests::support::hit_metadata(&off_field, hit)["packet"]["damage_effect_id"] == "GE_Player_Cang_UltraSkill_Damage"
                && hit["time_us"].as_u64().unwrap() > 5_000_000
        })
        .collect::<Vec<_>>();
    assert_eq!(ticks.len(), 18); // Six packets across three dummies.
    assert!(ticks.iter().all(|hit| hit["actor_index"] == 1));
    assert_eq!(birds(&off_field).len(), 3); // Only the direct Burst impact.
}

#[test]
fn blackbird_bird_stops_new_requests_when_the_source_dies() {
    let mut req = request(&[2_000_000, 4_000_000]);
    req.incoming_damage_events
        .push(crate::simulation::GameActorDamageEvent {
            timestamp_us: 3_000_000,
            actor_index: 0,
            delivered_damage: u64::MAX / 2,
        });
    let report = run(&req);
    assert_eq!(
        report["execution_completed"], true,
        "{} {}",
        report["halt_diagnostic"], report["rejected_action"]
    );
    assert_eq!(birds(&report).len(), 3);
    assert_eq!(report["final_actor_states"][0]["hp"], 0);
}

#[test]
fn blackbird_bird_uses_skill_investment_without_the_ordinary_a2_main_multiplier() {
    for (level, expected) in [(1, 1000), (8, 1714), (9, 1851)] {
        let mut req = request(&[2_000_000]);
        req.actors[0].talent_levels = Some([1, level, 1]);
        req.actors[0].awakening = ntesim_data::AwakeningSelection::prefix(2);
        let report = super::support::run_completed(&req);
        let hits = birds(&report);
        assert_eq!(hits.len(), 3);
        for hit in hits {
            assert_eq!(hit["non_crit_damage"], json!(format!("{}/{}", expected, 1)));
        }
    }
}

#[test]
fn aimed_ally_aoe_credits_the_lowest_marked_target_without_reordering_hits() {
    let result = super::support::run_completed_source(
        "options stop=victory swap_delay=200ms;
        blackbird char lvl=80/80 awakening=[] talent=8;
        baicang char lvl=80/80 awakening=[] talent=8;
        target hp=1000000000 lvl=80 resist%=0.2;
        target hp=1000000000 lvl=80 resist%=0.2;
        target hp=1000000000 lvl=80 resist%=0.2;
        active blackbird;
        blackbird skill; wait(0); baicang attack[target=t2];",
    );
    let report = &result.report;
    let ally_hits = report
        .hit_receipts
        .iter()
        .enumerate()
        .filter(|(_, hit)| hit.actor_index == 1)
        .map(|(index, hit)| (index, hit.target_index))
        .collect::<Vec<_>>();
    assert_eq!(
        ally_hits.iter().map(|(_, t)| *t).collect::<Vec<_>>(),
        [2, 0, 1]
    );
    let parents = report
        .autonomous_events
        .iter()
        .filter_map(|event| match event.trigger {
            GameCausalTrigger::CoordinatedHit { hit_index, .. } => Some(hit_index),
            _ => None,
        })
        .collect::<Vec<_>>();
    assert_eq!(parents, [ally_hits[1].0]);
    let recipients = report
        .hit_receipts
        .iter()
        .filter(|hit| report.hit_metadata(hit).unwrap().packet.damage_effect_id == PACKET)
        .map(|hit| hit.target_index)
        .collect::<Vec<_>>();
    assert_eq!(recipients, [0, 1, 2]);
    super::assert_native_replay(&result);
}

#[test]
fn blackbird_bird_accepts_only_one_request_from_an_ally_aoe_packet() {
    let req = request(&[2_000_000]);
    let report = run(&req);
    assert_eq!(
        report["execution_completed"], true,
        "{} {}",
        report["halt_diagnostic"], report["rejected_action"]
    );
    assert_eq!(
        report["hit_receipts"]
            .as_array()
            .unwrap()
            .iter()
            .filter(|h| h["actor_index"] == 1)
            .count(),
        3
    );
    assert_eq!(report["autonomous_events"].as_array().unwrap().len(), 1);
    assert_eq!(birds(&report).len(), 3);
    let index = report["autonomous_events"][0]["trigger"]["hit_index"]
        .as_u64()
        .unwrap() as usize;
    assert_eq!(report["hit_receipts"][index]["target_index"], 0);
}

#[test]
fn blackbird_coordinated_origin_requires_both_actual_parents_and_positive_settlement() {
    let req = request(&[2_000_000]);
    let report = run(&req);
    let event: crate::simulation::GameAutonomousEventReceipt =
        serde_json::from_value(report["autonomous_events"][0].clone()).unwrap();
    let hits: Vec<crate::simulation::GameHitReceipt> =
        serde_json::from_value(report["hit_receipts"].clone()).unwrap();
    let hits: Vec<_> = hits
        .into_iter()
        .map(|hit| crate::simulation::hit_history::SettledHit {
            parent_hit_index: hit.parent_hit_index,
            autonomous_event_index: hit.autonomous_event_index,
            switch_origin: hit.switch_origin,
            command_index: hit.command_index,
            time_us: hit.time_us,
            actor_index: hit.actor_index,
            target_index: hit.target_index,
            metadata_id: hit.metadata_id,
            rounded_damage: hit.rounded_damage,
            applied_hp_loss: hit.applied_hp_loss,
        })
        .collect();
    let mut origins = crate::simulation::origin::Origins::default();
    assert!(origins.register(&req, event.clone()).is_err());
    assert!(origins.register_from_hit(&req, event.clone(), &[]).is_err());
    let mut wrong = event.clone();
    if let crate::simulation::GameCausalTrigger::CoordinatedHit {
        cast_command_index, ..
    } = &mut wrong.trigger
    {
        *cast_command_index = 2;
    }
    assert!(origins.register_from_hit(&req, wrong, &hits).is_err());
    let mut zero = hits.clone();
    if let crate::simulation::GameCausalTrigger::CoordinatedHit { hit_index, .. } = event.trigger {
        zero[hit_index].applied_hp_loss = 0;
    }
    assert!(
        origins
            .register_from_hit(&req, event.clone(), &zero)
            .is_err()
    );
    assert!(origins.register_from_hit(&req, event, &hits).is_ok());
    assert_eq!(origins.receipts().len(), 1);
}
