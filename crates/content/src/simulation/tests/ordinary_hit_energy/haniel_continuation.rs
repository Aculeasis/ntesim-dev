use super::owner_rotations::{assert_hit_oracle, push_packets};
use super::*;

const CHAIN_US: u64 = 3_633_183;
const BURST_START_US: u64 = 8 * CHAIN_US + 1_309_354;

fn haniel_continuing_request(case: &Case) -> GameScenarioRequest {
    let mut req = continuation_request(case);
    req.actors[0].static_stats.crit_rate = Ratio::zero();
    req.actors[0].energy_capacity = 120;
    req.relative_duration_us = 40_000_000;

    let chain = |start| {
        [0, 887_510, 1_609_777, 2_027_383, 2_683_151]
            .map(|offset| mint_timed_action(start + offset, case.melee.0, case.melee.1, 0, 0, 0))
    };
    let mut actions: Vec<_> = (0..8).flat_map(|cycle| chain(cycle * CHAIN_US)).collect();
    let (skill_ability, skill_effect, _) = case.skill.expect("Haniel Skill");
    actions.push(mint_timed_action(
        8 * CHAIN_US,
        skill_ability,
        skill_effect,
        0,
        0,
        0,
    ));
    actions.push(mint_timed_action(
        BURST_START_US,
        "GA_Haniel_UltraSkill",
        "GE_Player_Haniel_Ultraskill1_Damage",
        120,
        0,
        20_000_000,
    ));
    actions.extend(chain(BURST_START_US + 4_240_809));
    req.actions = actions;
    req
}

#[test]
fn haniel_zero_start_skill_burst_and_continuation_rotation() {
    const NORMAL: [(&str, u64, u64); 9] = [
        ("GE_Player_Haniel_Melee1_Damage", 359, 1),
        ("GE_Player_Haniel_Melee2_Damage", 96, 1),
        ("GE_Player_Haniel_Melee2_Damage", 96, 1),
        ("GE_Player_Haniel_Melee3_Damage", 997, 2),
        ("GE_Player_Haniel_Melee4_Damage", 267, 2),
        ("GE_Player_Haniel_Melee4_Damage", 267, 2),
        ("GE_Player_Haniel_Melee4_Damage", 267, 2),
        ("GE_Player_Haniel_Melee4_Damage", 267, 2),
        ("GE_Player_Haniel_Melee5_Damage", 905, 2),
    ];
    const SKILL: [(&str, u64, u64); 2] = [
        ("GE_Player_Haniel_Skill1_Damage", 857, 1),
        ("GE_Player_Haniel_Skill1_Damage", 100_269, 100),
    ];
    // Both level 8 auras contribute 170 and Ace adds a further 0.17.
    // All following rates use 1340.17 ATK and half DEF.
    const BURST: [(&str, u64, u64); 1] =
        [("GE_Player_Haniel_Ultraskill1_Damage", 688_981_397, 200_000)];
    const CONTINUING_NORMAL: [(&str, u64, u64); 9] = [
        ("GE_Player_Haniel_Melee1_Damage", 48_112_103, 100_000),
        ("GE_Player_Haniel_Melee2_Damage", 402_051, 3125),
        ("GE_Player_Haniel_Melee2_Damage", 402_051, 3125),
        ("GE_Player_Haniel_Melee3_Damage", 133_614_949, 200_000),
        ("GE_Player_Haniel_Melee4_Damage", 35_782_539, 200_000),
        ("GE_Player_Haniel_Melee4_Damage", 35_782_539, 200_000),
        ("GE_Player_Haniel_Melee4_Damage", 35_782_539, 200_000),
        ("GE_Player_Haniel_Melee4_Damage", 35_782_539, 200_000),
        ("GE_Player_Haniel_Melee5_Damage", 24_257_077, 40_000),
    ];
    const NORMAL_CHARGE: [u64; 9] = [2625, 701, 701, 3648, 979, 979, 979, 979, 3311];
    const SKILL_CHARGE: [u64; 2] = [1800, 1800];

    let case = CASES
        .iter()
        .find(|case| case.owner == "character:1020")
        .unwrap();
    let req = haniel_continuing_request(case);

    let mut expected_hits = Vec::new();
    for _ in 0..8 {
        push_packets(&mut expected_hits, "GA_Haniel_Melee", &NORMAL);
    }
    push_packets(&mut expected_hits, "GA_Haniel_Skill", &SKILL);
    push_packets(&mut expected_hits, "GA_Haniel_UltraSkill", &BURST);
    push_packets(
        &mut expected_hits,
        "GA_Haniel_Melee",
        &CONTINUING_NORMAL[..5],
    );
    push_packets(
        &mut expected_hits,
        "GA_Haniel_Skill",
        &[("GE_Player_Haniel_Skill2_Damage", 45_967_831, 200_000)],
    );
    push_packets(
        &mut expected_hits,
        "GA_Haniel_UltraSkill",
        &[("GE_Player_Haniel_Ultraskill2_Damage", 34_442_369, 100_000)],
    );
    push_packets(
        &mut expected_hits,
        "GA_Haniel_Melee",
        &CONTINUING_NORMAL[5..6],
    );
    push_packets(
        &mut expected_hits,
        "GA_Haniel_UltraSkill",
        &[(
            "GE_Player_Haniel_UltraSkill_Extra_Damage",
            34_442_369,
            100_000,
        )],
    );
    push_packets(
        &mut expected_hits,
        "GA_Haniel_Melee",
        &CONTINUING_NORMAL[6..],
    );

    assert_eq!(expected_hits.len(), 87);

    let mut charge = Vec::new();
    for _ in 0..8 {
        charge.extend(NORMAL_CHARGE);
    }
    charge.extend(SKILL_CHARGE);
    charge.extend(NORMAL_CHARGE);
    assert_eq!(charge.len(), 83);

    let report = check_flow_with_spend(case, &req, &charge, &[(1, 1); 3], Some((74, 120, 120)));
    assert_hit_oracle(&report, &expected_hits, (630_996_741, 25_000));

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
    assert_eq!(costs[0]["time_us"], BURST_START_US);
    assert_eq!(costs[0]["energy_change"]["energy_before"], 120);
    assert_eq!(costs[0]["energy_change"]["spent"], 120);

    assert_eq!(report["final_actor_states"][0]["energy"], 15);
    assert_eq!(report["final_actor_states"][0]["granted_energy"], 137);
    assert_eq!(report["final_actor_states"][0]["overflow_energy"], 2);
    assert_eq!(report["final_actor_states"][0]["spent_energy"], 120);
    assert_eq!(
        report["final_actor_states"][0]["charge_remainder"],
        fraction(359, 500)
    );

    for recipient in 1..3 {
        assert_eq!(report["final_actor_states"][recipient]["energy"], 82);
        assert_eq!(
            report["final_actor_states"][recipient]["granted_energy"],
            82
        );
        assert_eq!(
            report["final_actor_states"][recipient]["overflow_energy"],
            0
        );
        assert_eq!(report["final_actor_states"][recipient]["spent_energy"], 0);
        assert_eq!(
            report["final_actor_states"][recipient]["charge_remainder"],
            fraction(1577, 2500)
        );
    }
}
