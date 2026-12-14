use super::*;
use crate::simulation::tests::support::run_completed;
use serde_json::json;

fn attack(timestamp_us: u64, packet: &str) -> GameActionCommand {
    GameActionCommand::InvokeAbility {
        timestamp_us,
        actor_index: 0,
        ability_id: "GA_Kuhara_Melee".into(),
        damage_effect_id: packet.into(),
        array_index: 0,
        atk_rate: Ratio::one(),
        scaling_stat: crate::simulation::NativeScalingStat::Atk,
        energy_cost: 0,
        recovery_us: 0,
        cooldown_us: 0,
        hit_delay_us: 100,
    }
}

fn request() -> GameScenarioRequest {
    let mut req = sample_s1_request();
    req.actors[0].character_id = "character:1055".into();
    req.actors[0].weapon_id.clear();
    req.actors[0].gear_procs.clear();
    req.actors[0].talent_levels = Some([1; 3]);
    req.actors[0].character_max_level = Some(80);
    req.actors[0].static_stats.base_atk = 1000;
    req.actors[0].static_stats.atk = Ratio {
        numerator: 1000,
        denominator: 1,
    };
    req.actors[0].static_stats.elemental_bonus = Ratio::zero();
    req.targets[0].resistance = Ratio::zero();
    req.actions = vec![attack(0, "GE_Player_Kuhara_Melee1_Damage")];
    req
}

#[test]
fn jiuyuan_first_attack_uses_normal_talent_without_applying_pact_or_awakening_bonuses() {
    for (level, awakening, expected) in [
        (1, 0, 109),
        (8, 0, 187),
        (8, 1, 187),
        (8, 5, 202),
        (8, 6, 202),
    ] {
        let mut req = request();
        req.actors[0].talent_levels = Some([level, 1, 1]);
        req.actors[0].awakening = ntesim_data::AwakeningSelection::prefix(awakening);
        let report = run_completed(&req);
        assert_eq!(report["hits_settled"], 1);
        // 1000 ATK * native Normal coefficient (.218/.374/.404) * .5 DEF.
        // A3 resonance grants level9 at A5/A6. No Pact means no A1 ATK,
        // A5 +8% damage or resonance6 Anima RES reduction.
        assert_eq!(
            report["hit_receipts"][0]["non_crit_damage"],
            json!(format!("{}/{}", expected, 1))
        );
        assert_eq!(
            super::support::hit_metadata(&report, &report["hit_receipts"][0])["packet"]["native_damage_source_category"],
            "EExecutionDamageSourceCategory::DAMAGE_SOURCE_CATEGORY_A"
        );
        assert!(crate::simulation::tests::support::final_buffs(&report).is_empty());
    }
}

fn ordinary_chain(req: &mut GameScenarioRequest) {
    req.action_timing = crate::simulation::GameActionTiming::Source;
    req.actions = [0, 299_995, 833_330, 1_699_999, 2_666_617]
        .map(|time| attack(time, "GE_Player_Kuhara_Melee1_Damage"))
        .into();
}

#[test]
fn jiuyuan_earlier_normal_packets_do_not_create_or_refresh_pact() {
    let mut req = request();
    ordinary_chain(&mut req);
    let mut before_final = req.clone();
    before_final.actions.pop();
    let report = super::support::run_completed(&before_final);
    assert_eq!(report["hits_settled"], 10);
    assert!(super::support::final_buffs(&report).is_empty());

    req.actions
        .push(attack(10_000_000, "GE_Player_Kuhara_Melee1_Damage"));
    req.relative_duration_us = 34_000_000;
    let report = super::support::run_completed(&req);
    let packets = report["hit_receipts"].as_array().unwrap();
    let settlements: Vec<_> = packets
        .iter()
        .filter(|hit| crate::simulation::tests::support::hit_metadata(&report, hit)["packet"]["damage_effect_id"] == "GE_Player_Kuhara_BudEnd_Damage")
        .collect();
    assert_eq!(settlements.len(), 1);
    assert_eq!(settlements[0]["time_us"], 32_999_979);
    assert!(super::support::final_buffs(&report).is_empty());
}

#[test]
fn jiuyuan_fifth_normal_applies_pact_to_living_targets_even_when_damage_is_immune() {
    let mut req = request();
    req.actors[0].awakening = ntesim_data::AwakeningSelection::prefix(6);
    ordinary_chain(&mut req);
    req.relative_duration_us = 4_000_000;
    let report = super::support::run_completed(&req);
    let stats = report["state_timeline"]
        .as_array()
        .unwrap()
        .iter()
        .filter_map(|frame| frame["inspection"][0].as_object())
        .next_back()
        .unwrap();
    assert_eq!(stats["atk"], "1050/1");
    assert_eq!(stats["damage_bonus"], "0/1"); // A5 depends on the hit target.
    let fifth = &report["hit_receipts"][10];
    assert_eq!(
        crate::simulation::tests::support::hit_metadata(&report, fifth)["packet"]["damage_effect_id"],
        "GE_Player_Kuhara_Melee5_Damage"
    );
    // Effective talent 2 (.821), 1050 ATK, half DEF factor, +8% A5 and
    // negative RES from A6 (×12/11).
    assert_eq!(fifth["non_crit_damage"], "1396521/2750");
    assert_eq!(super::support::final_buffs(&report).len(), 1);
    req.targets[0].resistance = Ratio::one();
    req.actors[0].awakening = Default::default();
    let immune = super::support::run_completed(&req);
    assert_eq!(immune["hit_receipts"][10]["applied_hp_loss"], 0);
    assert_eq!(super::support::final_buffs(&immune).len(), 1);

    req.targets[0].hp_current = 0;
    let dead = super::support::run_completed(&req);
    assert_eq!(dead["hits_settled"], 0);
    assert!(super::support::final_buffs(&dead).is_empty());
}
