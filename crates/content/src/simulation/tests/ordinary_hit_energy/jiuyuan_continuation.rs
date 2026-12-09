use super::owner_rotations::{assert_one_burst_spend, push_packets};
use super::*;

fn jiuyuan_continuing_request(case: &Case) -> GameScenarioRequest {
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
    req.relative_duration_us = 42_000_000;
    let chain = |start: u64| {
        [0, 299_995, 833_330, 1_699_999, 2_666_617]
            .map(|offset| mint_timed_action(start + offset, case.melee.0, case.melee.1, 0, 0, 0))
    };
    let mut actions: Vec<_> = (0..6).flat_map(|cycle| chain(cycle * 4_000_000)).collect();
    let (skill, effect, _) = case.skill.expect("Jiuyuan Skill");
    actions.push(mint_timed_action(25_000_000, skill, effect, 0, 0, 0));
    actions.push(mint_timed_action(
        28_000_000,
        "GA_Kuhara_UltraSkill",
        "GE_Player_Kuhara_UltraSkill1_Damage",
        100,
        0,
        0,
    ));
    actions.extend(chain(34_200_000));
    req.actions = actions;
    req
}

#[test]
fn jiuyuan_zero_start_skill_burst_and_continuation_rotation() {
    const NORMAL: [(&str, u64, u64); 11] = [
        ("GE_Player_Kuhara_Melee1_Damage", 187, 1),
        ("GE_Player_Kuhara_Melee2_Damage", 413, 2),
        ("GE_Player_Kuhara_Melee2_1_Damage", 159, 2),
        ("GE_Player_Kuhara_Melee3_Damage", 287, 1),
        ("GE_Player_Kuhara_Melee3_1_Damage", 87, 2),
        ("GE_Player_Kuhara_Melee3_2_Damage", 222, 1),
        ("GE_Player_Kuhara_Melee4_Damage", 108, 1),
        ("GE_Player_Kuhara_Melee4_1_Damage", 210, 1),
        ("GE_Player_Kuhara_Melee4_2_Damage", 150, 1),
        ("GE_Player_Kuhara_Melee4_3_Damage", 175, 2),
        ("GE_Player_Kuhara_Melee5_Damage", 1303, 2),
    ];
    const SKILL: [(&str, u64, u64); 6] = [
        ("GE_Player_Kuhara_Skill1_Damage", 617, 2),
        ("GE_Player_Kuhara_Skill2_Damage", 655, 2),
        ("GE_Player_Kuhara_Skill2_Damage", 655, 2),
        ("GE_Player_Kuhara_Skill2_Damage", 655, 2),
        ("GE_Player_Kuhara_Skill2_Damage", 655, 2),
        ("GE_Player_Kuhara_Skill3_Damage", 1909, 2),
    ];
    const BURST: [(&str, u64, u64); 12] = [
        ("GE_Player_Kuhara_UltraSkill1_Damage", 1059, 2),
        ("GE_Player_Kuhara_UltraSkill2_Damage", 672, 1),
        ("GE_Player_Kuhara_UltraSkill2_Damage", 672, 1),
        ("GE_Player_Kuhara_UltraSkill2_Damage", 672, 1),
        ("GE_Player_Kuhara_UltraSkill3_Damage", 209, 1),
        ("GE_Player_Kuhara_UltraSkill3_Damage", 209, 1),
        ("GE_Player_Kuhara_UltraSkill3_Damage", 209, 1),
        ("GE_Player_Kuhara_UltraSkill3_Damage", 209, 1),
        ("GE_Player_Kuhara_UltraSkill3_Damage", 209, 1),
        ("GE_Player_Kuhara_UltraSkill3_Damage", 209, 1),
        ("GE_Player_Kuhara_UltraSkill3_Damage", 209, 1),
        ("GE_Player_Kuhara_UltraSkill4_Damage", 1132, 1),
    ];
    const NORMAL_CHARGE: [u64; 11] = [1365, 1511, 581, 2099, 320, 1619, 788, 1532, 1094, 636, 4754];
    const SKILL_CHARGE: [u64; 6] = [852, 903, 903, 903, 903, 2636];

    let case = CASES
        .iter()
        .find(|case| case.owner == "character:1055")
        .unwrap();
    let req = jiuyuan_continuing_request(case);

    let mut expected_hits = Vec::new();
    for _ in 0..6 {
        push_packets(&mut expected_hits, "GA_Kuhara_Melee", &NORMAL);
    }
    push_packets(&mut expected_hits, "GA_Kuhara_Skill", &SKILL);
    push_packets(&mut expected_hits, "GA_Kuhara_UltraSkill", &BURST);
    push_packets(&mut expected_hits, "GA_Kuhara_Melee", &NORMAL);
    assert_eq!(expected_hits.len(), 95);

    let mut charge = Vec::new();
    for _ in 0..6 {
        charge.extend(NORMAL_CHARGE);
    }
    charge.extend(SKILL_CHARGE);
    charge.extend(NORMAL_CHARGE);
    assert_eq!(charge.len(), 83);

    let report = check_flow_with_spend(case, &req, &charge, &[(1, 1); 3], Some((72, 100, 100)));
    let receipts = report["hit_receipts"].as_array().unwrap();
    let direct = receipts
        .iter()
        .filter(|hit| {
            let effect = crate::simulation::tests::support::hit_metadata(&report, hit)["packet"]["damage_effect_id"].as_str().unwrap();
            effect.starts_with("GE_Player_Kuhara_Melee")
                || effect.starts_with("GE_Player_Kuhara_Skill")
                || effect.starts_with("GE_Player_Kuhara_UltraSkill")
        })
        .collect::<Vec<_>>();
    assert_eq!(direct.len(), expected_hits.len());
    let mut total = ExactFraction::new(0, 1).unwrap();
    for (hit, (ability, effect, numerator, denominator)) in direct.into_iter().zip(expected_hits) {
        assert_eq!(
            crate::simulation::tests::support::hit_metadata(&report, hit)["action"]["ability_id"],
            ability
        );
        assert_eq!(
            crate::simulation::tests::support::hit_metadata(&report, hit)["packet"]["damage_effect_id"],
            effect
        );
        assert_eq!(hit["non_crit_damage"], fraction(numerator, denominator));
        total = total
            .add(serde_json::from_value(hit["non_crit_damage"].clone()).unwrap())
            .unwrap();
    }
    assert_eq!(total, ExactFraction::new(23_341, 1).unwrap());
    assert!(
        receipts
            .iter()
            .any(|hit| crate::simulation::tests::support::hit_metadata(&report, hit)["packet"]["damage_effect_id"] == "GE_Player_Kuhara_BudBoom_Damage")
    );
    assert_one_burst_spend(&report, 28_000_000, 100);
    let boom = report["trace"]
        .as_array()
        .unwrap()
        .iter()
        .filter(|event| event["event_kind"] == "jiuyuan_bud_boom_energy")
        .collect::<Vec<_>>();
    assert_eq!(boom.len(), 1);
    assert_eq!(boom[0]["energy_change"]["gross"], 40);

    assert_eq!(report["final_actor_states"][0]["energy"], 57);
    assert_eq!(report["final_actor_states"][0]["granted_energy"], 161);
    assert_eq!(report["final_actor_states"][0]["overflow_energy"], 4);
    assert_eq!(report["final_actor_states"][0]["spent_energy"], 100);
    assert_eq!(
        report["final_actor_states"][0]["charge_remainder"],
        fraction(193, 1000)
    );

    for recipient in 1..3 {
        assert_eq!(report["final_actor_states"][recipient]["energy"], 72);
        assert_eq!(
            report["final_actor_states"][recipient]["granted_energy"],
            72
        );
        assert_eq!(
            report["final_actor_states"][recipient]["overflow_energy"],
            0
        );
        assert_eq!(report["final_actor_states"][recipient]["spent_energy"], 0);
        assert_eq!(
            report["final_actor_states"][recipient]["charge_remainder"],
            fraction(3579, 5000)
        );
    }
}
