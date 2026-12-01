use super::owner_rotations::{assert_hit_oracle, assert_one_burst_spend, push_packets};
use super::*;
use crate::simulation::tests::support::has_assumption_id;

fn zero_continuing_request(case: &Case) -> GameScenarioRequest {
    let mut req = request(case, false);
    req.actors[0].talent_levels = Some([8; 3]);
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
    req.actors[0].energy_capacity = 100;
    req.targets[0].hp_max = 100_000_000;
    req.targets[0].hp_current = 100_000_000;
    req.targets[0].defense = 1080;
    req.targets[0].resistance = Ratio::zero();
    req.actors[0].static_stats.break_efficiency_multiplier = Ratio::one();
    req.targets[0].break_profile = Some(GameTargetBreakProfileConfig {
        capacity: Ratio {
            numerator: 100,
            denominator: 1,
        },
        current_gauge: Ratio {
            numerator: 100,
            denominator: 1,
        },
        broken_duration_us: 1_000_000,
        discord_fraction: None,
    });
    req.relative_duration_us = 32_000_000;

    let mut actions = Vec::new();
    for input in 0..30 {
        actions.push(mint_timed_action(
            input * 800_000,
            case.melee.0,
            case.melee.1,
            0,
            800_000,
            0,
        ));
    }
    let (skill_ability, skill_effect, _) = case.skill.expect("Zero Skill");
    actions.push(mint_timed_action(
        24_000_000,
        skill_ability,
        skill_effect,
        0,
        1_200_000,
        6_000_000,
    ));
    actions.push(mint_timed_action(
        26_000_000,
        "GA_Female046_UltraSkill",
        "GE_Player_Female046_UltraSkill1_Damage",
        100,
        2_000_000,
        20_000_000,
    ));
    for input in 0..5 {
        actions.push(mint_timed_action(
            28_000_000 + input * 800_000,
            case.melee.0,
            case.melee.1,
            0,
            800_000,
            0,
        ));
    }
    req.actions = actions;
    req
}

#[test]
fn zero_zero_start_skill_burst_and_continuation_rotation() {
    const NORMAL: [(&str, u64, u64); 9] = [
        ("GE_Player_Female046_Melee1_Damage", 197, 1),
        ("GE_Player_Female046_Melee2_1_Damage", 192, 1),
        ("GE_Player_Female046_Melee2_Damage", 222, 1),
        ("GE_Player_Female046_Melee3_Damage", 325, 1),
        ("GE_Player_Female046_Melee4_Damage", 55, 1),
        ("GE_Player_Female046_Melee5_Damage", 330, 1),
        ("GE_Player_Female046_Melee6_Damage", 132, 1),
        ("GE_Player_Female046_Melee7_Damage", 1709, 2),
        ("GE_Player_Female046_Melee8_Damage", 1171, 2),
    ];
    const SKILL: [(&str, u64, u64); 4] = [
        ("GE_Player_Female046_Skill1_Damage", 343, 2),
        ("GE_Player_Female046_Skill2_Damage", 343, 2),
        ("GE_Player_Female046_Skill3_Damage", 2153, 2),
        ("GE_Player_Female046_Skill4_Damage", 2303, 2),
    ];
    // 1000 ATK, native talent 8, 0.5 DEF and Anomaly Perception at Breakthrough 6.
    const BURST: [(&str, u64, u64); 7] = [
        ("GE_Player_Female046_UltraSkill1_Damage", 5685, 4),
        ("GE_Player_Female046_UltraSkill2_Damage", 455, 8),
        ("GE_Player_Female046_UltraSkill2_Damage", 455, 8),
        ("GE_Player_Female046_UltraSkill2_Damage", 455, 8),
        ("GE_Player_Female046_UltraSkill2_Damage", 455, 8),
        ("GE_Player_Female046_UltraSkill3_Damage", 7605, 4),
        ("GE_Player_Female046_UltraSkill4_Damage", 7225, 4),
    ];
    const NORMAL_CHARGE: [u64; 9] = [1151, 1122, 1297, 1900, 319, 1927, 771, 4993, 3420];
    const SKILL_CHARGE: [u64; 4] = [587, 587, 3683, 3944];

    let case = CASES
        .iter()
        .find(|case| case.owner == "character:1046")
        .unwrap();
    let req = zero_continuing_request(case);

    let mut expected_hits = Vec::new();
    for _ in 0..6 {
        push_packets(&mut expected_hits, "GA_Female046_Melee", &NORMAL);
    }
    push_packets(&mut expected_hits, "GA_Female046_Skill", &SKILL);
    push_packets(&mut expected_hits, "GA_Female046_UltraSkill", &BURST);
    push_packets(&mut expected_hits, "GA_Female046_Melee", &NORMAL);
    assert_eq!(expected_hits.len(), 74);

    let mut charge = Vec::new();
    for _ in 0..6 {
        charge.extend(NORMAL_CHARGE);
    }
    charge.extend(SKILL_CHARGE);
    charge.extend(NORMAL_CHARGE);
    assert_eq!(charge.len(), 67);

    let report = check_flow_with_spend(case, &req, &charge, &[(1, 1); 3], Some((58, 100, 100)));
    assert_hit_oracle(&report, &expected_hits, (112_713, 4));
    assert_one_burst_spend(&report, 26_000_000, 100);

    assert_eq!(report["final_actor_states"][0]["energy"], 17);
    assert_eq!(report["final_actor_states"][0]["granted_energy"], 127);
    assert_eq!(report["final_actor_states"][0]["overflow_energy"], 10);
    assert_eq!(report["final_actor_states"][0]["spent_energy"], 100);
    assert_eq!(
        report["final_actor_states"][0]["charge_remainder"],
        fraction(101, 1000)
    );
    // Seven chains yield 7 × 28.101 Cycle. The Skill occurs while the pool is full.
    let cycle = &report["final_actor_states"][0]["cycle"];
    assert_eq!(cycle["current"], 100);
    assert_eq!(cycle["granted"], 196);
    assert_eq!(cycle["overflow"], 96);
    assert_eq!(cycle["carry"], fraction(707, 1000));
    assert_eq!(cycle["conserved"], true);
    // Native Break: seven Normal chains at 3.401, Skill 1.800, Burst 1.501.
    assert_eq!(
        report["final_target_states"][0]["break_state"]["gauge"],
        fraction(18223, 250)
    );

    for recipient in 1..3 {
        assert_eq!(report["final_actor_states"][recipient]["energy"], 76);
        assert_eq!(
            report["final_actor_states"][recipient]["granted_energy"],
            76
        );
        assert_eq!(
            report["final_actor_states"][recipient]["overflow_energy"],
            0
        );
        assert_eq!(report["final_actor_states"][recipient]["spent_energy"], 0);
        assert_eq!(
            report["final_actor_states"][recipient]["charge_remainder"],
            fraction(1303, 5000)
        );
    }

    assert!(has_assumption_id(
        &report["resolved_model_assumption_ids"],
        "zero.ordinary_hit_energy_v1"
    ));
    assert!(has_assumption_id(
        &report["resolved_model_assumption_ids"],
        "zero.normal_chain_v1"
    ));
    assert!(has_assumption_id(
        &report["resolved_model_assumption_ids"],
        "zero.skill_packets_v1"
    ));
    assert!(has_assumption_id(
        &report["resolved_model_assumption_ids"],
        "zero.burst_packets_v1"
    ));
    assert!(has_assumption_id(
        &report["resolved_model_assumption_ids"],
        "zero.burst_all_in_range_v1"
    ));
}
