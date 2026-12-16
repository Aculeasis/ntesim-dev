use super::*;
use crate::simulation::tests::support::run_completed;
use serde_json::json;

#[test]
fn aurelia_cadenza_a1_a3_a5_and_resonance_6() {
    for (awakening, skill, chorus, finale, normal) in
        [(0, 1000, 890, 552, 347), (6, 1080, 961, 596, 375)]
    {
        let mut req = crate::simulation::tests::support::live_source_request(&format!(
            "options stop=victory crit=fixed;
            aurelia char lvl=80/80 awakening={awakening} talent=1,1,1 qte=1 start_energy=120;
            target hp=100000000 def=1080 resist%=0; active aurelia;
            aurelia skill; aurelia burst;
            wait_until(18); aurelia attack; wait_until(22); aurelia attack;"
        ));
        let stats = &mut req.actors[0].static_stats;
        stats.base_atk = 1000;
        stats.atk = Ratio {
            numerator: 1000,
            denominator: 1,
        };
        stats.crit_rate = Ratio::zero();

        let report = run_completed(&req);
        assert_eq!(report["invariants_passed"], true);
        let hits = report["hit_receipts"].as_array().unwrap();
        assert_eq!(hits.len(), 9);
        let (psyche, burst_bonus, atk_pct, cadenza_crit, burst_crit) = if awakening == 6 {
            (108, 128, 110, "3/20", "3/10")
        } else {
            (100, 100, 100, "0/1", "0/1")
        };
        let expected = |coefficient: u128, stats: u128, bonus: u128| {
            json!(ExactFraction::new(coefficient * stats * bonus, 20_000).unwrap())
        };
        assert_eq!(
            crate::simulation::tests::support::hit_metadata(&report, &hits[0])["action"]["ability_id"],
            "GA_Mitsuki_Skill"
        );
        assert_eq!(hits[0]["non_crit_damage"], expected(skill, 100, psyche));
        assert_eq!(hits[0]["crit_rate"], cadenza_crit);
        // A6's Skill finish contributes ten Crescendo stacks to the Burst.
        for (hit, coefficient) in hits[1..7]
            .iter()
            .zip([chorus, chorus, chorus, chorus, chorus, finale])
        {
            assert_eq!(
                crate::simulation::tests::support::hit_metadata(&report, hit)["action"]["ability_id"],
                "GA_Mitsuki_UltraSkill"
            );
            assert_eq!(
                hit["non_crit_damage"],
                expected(coefficient, atk_pct, burst_bonus)
            );
            assert_eq!(hit["crit_rate"], burst_crit);
        }
        // By 18s Cadenza has expired. The 15s Psyche bonus outlasts it.
        assert_eq!(hits[7]["crit_rate"], "0/1");
        assert_eq!(hits[7]["non_crit_damage"], expected(normal, 100, psyche));
        assert_eq!(hits[8]["non_crit_damage"], expected(normal, 100, 100));
    }
}
