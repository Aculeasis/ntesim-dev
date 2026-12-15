use super::*;
use crate::simulation::tests::support::run_completed;

#[test]
fn crimson_fury_uses_the_boss_entry_for_every_target_when_aimed_at_a_boss() {
    let mut req = request();
    let mut other = req.targets[0].clone();
    other.target_index = 1;
    req.targets.push(other);
    req.targets[0].is_boss = true;
    req.actions = vec![make_action(
        0,
        0,
        "GA_Shinku_UltraSkill",
        "GE_Player_Shinku_UltraSkill1_Damage",
        0,
        20_000_000,
    )];
    let report = run_completed(&req);
    let hits = report["hit_receipts"].as_array().unwrap();
    assert_eq!(hits.len(), 14);
    for (target, numerator) in [(0, 13), (1, 18)] {
        let received: Vec<_> = hits
            .iter()
            .filter(|h| h["target_index"] == target)
            .collect();
        assert_eq!(received.len(), 7);
        // Both targets receive Surging Crimson. Only the ordinary target gets Wrathscale.
        for (hit, (id, rate)) in received.iter().zip([
            (1, 185),
            (3, 550),
            (3, 550),
            (3, 550),
            (3, 550),
            (3, 550),
            (7, 3065),
        ]) {
            let metadata = crate::simulation::tests::support::hit_metadata(&report, hit);
            assert_eq!(
                metadata["packet"]["damage_effect_id"],
                format!("GE_Player_Shinku_UltraSkill{id}_Damage")
            );
            assert_eq!(hit["non_crit_damage"], fraction_json(rate * numerator, 20));
        }
    }
}

#[test]
fn shinku_multi_target_skill_and_burst_delivery() {
    let mut req = request();
    req.actors[0].initial_energy = 60;
    let mut target2 = req.targets[0].clone();
    target2.target_index = 1;
    req.targets.push(target2);

    req.actions = vec![
        make_action(
            0,
            0,
            "GA_Shinku_Skill",
            "GE_Player_Shinku_Skill1_1_Damage",
            0,
            3_000_000,
        ),
        make_action(
            1_000_000,
            0,
            "GA_Shinku_UltraSkill",
            "GE_Player_Shinku_UltraSkill1_Damage",
            0,
            20_000_000,
        ),
    ];
    req.relative_duration_us = 3_000_000;
    let report = run_completed(&req);

    // Skill: 3 hits * 2 targets = 6 hits
    // Burst: 9 hits * 2 targets = 18 hits
    // Total = 24 hits settled
    assert_eq!(report["hits_settled"], 24);

    let hits = report["hit_receipts"].as_array().unwrap();
    let skill_hits = hits
        .iter()
        .filter(|h| {
            crate::simulation::tests::support::hit_metadata(&report, h)["action"]["ability_id"]
                == "GA_Shinku_Skill"
        })
        .collect::<Vec<_>>();
    assert_eq!(skill_hits.len(), 6);
    assert_eq!(
        skill_hits.iter().filter(|h| h["target_index"] == 0).count(),
        3
    );
    assert_eq!(
        skill_hits.iter().filter(|h| h["target_index"] == 1).count(),
        3
    );

    let burst_hits = hits
        .iter()
        .filter(|h| {
            crate::simulation::tests::support::hit_metadata(&report, h)["action"]["ability_id"]
                == "GA_Shinku_UltraSkill"
        })
        .collect::<Vec<_>>();
    assert_eq!(burst_hits.len(), 18);
    assert_eq!(
        burst_hits.iter().filter(|h| h["target_index"] == 0).count(),
        9
    );
    assert_eq!(
        burst_hits.iter().filter(|h| h["target_index"] == 1).count(),
        9
    );
}
