use super::*;
use crate::simulation::tests::support::run_completed;

#[test]
fn haniel_a3_a5_and_resonance_6() {
    for (awakening, burst, skill, crit_rate, crit_damage) in [
        (2, "30003/20", "10001/20", "0/1", "90009/40"),
        (
            6,
            "105311583/50000",
            "35103861/50000",
            "1/5",
            "8530238223/2500000",
        ),
    ] {
        let mut req = crate::simulation::tests::support::live_source_request(&format!(
            "options stop=victory crit=fixed;
            haniel char lvl=80/80 awakening={awakening} talent=1 start_energy=120;
            target hp=100000000 def=1080 resist%=0; active haniel;
            haniel burst; haniel skill;"
        ));
        let stats = &mut req.actors[0].static_stats;
        stats.base_atk = 0;
        stats.atk = Ratio {
            numerator: 1000,
            denominator: 1,
        };
        stats.crit_rate = Ratio::zero();
        stats.crit_damage_bonus = Ratio {
            numerator: 1,
            denominator: 2,
        };
        let report = run_completed(&req);
        let hits = report["hit_receipts"].as_array().unwrap();
        assert_eq!(hits.len(), 3);
        // Ace leaves 1000.10 ATK at A2 and 1000.11 at A6 even with zero base ATK.
        // R3 selects 3.240 and 1.080 at A6.
        // A5 multiplies both Psyche packets by 1.30 and R6 adds .12 critical damage.
        for (hit, (ability, expected)) in hits.iter().zip([
            ("GA_Haniel_UltraSkill", burst),
            ("GA_Haniel_Skill", skill),
            ("GA_Haniel_Skill", skill),
        ]) {
            assert_eq!(
                crate::simulation::tests::support::hit_metadata(&report, hit)["action"]["ability_id"],
                ability
            );
            assert_eq!(hit["non_crit_damage"], expected);
            assert_eq!(hit["crit_rate"], crit_rate);
        }
        assert_eq!(hits[0]["crit_damage"], crit_damage);
    }
}
