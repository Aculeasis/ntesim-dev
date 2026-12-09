use super::daffodil_actions::request;
use super::daffodil_clock::{burst, chain, skill};
use super::*;
use crate::simulation::tests::support::formula_damage_total;
use serde_json::{Value, json};

fn add_receipt_damage(
    report: &Value,
    command_range: std::ops::RangeInclusive<usize>,
) -> ExactFraction {
    report["hit_receipts"]
        .as_array()
        .unwrap()
        .iter()
        .filter(|receipt| {
            let command_index = receipt["command_index"]
                .as_u64()
                .expect("receipt has a command index") as usize;
            command_range.contains(&command_index)
        })
        .try_fold(ExactFraction::new(0, 1).unwrap(), |sum, receipt| {
            sum.add(
                serde_json::from_value::<ExactFraction>(receipt["damage"].clone())
                    .map_err(|err| err.to_string())?,
            )
        })
        .unwrap()
}

#[test]
fn daffodil_zero_start_skill_burst_and_normal_continuation() {
    let mut req = request();
    req.relative_duration_us = 51_000_000;
    req.actors[0].talent_levels = Some([8, 8, 8]);
    req.actors[0].awakening = ntesim_data::AwakeningSelection::prefix(0);
    req.actors[0].static_stats.base_atk = 1000;
    req.actors[0].static_stats.atk = Ratio {
        numerator: 1000,
        denominator: 1,
    };
    req.actors[0].static_stats.damage_bonus = Ratio::zero();
    req.actors[0].static_stats.elemental_bonus = Ratio::zero();
    req.actors[0].static_stats.elemental_bonuses.clear();
    req.actors[0].static_stats.crit_rate = Ratio::zero();
    req.actors[0].initial_energy = 0;
    req.actors[0].energy_capacity = 120;

    for (slot, character_id) in [(1, "character:1019"), (2, "character:1010")] {
        let mut ally = req.actors[0].clone();
        ally.slot = slot;
        ally.character_id = character_id.into();
        ally.weapon_id.clear();
        ally.weapon_tier = 1;
        ally.gear_procs.clear();
        ally.set_id = None;
        ally.initial_energy = 0;
        ally.energy_capacity = 120;
        req.actors.push(ally);
    }

    req.targets[0].hp_current = 10_000_000;
    req.targets[0].defense = 1080;
    req.targets[0].resistance = Ratio::zero();
    req.actions.clear();
    let mut time = 0;
    for _ in 0..6 {
        time = chain(&mut req, time);
    }
    req.actions.extend([skill(time), burst(38_000_000)]);
    chain(&mut req, 43_200_000);

    let report = run_game_scenario(&req, &ExecutionLimits::default()).unwrap();
    assert_eq!(
        report["execution_completed"], true,
        "{} {}",
        report["halt_diagnostic"], report["rejected_action"]
    );
    assert_eq!(report["relative_duration_us"], 51_000_000);
    assert_eq!(report["hits_settled"], 155);
    assert_eq!(
        add_receipt_damage(&report, 0..=29),
        ExactFraction::new(16_389, 1).unwrap()
    );
    assert_eq!(
        add_receipt_damage(&report, 30..=30),
        ExactFraction::new(5_145, 2).unwrap()
    );
    assert_eq!(
        add_receipt_damage(&report, 31..=31),
        ExactFraction::new(37_708, 5).unwrap()
    );
    assert_eq!(
        add_receipt_damage(&report, 32..=36),
        ExactFraction::new(60_093, 20).unwrap()
    );
    assert_eq!(
        serde_json::json!(formula_damage_total(&report)),
        json!("118031/4")
    );
    let receipts = report["hit_receipts"].as_array().unwrap();
    for (command_index, time_us) in [
        (0, 185_308),
        (29, 35_022_002),
        (30, 36_206_659),
        (31, 40_849_375),
        (32, 43_385_308),
        (36, 48_213_682),
    ] {
        let first_hit = receipts
            .iter()
            .find(|receipt| receipt["command_index"] == command_index)
            .unwrap();
        assert_eq!(first_hit["time_us"], time_us);
    }

    assert_eq!(report["final_actor_states"][0]["initial_energy"], 0);
    assert_eq!(report["final_actor_states"][0]["granted_energy"], 145);
    assert_eq!(report["final_actor_states"][0]["spent_energy"], 120);
    assert_eq!(report["final_actor_states"][0]["energy"], 20);
    assert_eq!(report["final_actor_states"][0]["overflow_energy"], 5);
    assert_eq!(
        report["final_actor_states"][0]["charge_remainder"],
        json!("413/1000")
    );
    for slot in [1, 2] {
        assert_eq!(report["final_actor_states"][slot]["granted_energy"], 87);
        assert_eq!(report["final_actor_states"][slot]["energy"], 87);
        assert_eq!(
            report["final_actor_states"][slot]["charge_remainder"],
            json!("1239/5000")
        );
    }
}
