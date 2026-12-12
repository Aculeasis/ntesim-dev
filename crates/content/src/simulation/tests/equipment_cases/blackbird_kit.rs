use super::super::{blackbird_support, support::run_completed as run};
use super::*;

#[test]
fn blackbird_qualified_support_and_form_keep_their_own_awakened_damage_rules() {
    for awakening in [0, 6] {
        let mut req = blackbird_support::request(1);
        req.actors[1].awakening = ntesim_data::AwakeningSelection::prefix(awakening);
        req.actors[1].talent_levels = Some([1; 3]);
        req.actors[1].purchased_qte_level = Some(1);
        req.actors[1].initial_energy = 100;
        req.actors[1].static_stats.crit_damage_bonus = Ratio::zero();
        req.actions.extend([
            blackbird_action(
                2_000_000,
                "GA_BlackBird_Skill",
                "GE_Player_BlackBird_Skill_Damage",
                0,
            ),
            blackbird_action(
                4_000_000,
                "GA_BlackBird_UltraSkill",
                "GE_Player_BlackBird_UltraSkill_Damage",
                100,
            ),
            blackbird_action(
                31_000_000,
                "GA_BlackBird_Melee",
                "GE_Player_BlackBird_Melee1_Damage",
                0,
            ),
        ]);
        req.relative_duration_us = 34_000_000;
        let report = run(&req);
        let hits: Vec<_> = report["hit_receipts"]
            .as_array()
            .unwrap()
            .iter()
            .filter(|hit| {
                crate::simulation::tests::support::hit_metadata(&report, hit)["packet"]["damage_effect_id"] != "GE_Player_BlackBird_SkillAssist_Damage"
                    && crate::simulation::tests::support::hit_metadata(&report, hit)["packet"]["damage_effect_id"]
                        .as_str()
                        .unwrap()
                        .starts_with("GE_Player_BlackBird_")
            })
            .collect();
        assert_eq!(
            hits.len(),
            15,
            "{:?}",
            hits.iter()
                .map(|hit| (
                    &hit["command_index"],
                    &crate::simulation::tests::support::hit_metadata(&report, hit)["packet"]["damage_effect_id"],
                    &hit["non_crit_damage"]
                ))
                .collect::<Vec<_>>()
        );
        assert_eq!(hits[0]["switch_origin"]["kind"], "support");
        assert_eq!(hits[0]["non_crit_damage"], "1000/1");
        assert_eq!(
            hits[0]["crit_damage"],
            if awakening == 6 { "1300/1" } else { "1000/1" }
        );
        let (skill, burst, normal) = if awakening == 6 {
            // Support starts A5's -8% RES (29/27). The Burst marker also
            // grants additive +12% general and +25% Psyche damage.
            ("1160/1", "111244/125", "254272/1125")
        } else {
            ("500/1", "1401/5", "237/2")
        };
        for hit in &hits[1..5] {
            assert_eq!(hit["non_crit_damage"], skill);
        }
        for hit in &hits[5..14] {
            assert_eq!(hit["non_crit_damage"], burst);
        }
        assert_eq!(hits[14]["non_crit_damage"], normal);
        assert_eq!(report["final_actor_states"][1]["spent_energy"], 100);
    }
}

fn blackbird_action(time: u64, ability: &str, packet: &str, cost: u64) -> GameActionCommand {
    super::super::support::make_action(time, 1, ability, packet, cost, 0)
}
