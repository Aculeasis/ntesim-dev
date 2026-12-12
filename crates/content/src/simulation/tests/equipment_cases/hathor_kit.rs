use super::super::{hathor_actions, hathor_burst, hathor_clock, support::run_completed as run};
use super::*;

#[test]
fn hathor_emergency_delivery_a3_a5_a6_and_resonance_6() {
    for awakening in [0, 6] {
        let mut req = hathor_burst::request(1);
        req.actors[0].talent_levels = Some([1; 3]);
        req.actors[0].awakening = ntesim_data::AwakeningSelection::prefix(awakening);
        req.actors[0].static_stats.crit_damage_bonus = Ratio {
            numerator: 1,
            denominator: 2,
        };
        req.actions = vec![
            hathor_clock::normal(0),
            hathor_actions::skill(2_000_000),
            hathor_burst::burst(4_000_000),
            hathor_clock::normal(15_000_000),
        ];
        let report = run(&req);
        let hits = report["hit_receipts"].as_array().unwrap();
        assert_eq!(hits.len(), 8);
        let (normal, skill, crossing, landing, continuation, burst_crit, normal_crit) =
            if awakening == 6 {
                // Rank 2; 2 Power gives +300 ATK in Burst. A3 + A5 = 17% during Burst; natural Gaze expiry adds the third A5 stack.
                (
                    "3013/20",
                    "3159/5",
                    "1580319/1900",
                    "4169061/950",
                    "7729/50",
                    "14222871/9500",
                    "23187/100",
                )
            } else {
                (
                    "243/2", "500/1", "6253/10", "16497/5", "243/2", "18759/20", "729/4",
                )
            };
        for (hit, expected) in hits.iter().zip([
            normal,
            skill,
            skill,
            skill,
            crossing,
            crossing,
            landing,
            continuation,
        ]) {
            assert_eq!(hit["non_crit_damage"], expected);
        }
        assert_eq!(hits[4]["crit_damage"], burst_crit);
        assert_eq!(hits[7]["crit_damage"], normal_crit);
        assert_eq!(report["final_actor_states"][0]["spent_energy"], 100);
    }
}
