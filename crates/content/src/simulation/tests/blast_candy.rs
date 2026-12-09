use super::*;

fn cast(t: u64, actor: usize, ultimate: bool, delay: u64) -> GameActionCommand {
    GameActionCommand::InvokeAbility {
        timestamp_us: t,
        actor_index: actor,
        ability_id: if ultimate {
            "GA_Mint019_UltraSkill"
        } else {
            "GA_Mint019_Melee"
        }
        .into(),
        damage_effect_id: if ultimate {
            "GE_Player_Mint_UtraSkill1_Damage_New"
        } else {
            "GE_Player_Mint_Melee1_Damage_New"
        }
        .into(),
        array_index: 0,
        atk_rate: Ratio::one(),
        scaling_stat: crate::simulation::NativeScalingStat::Atk,
        energy_cost: 0,
        recovery_us: 0,
        cooldown_us: 0,
        hit_delay_us: delay,
    }
}

fn fixture() -> GameScenarioRequest {
    let mut req = sample_s1_request();
    req.relative_duration_us = 20_000_000;
    req.actors[0].weapon_id = "weapon:fork_BlastCandy".into();
    req.actors[0].gear_procs = vec![GearProcConfig::BlastCandyAtk {
        atk_bonus: Ratio {
            numerator: 1,
            denominator: 4,
        },
        duration_us: 10_000_000,
    }];
    req.actors[0].static_stats.base_atk = 1000;
    req.actors[0].static_stats.atk = Ratio {
        numerator: 2000,
        denominator: 1,
    };
    req.actors[0].static_stats.elemental_bonus = Ratio::zero();
    req.actors[0].static_stats.crit_rate = Ratio::zero();
    req.targets[0].resistance = Ratio::zero();
    req.targets[0].defense = 1080;
    req.actions.clear();
    req
}

#[test]
fn blast_candy_uses_self_base_atk_refresh_and_exact_expiry_before_hits() {
    // The second paid Ultimate reopens the bonus for ten World seconds.
    let expiry = 37_903_489;
    for (time, expected) in [(expiry - 1, "1125/1"), (expiry, "1000/1")] {
        let mut req = fixture();
        req.relative_duration_us = 43_000_000;
        req.actors[0].energy_capacity = 200;
        req.actors[0].initial_energy = 200;
        req.actions = vec![
            cast(0, 0, true, 0),
            cast(24_000_000, 0, true, 0),
            cast(time - 154_636, 0, false, 0),
        ];
        for action in &mut req.actions[..2] {
            if let GameActionCommand::InvokeAbility {
                energy_cost,
                cooldown_us,
                ..
            } = action
            {
                *energy_cost = 100;
                *cooldown_us = 20_000_000;
            }
        }
        let report = super::edgar_full::run(&req);
        let hit = report["hit_receipts"]
            .as_array()
            .unwrap()
            .iter()
            .find(|hit| hit["command_index"] == 2)
            .unwrap();
        assert_eq!(hit["time_us"], time);
        assert_eq!(hit["non_crit_damage"], expected);
        assert_eq!(report["final_actor_states"][0]["spent_energy"], 200);
    }
}

#[test]
fn blast_candy_preserves_off_field_delivery_without_buffing_the_active_ally() {
    let mut req = fixture();
    let mut ally = req.actors[0].clone();
    ally.slot = 1;
    ally.character_id = "character:1003".into();
    ally.weapon_id = String::new();
    ally.gear_procs.clear();
    req.actors.push(ally);
    req.actions = vec![cast(0, 0, true, 0)];
    if let GameActionCommand::InvokeAbility { energy_cost, .. } = &mut req.actions[0] {
        *energy_cost = 100;
    }
    use crate::simulation::metadata::InputActionRole::Other;
    req.action_metadata
        .insert(0, research_request().action_metadata[&0].clone());
    super::support::append_synthetic_cast(&mut req, 4_000_000, Other, 1_000_000, None);
    req.actions.push(super::reactions::switch(4_100_000, 1));
    super::support::append_synthetic_cast(&mut req, 4_200_000, Other, 0, None);
    if let GameActionCommand::InvokeAbility { actor_index, .. } = &mut req.actions[3] {
        *actor_index = 1;
    }
    req.action_metadata.remove(&0);
    let report = super::edgar_full::run(&req);
    let hits: Vec<_> = report["hit_receipts"]
        .as_array()
        .unwrap()
        .iter()
        .filter(|hit| crate::simulation::tests::support::hit_metadata(&report, hit)["packet"]["damage_effect_id"] == "caller-effect")
        .collect();
    assert_eq!(hits.len(), 2);
    assert_eq!(hits[0]["non_crit_damage"], "1000/1");
    assert_eq!(hits[1]["active_actor_index"], 1);
    assert_eq!(hits[1]["actor_index"], 0);
    assert_eq!(hits[1]["non_crit_damage"], "1125/1");
}

#[test]
fn blast_candy_rejects_bad_equipment_and_does_not_trigger_on_failed_admission() {
    let mut req = fixture();
    let limits = ExecutionLimits::default();
    let mut bad = req.clone();
    bad.actors[0].weapon_id = "weapon:fork_mofeikesi".into();
    assert!(
        run_game_scenario(&bad, &limits)
            .unwrap_err()
            .contains("requires equipped")
    );
    let duplicate = req.actors[0].gear_procs[0].clone();
    bad = req.clone();
    bad.actors[0].gear_procs.push(duplicate);
    assert!(
        run_game_scenario(&bad, &limits)
            .unwrap_err()
            .contains("duplicates")
    );
    req.actors[0].initial_energy = 0;
    let mut action = cast(0, 0, true, 0);
    if let GameActionCommand::InvokeAbility { energy_cost, .. } = &mut action {
        *energy_cost = 100;
    }
    req.actions = vec![action];
    let report = run_game_scenario(&req, &limits).unwrap();
    assert_eq!(report["execution_completed"], false);
    assert!(
        !report["trace"]
            .as_array()
            .unwrap()
            .iter()
            .any(|e| e["event_kind"] == "blast_candy_atk")
    );
}
