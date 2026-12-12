use super::super::{chaos_support, support::make_action, support::run_completed as run};
use super::*;

#[test]
fn chaos_qualified_support_leads_into_the_native_skill_and_burst_warrant() {
    for awakening in [0, 6] {
        let mut req = chaos_support::request();
        req.targets.truncate(1);
        req.actors[0].awakening = ntesim_data::AwakeningSelection::prefix(awakening);
        req.actors[0].talent_levels = Some([1; 3]);
        req.actors[0].purchased_qte_level = Some(1);
        req.actors[0].initial_energy = 100;
        req.actors[0].static_stats.crit_damage_bonus = Ratio::zero();
        req.actions.extend([
            make_action(
                22_000_000,
                0,
                "GA_Chaos071_Skill",
                "GE_Player_Chaos_Skill1_Damage",
                0,
                0,
            ),
            make_action(
                24_000_000,
                0,
                "GA_Chaos071_UltraSkill",
                "GE_Player_Chaos_UltraSkill1_Damage",
                100,
                0,
            ),
            make_action(
                41_100_000,
                0,
                "GA_Chaos071_Melee",
                "GE_Player_Chaos_Melee1_Damage",
                0,
                0,
            ),
        ]);
        req.relative_duration_us = 44_000_000;
        let report = run(&req);
        let hits = report["hit_receipts"].as_array().unwrap();
        assert_eq!(hits.len(), 9);
        assert_eq!(hits[0]["switch_origin"]["kind"], "support");
        assert_eq!(hits[0]["non_crit_damage"], "1300/1");
        let (skill1, skill2, burst1, burst2, normal, burst_crit) = if awakening == 6 {
            (
                "810/1", "23490/11", "1250/1", "31420/11", "1970/11", "1625/1",
            )
        } else {
            (
                "2145/4", "5655/4", "16549/20", "37817/20", "1183/10", "16549/20",
            )
        };
        for (hit, expected) in hits[1..].iter().zip([
            skill1, skill2, burst1, burst1, burst1, burst1, burst2, normal,
        ]) {
            assert_eq!(hit["non_crit_damage"], expected);
        }
        assert_eq!(hits[3]["crit_damage"], burst_crit);
        assert_eq!(report["final_actor_states"][0]["spent_energy"], 100);
    }
}
