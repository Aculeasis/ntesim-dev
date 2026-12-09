use super::owner_rotations::{assert_hit_oracle, push_packets};
use super::*;

fn adler_continuing_request(case: &Case) -> GameScenarioRequest {
    let mut req = request(case, false);
    req.action_timing = crate::simulation::GameActionTiming::Source;
    req.actors[0].talent_levels = Some([8; 3]);
    req.actors[0].static_stats.base_atk = 1000;
    req.actors[0].static_stats.atk = Ratio {
        numerator: 1000,
        denominator: 1,
    };
    req.actors[0].static_stats.base_def = Some(1000);
    req.actors[0].static_stats.def = 1000;
    req.actors[0].static_stats.def_percent = Ratio::zero();
    req.actors[0].static_stats.def_flat = Ratio::zero();
    req.actors[0].static_stats.damage_bonus = Ratio::zero();
    req.actors[0].static_stats.elemental_bonus = Ratio::zero();
    req.actors[0].static_stats.elemental_bonuses.clear();
    req.actors[0].static_stats.crit_rate = Ratio::zero();
    req.actors[0].initial_energy = 0;
    req.actors[0].energy_capacity = 120;
    req.targets[0].hp_max = 100_000_000;
    req.targets[0].hp_current = 100_000_000;
    req.targets[0].defense = 1080;
    req.targets[0].resistance = Ratio::zero();
    req.relative_duration_us = 49_000_000;

    let chain = |start: u64| {
        [0, 1_080_578, 1_947_881, 3_332_047, 4_729_824]
            .map(|offset| mint_timed_action(start + offset, case.melee.0, case.melee.1, 0, 0, 0))
    };
    let mut actions: Vec<_> = (0..6).flat_map(|cycle| chain(cycle * 5_732_029)).collect();
    let (skill, effect, _) = case.skill.expect("Adler Skill");
    actions.push(mint_timed_action(34_500_000, skill, effect, 0, 0, 0));
    actions.push(mint_timed_action(
        37_000_000,
        "GA_Adler_UltraSkill",
        "GE_Player_Adler_UltraSkill_Damage",
        120,
        0,
        0,
    ));
    actions.extend(chain(40_100_000));
    req.actions = actions;
    req
}

#[test]
fn adler_zero_start_skill_burst_and_continuation_rotation() {
    const NORMAL: [(&str, u64, u64); 13] = [
        ("GE_Player_Adler_Melee1_Damage", 172, 1),
        ("GE_Player_Adler_Melee2_Damage", 989, 2),
        ("GE_Player_Adler_Melee3_Damage", 132, 1),
        ("GE_Player_Adler_Melee3_Damage", 132, 1),
        ("GE_Player_Adler_Melee3_Damage", 132, 1),
        ("GE_Player_Adler_Melee3_Damage", 132, 1),
        ("GE_Player_Adler_Melee3_Damage", 132, 1),
        ("GE_Player_Adler_Melee3_Damage", 132, 1),
        ("GE_Player_Adler_Melee3_Damage", 132, 1),
        ("GE_Player_Adler_Melee4_1_Damage", 375, 2),
        ("GE_Player_Adler_Melee4_2_Damage", 198, 1),
        ("GE_Player_Adler_Melee4_3_Damage", 1279, 2),
        ("GE_Player_Adler_Melee5_Damage", 750, 1),
    ];
    const SKILL_INITIAL: [(&str, u64, u64); 3] = [
        ("GE_Player_Adler_Skill3_Damage", 1008, 1),
        ("GE_Player_Adler_Skill3_Damage", 1008, 1),
        ("GE_Player_Adler_Skill2_Damage", 1008, 1),
    ];
    // Both the initial contacts and the ten DoT ticks capture 20 Karma at 2% each.
    const SKILL_TICK: [(&str, u64, u64); 10] = [("GE_Player_Adler_Skill_Damage", 7203, 25); 10];
    const BURST: [(&str, u64, u64); 10] = [
        ("GE_Player_Adler_UltraSkill_Damage", 5142, 5),
        ("GE_Player_Adler_UltraSkill_Damage", 5142, 5),
        ("GE_Player_Adler_UltraSkill_Damage", 5142, 5),
        ("GE_Player_Adler_UltraSkill_Damage", 5142, 5),
        ("GE_Player_Adler_UltraSkill_Damage", 5142, 5),
        ("GE_Player_Adler_UltraSkill_Damage1", 5142, 5),
        ("GE_Player_Adler_UltraSkill_Damage1", 5142, 5),
        ("GE_Player_Adler_UltraSkill_Damage1", 5142, 5),
        ("GE_Player_Adler_UltraSkill_Damage1", 5142, 5),
        ("GE_Player_Adler_UltraSkill_Damage1", 5142, 5),
    ];
    const NORMAL_CHARGE: [u64; 13] = [
        1254, 3599, 963, 963, 963, 963, 963, 963, 963, 1364, 1440, 4659, 5458,
    ];
    const SKILL_CHARGE: [u64; 1] = [4000];

    let case = CASES
        .iter()
        .find(|case| case.owner == "character:1033")
        .unwrap();
    let req = adler_continuing_request(case);

    let mut expected_hits = Vec::new();
    for _ in 0..6 {
        push_packets(&mut expected_hits, "GA_Adler_Melee", &NORMAL);
    }
    push_packets(&mut expected_hits, "GA_Adler_Skill", &SKILL_INITIAL);
    push_packets(&mut expected_hits, "GA_Adler_Skill", &SKILL_TICK);
    push_packets(&mut expected_hits, "GA_Adler_UltraSkill", &BURST);
    push_packets(&mut expected_hits, "GA_Adler_Melee", &NORMAL);
    assert_eq!(expected_hits.len(), 114);

    let mut charge = Vec::new();
    for _ in 0..6 {
        charge.extend(NORMAL_CHARGE);
    }
    charge.extend(SKILL_CHARGE);
    charge.extend(NORMAL_CHARGE);
    assert_eq!(charge.len(), 92);

    let mut report = check_flow_with_spend(case, &req, &charge, &[(1, 1); 3], Some((79, 120, 120)));
    assert_eq!(report["hits_settled"], 114);
    // Skill ticks coexist with the Burst and the next Normal chain.
    report["hit_receipts"]
        .as_array_mut()
        .unwrap()
        .sort_by_key(|hit| hit["command_index"].as_u64().unwrap());
    assert_hit_oracle(&report, &expected_hits, (397_477, 10));

    let costs = report["trace"]
        .as_array()
        .unwrap()
        .iter()
        .filter(|event| {
            event["energy_change"]["source"] == "ability_cost"
                && event["energy_change"]["spent"] == 120
        })
        .collect::<Vec<_>>();
    assert_eq!(costs.len(), 1);
    assert_eq!(costs[0]["time_us"], 37_000_000);
    assert_eq!(costs[0]["energy_change"]["energy_before"], 120);
    assert_eq!(costs[0]["energy_change"]["spent"], 120);

    assert_eq!(report["final_actor_states"][0]["energy"], 24);
    assert_eq!(report["final_actor_states"][0]["granted_energy"], 175);
    assert_eq!(report["final_actor_states"][0]["overflow_energy"], 31);
    assert_eq!(report["final_actor_states"][0]["spent_energy"], 120);
    assert_eq!(
        report["final_actor_states"][0]["charge_remainder"],
        fraction(121, 200)
    );

    for recipient in 1..3 {
        assert_eq!(report["final_actor_states"][recipient]["energy"], 100);
        assert_eq!(
            report["final_actor_states"][recipient]["granted_energy"],
            105
        );
        assert_eq!(
            report["final_actor_states"][recipient]["overflow_energy"],
            5
        );
        assert_eq!(report["final_actor_states"][recipient]["spent_energy"], 0);
        assert_eq!(
            report["final_actor_states"][recipient]["charge_remainder"],
            fraction(363, 1000)
        );
    }
}
