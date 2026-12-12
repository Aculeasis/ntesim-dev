use super::edgar_full::{burst, hold, request, skill};
use crate::simulation::tests::support::run_completed as run;

#[test]
fn edgar_held_skill_uses_the_aimed_dummy_and_burst_hits_all_living_dummies() {
    for (talent_levels, aimed) in [(Some([1; 3]), 0), (None, 1)] {
        let mut req = request(2);
        req.actors[0].talent_levels = talent_levels;
        req.actors[0].purchased_skill_level = 1;
        req.actions = vec![skill(0)];
        req.aim_targets.insert(0, aimed);
        hold(&mut req, 0, 4_900_000);
        let report = run(&req);
        let hits = report["hit_receipts"].as_array().unwrap();
        assert_eq!(hits.len(), 7);
        for hit in hits {
            assert_eq!(hit["target_index"], aimed);
        }

        req.actions = vec![burst(0)];
        req.hold_inputs.clear();
        let report = run(&req);
        let hits = report["hit_receipts"].as_array().unwrap();
        assert_eq!(hits.len(), 2);
        assert_eq!(hits[0]["target_index"], aimed);
        assert_eq!(hits[1]["target_index"], 1 - aimed);
    }
}
