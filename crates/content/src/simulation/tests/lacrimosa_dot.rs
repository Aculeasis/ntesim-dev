use super::*;
use crate::simulation::tests::support::run_completed;
use serde_json::json;

fn make_action(
    timestamp_us: u64,
    actor_index: usize,
    ability_id: &str,
    damage_effect_id: &str,
) -> GameActionCommand {
    GameActionCommand::InvokeAbility {
        timestamp_us,
        actor_index,
        ability_id: ability_id.into(),
        damage_effect_id: damage_effect_id.into(),
        array_index: 0,
        atk_rate: Ratio::one(),
        scaling_stat: crate::simulation::NativeScalingStat::Atk,
        energy_cost: 0,
        recovery_us: 0,
        cooldown_us: 0,
        hit_delay_us: 0,
    }
}

fn request() -> GameScenarioRequest {
    let mut req = sample_s1_request();
    req.actors[0].character_id = "character:1004".into();
    req.actors[0].weapon_id.clear();
    req.actors[0].gear_procs.clear();
    req.actors[0].set_id = None;
    req.actors[0].talent_levels = Some([8, 8, 1]);
    req.actors[0].character_max_level = Some(80);
    req.actors[0].character_level = 80;
    req.actors[0].static_stats.base_atk = 1000;
    req.actors[0].static_stats.atk = Ratio {
        numerator: 1000,
        denominator: 1,
    };
    req.actors[0].static_stats.elemental_bonus = Ratio::zero();
    req.actors[0].initial_energy = 120;
    req.actors[0].energy_capacity = 120;
    req.targets[0].resistance = Ratio::zero();
    req.targets[0].level = 80;
    req.actions = vec![make_action(
        0,
        0,
        "GA_Lacrimosa_Skill",
        "GE_Player_Lacrimosa_Skill1_Damage",
    )];
    req
}

fn blood_ticks(report: &serde_json::Value) -> Vec<&serde_json::Value> {
    let mut ticks: Vec<&serde_json::Value> = report["hit_receipts"]
        .as_array()
        .unwrap()
        .iter()
        .filter(|hit| {
            matches!(
                crate::simulation::tests::support::hit_metadata(report, hit)["packet"]["damage_effect_id"].as_str(),
                Some("GE_Player_Lacrimosa_Blood_Damage" | "GE_Player_Lacrimosa_Blood_Damage_LV6")
            )
        })
        .collect();
    ticks.sort_by_key(|hit| hit["time_us"].as_u64().unwrap());
    ticks
}

fn assert_tick(tick: &serde_json::Value, time_us: u64, numerator: u64, denominator: u64) {
    assert_eq!(tick["time_us"], time_us, "tick time");
    assert_eq!(
        tick["non_crit_damage"],
        json!(format!("{}/{}", numerator, denominator)),
        "tick at t={}s",
        time_us / 1_000_000,
    );
}

fn all_target_request() -> GameScenarioRequest {
    let mut req = request();
    req.relative_duration_us = 40_000_000;
    req.actors[0].talent_levels = Some([8, 1, 1]);
    req.targets[0].defense = 0;
    req.targets[0].hp_max = 10_000_000;
    req.targets[0].hp_current = 10_000_000;
    req.targets.push(req.targets[0].clone());
    req.targets[1].target_index = 1;
    req
}

#[test]
fn all_target_blood_uses_independent_normal_talent_and_resonance() {
    for (levels, awakening, expected) in [
        (
            [1, 8, 1],
            0,
            Ratio {
                numerator: 3,
                denominator: 50,
            },
        ),
        (
            [8, 1, 9],
            0,
            Ratio {
                numerator: 103,
                denominator: 1000,
            },
        ),
        (
            [7, 1, 1],
            3,
            Ratio {
                numerator: 137,
                denominator: 1000,
            },
        ),
    ] {
        let mut req = all_target_request();
        req.actors[0].talent_levels = Some(levels);
        req.actors[0].awakening = ntesim_data::AwakeningSelection::prefix(awakening);
        let report = run_completed(&req);
        let ticks = blood_ticks(&report);
        assert_eq!(ticks.len(), 28);
        assert_tick(
            ticks[0],
            1_000_000,
            match awakening {
                3 => 685,
                _ if levels[0] == 1 => 300,
                _ => 515,
            },
            1,
        );
        assert!(
            ticks
                .iter()
                .all(|hit| hit["scaling_rate"] == serde_json::to_value(expected).unwrap())
        );
    }
}

#[test]
fn all_target_delayed_refresh_retains_both_grids_and_old_ticks_until_impact() {
    let mut req = all_target_request();
    let mut delayed = make_action(
        500_000,
        0,
        "GA_Lacrimosa_Skill",
        "GE_Player_Lacrimosa_Skill1_Damage",
    );
    if let GameActionCommand::InvokeAbility { hit_delay_us, .. } = &mut delayed {
        *hit_delay_us = 2_000_000;
    }
    req.actions.push(delayed);
    let report = run_completed(&req);
    let ticks = blood_ticks(&report);
    assert_eq!(ticks.len(), 64);
    let mut total = ExactFraction::new(0, 1).unwrap();
    for target in 0..2 {
        let owned: Vec<_> = ticks
            .iter()
            .filter(|hit| hit["target_index"] == target)
            .collect();
        assert_eq!(owned.len(), 32);
        assert_tick(owned[0], 1_000_000, 515, 1);
        assert_tick(owned[1], 2_000_000, 515, 1);
        assert_tick(owned[2], 3_000_000, 1030, 1);
        assert_tick(owned[5], 6_000_000, 927, 1);
        assert_tick(owned[31], 32_000_000, 103, 1);
    }
    for tick in ticks {
        total = total
            .add(serde_json::from_value(tick["non_crit_damage"].clone()).unwrap())
            .unwrap();
    }
    // Per target: two five-stack ticks plus 3*(10+...+1) = 175 stack-ticks.
    assert_eq!(total, ExactFraction::new(36050, 1).unwrap());
}

#[test]
fn all_target_skill_damage_precedes_living_recipient_selection() {
    let mut req = all_target_request();
    req.targets[0].hp_current = 1;
    req.targets[0].hp_max = 1;
    if let GameActionCommand::InvokeAbility { hit_delay_us, .. } = &mut req.actions[0] {
        *hit_delay_us = 1_000_000;
    }
    let report = run_completed(&req);
    let skill: Vec<_> = report["hit_receipts"]
        .as_array()
        .unwrap()
        .iter()
        .filter(|hit| crate::simulation::tests::support::hit_metadata(&report, hit)["packet"]["damage_effect_id"] == "GE_Player_Lacrimosa_Skill1_Damage")
        .collect();
    assert_eq!(skill.len(), 2);
    let ticks = blood_ticks(&report);
    assert_eq!(ticks.len(), 14);
    assert!(ticks.iter().all(|hit| hit["target_index"] == 1));
    assert_eq!(ticks[0]["time_us"], 2_000_000);
}

#[test]
fn lacrimosa_a5_sums_both_targets_once_per_world_window_and_rounds_before_bonus() {
    for (effects, first, second) in [
        // 2 targets * (5 + 5 + 4) * 103 * 1.5% = 43.26, then (4 + 4 + 3).
        (vec![5], 44, 34),
        // A1 and A4 give 137 per stack, with the first decay at six seconds.
        (vec![1, 4, 5], 62, 58),
    ] {
        let mut req = all_target_request();
        if effects.len() == 3 {
            req.actors[0].talent_levels = Some([7, 1, 1]); // R3 brings Normal back to 8.
        }
        req.actors[0].awakening = ntesim_data::AwakeningSelection::selected(effects).unwrap();
        req.actors[0].initial_hp = 100;
        req.actors[0].static_stats.healing_bonus = Ratio::one();
        req.relative_duration_us = 999_999;
        let prefix = support::run_report(&req);
        assert!(prefix.structural_hp_changes.is_empty());
        assert!(prefix.healing_receipts.is_empty());
        req.relative_duration_us = 6_000_000;
        let report = support::run_report(&req);
        assert_eq!(report.structural_hp_changes.len(), 12);
        assert_eq!(report.healing_receipts.len(), 2);
        for (heal, (time, amount)) in report
            .healing_receipts
            .iter()
            .zip([(3_000_000, first), (6_000_000, second)])
        {
            assert_eq!(heal.time_us, time);
            assert_eq!(heal.gross, amount * 2);
            assert_eq!(heal.applied, heal.gross);
        }
        report.damage_analysis().unwrap();
    }
}

#[test]
fn lacrimosa_a5_first_tick_at_deadline_counts_overkill_but_only_reduces_living_caps() {
    let mut req = all_target_request();
    req.actors[0].awakening = ntesim_data::AwakeningSelection::selected([5]).unwrap();
    req.targets[0].hp_current = 3001; // Skill deals 3000, then Blood takes the last HP.
    req.actions = vec![make_action(
        2_000_000,
        0,
        "GA_Lacrimosa_Skill",
        "GE_Player_Lacrimosa_Skill1_Damage",
    )];
    if let GameActionCommand::InvokeAbility { atk_rate, .. } = &mut req.actions[0] {
        *atk_rate = Ratio {
            numerator: 3,
            denominator: 1,
        };
    }
    req.relative_duration_us = 3_000_000;
    let report = support::run_report(&req);
    assert_eq!(report.hit_receipts[0].rounded_damage, 3000);
    assert_eq!(report.final_target_states[0].hp_current, 0);
    assert_eq!(report.structural_hp_changes.len(), 1);
    assert_eq!(
        report.structural_hp_changes[0].recipient,
        GameHpStatRecipient::Target(1)
    );
    assert_eq!(report.healing_receipts.len(), 1);
    assert_eq!(report.healing_receipts[0].gross, 16); // ceil(2 * 515 * 0.015)
    assert_eq!(report.healing_receipts[0].excess, 16);
    let totals = report.damage_analysis().unwrap().total;
    assert_eq!(totals.applied_hp_loss, 6516);
    assert_eq!(totals.overkill, 514);
}

#[test]
fn lacrimosa_a5_exit_restores_only_the_cap_and_reentry_restarts_the_window() {
    let mut req = all_target_request();
    req.targets.truncate(1);
    req.actors[0].awakening = ntesim_data::AwakeningSelection::selected([5]).unwrap();
    req.targets[0].hp_current = 5_000_000;
    req.relative_duration_us = 5_500_000;
    req.combat_transition_events = [(1_500_000, true), (2_500_000, false)]
        .into_iter()
        .map(|(timestamp_us, leaving)| GameActorCombatTransitionEvent {
            timestamp_us,
            actor_index: 0,
            leaving,
        })
        .collect();
    let mut report = support::run_report(&req);
    let changes = &report.structural_hp_changes;
    assert_eq!(changes.len(), 5);
    assert_eq!(changes[0].max_hp_after, 10_000_000 - 1030);
    assert_eq!(changes[0].hp_after, changes[0].hp_before - 515);
    assert_eq!(changes[1].max_hp_after, 10_000_000);
    assert_eq!(changes[1].hp_after, changes[0].hp_after);
    assert_eq!(report.healing_receipts.len(), 1);
    assert_eq!(report.healing_receipts[0].time_us, 5_500_000);
    assert_eq!(report.healing_receipts[0].gross, 19); // 3 * 412 * 1.5%
    report.damage_analysis().unwrap();
    report.structural_hp_changes[0].hp_after += 1;
    assert!(report.damage_analysis().is_err());
}

// Oracles use ATK=1000, DEF 1080 -> F=1/2, RES 0, Normal 8 -> per-stack ratio
// 0.103. Tick damage = 1000 * 0.103 * (1 + clamp(count-1,0,20)) * 1/2
// = 51.5 * (1 + additional).

#[test]
fn lacrimosa_dot_single_cast_decay_schedule() {
    // Oracle (a)+(b): 1 cast at t=0.
    // t=1,2: 5 stacks -> 51.5*5 = 515/2.
    // t=3,4,5: expiry at t=3 removes one -> 51.5*4 = 206/1.
    // t=6: expiry at t=6 removes one -> 51.5*3 = 309/2.
    // t=13: expiries at 3,6,9,12 leave 1 stack -> 51.5 = 103/2.
    let req = request();
    let report = run_completed(&req);
    let ticks = blood_ticks(&report);
    assert_eq!(ticks.len(), 14, "ticks at t=1..14, none after final expiry");
    assert_eq!(report["hits_settled"], 15);
    for (index, tick) in ticks.iter().enumerate() {
        assert_eq!(tick["time_us"], ((index as u64) + 1) * 1_000_000);
    }
    assert_tick(ticks[0], 1_000_000, 515, 2);
    assert_tick(ticks[1], 2_000_000, 515, 2);
    assert_tick(ticks[2], 3_000_000, 206, 1);
    assert_tick(ticks[3], 4_000_000, 206, 1);
    assert_tick(ticks[4], 5_000_000, 206, 1);
    assert_tick(ticks[5], 6_000_000, 309, 2);
    assert_tick(ticks[12], 13_000_000, 103, 2);

    // First ten seconds, 2 × 257.5 + 3 × 206 + 3 × 154.5 + 2 × 103.
    let mut sum = ExactFraction::new(0, 1).unwrap();
    for tick in &ticks[..10] {
        let damage = serde_json::from_value(tick["non_crit_damage"].clone()).unwrap();
        sum = sum.add(damage).unwrap();
    }
    assert_eq!(sum, ExactFraction::new(3605, 2).unwrap());
}

#[test]
fn lacrimosa_dot_four_casts_cap_stacks_at_ten() {
    // Four noncoincident casts exceed ten attempted stacks.
    let mut req = request();
    // Ten stacks with a 5.5s deadline decay one per 3s. The last tick is at 32s.
    req.relative_duration_us = 90_000_000;
    req.actions = [0, 500_000, 1_500_000, 2_500_000]
        .map(|timestamp_us| {
            make_action(
                timestamp_us,
                0,
                "GA_Lacrimosa_Skill",
                "GE_Player_Lacrimosa_Skill1_Damage",
            )
        })
        .to_vec();
    let report = run_completed(&req);
    let ticks = blood_ticks(&report);
    // t=1: 10 stacks (casts at 0 and 0.5s) -> 51.5*10 = 515/1.
    assert_tick(ticks[0], 1_000_000, 515, 1);
    // t=4: still ten stacks with the deadline refreshed to t=5.5.
    let tick4 = ticks
        .iter()
        .find(|tick| tick["time_us"] == 4_000_000)
        .unwrap();
    assert_tick(tick4, 4_000_000, 515, 1);
}

#[test]
fn lacrimosa_dot_reapply_refreshes_duration_and_removes_single_stack() {
    // Oracle (b): casts at t=0 and t=2.
    // t=1,2: 5 stacks -> 51.5*5 = 515/2. The t=2 tick settles before the
    // second cast's contact callback refreshes the train.
    // t=3,4: reapply refreshed the aggregate deadline, no expiry -> 10
    //   stacks, 51.5*10 = 515/1.
    // t=5,6,7: single-stack removal at the refreshed deadline -> 9 stacks,
    //   51.5*9 = 927/2.
    let mut req = request();
    // 10 stacks with a 5s aggregate deadline decay one per 3s; the last tick
    // lands at t=31s, past the default 30s horizon.
    req.relative_duration_us = 60_000_000;
    req.actions = vec![
        make_action(
            0,
            0,
            "GA_Lacrimosa_Skill",
            "GE_Player_Lacrimosa_Skill1_Damage",
        ),
        make_action(
            2_000_000,
            0,
            "GA_Lacrimosa_Skill",
            "GE_Player_Lacrimosa_Skill1_Damage",
        ),
    ];
    let report = run_completed(&req);
    let ticks = blood_ticks(&report);
    assert_tick(ticks[0], 1_000_000, 515, 2);
    assert_tick(ticks[1], 2_000_000, 515, 2);
    assert_tick(ticks[2], 3_000_000, 515, 1);
    assert_tick(ticks[3], 4_000_000, 515, 1);
    assert_tick(ticks[4], 5_000_000, 927, 2);
    assert_tick(ticks[5], 6_000_000, 927, 2);
    // At t=7 the shared deadline still leaves nine stacks. Independent
    // expiry of the two applications would leave seven.
    assert_tick(ticks[6], 7_000_000, 927, 2);
}

#[test]
fn lacrimosa_dot_ticks_persist_across_field_switch() {
    // Oracle (d): cast at t=0, switch off-field at t=2; all 14 ticks still
    // settle with Lacrimosa attribution.
    let mut req = request();
    let mut ally = req.actors[0].clone();
    ally.character_id = "character:1019".into();
    ally.slot = 1;
    req.actors.push(ally);
    req.actions = vec![
        make_action(
            0,
            0,
            "GA_Lacrimosa_Skill",
            "GE_Player_Lacrimosa_Skill1_Damage",
        ),
        GameActionCommand::SwitchActor {
            timestamp_us: 2_000_000,
            target_actor_index: 1,
            cooldown_us: 0,
        },
    ];
    let report = run_completed(&req);
    let ticks = blood_ticks(&report);
    assert_eq!(ticks.len(), 14);
    for tick in &ticks {
        assert_eq!(tick["actor_index"], 0);
    }
    assert_tick(ticks[4], 5_000_000, 206, 1);
    assert_tick(ticks[12], 13_000_000, 103, 2);
}

#[test]
fn lacrimosa_dot_tick_carries_dot_tag_and_native_coefficient() {
    let req = request();
    let report = run_completed(&req);
    let ticks = blood_ticks(&report);
    let tick = ticks[0];
    assert_eq!(tick["actor_index"], 0);
    assert_eq!(
        crate::simulation::tests::support::hit_metadata(&report, tick)["action"]["ability_id"],
        "GA_Lacrimosa_Skill"
    );
    assert_eq!(tick["time_us"], 1_000_000);
    // Native per-stack ratio at Normal 8 rides on the tick; the stack
    // multiplier is added in the coefficient-addition zone at settle time.
    assert_eq!(tick["scaling_rate"], json!("103/1000"));
    // Serialized fixed crit 0.5 from the Blood row.
    assert_eq!(tick["crit_rate"], json!("1/2"));
    let tags = super::support::hit_metadata(&report, tick)["packet"]["semantic_tags"]
        .as_array()
        .unwrap();
    assert!(
        tags.iter().any(|tag| tag == "State.Damage.Dot"),
        "tick missing State.Damage.Dot: {tags:?}"
    );
}
