use super::super::edgar_full;
use crate::simulation::tests::support::run_completed;

#[test]
fn edgar_skill_during_wake_preserves_the_native_damage_and_heal_zones() {
    for (awakening, burst, skill) in [
        (0, "2000/1", "400/1"),
        (1, "2000/1", "400/1"),
        (4, "2160/1", "648/1"),
        (6, "2160/1", "648/1"),
    ] {
        let mut req = edgar_full::request(1);
        req.actors[0].awakening = ntesim_data::AwakeningSelection::prefix(awakening);
        super::super::edgar_actions::set_a5_vitals(&mut req.actors[0], 13_000);
        req.actors[0].initial_hp = 1000;
        req.actions = vec![
            edgar_full::normal(0),
            edgar_full::burst(2_000_000),
            edgar_full::skill(6_000_000),
        ];
        let report = run_completed(&req);
        let hits = report["hit_receipts"].as_array().unwrap();
        assert_eq!(hits.len(), 3);
        assert_eq!(hits[0]["non_crit_damage"], "309/2");
        assert_eq!(hits[1]["non_crit_damage"], burst);
        assert_eq!(hits[2]["non_crit_damage"], skill);
        let wake = edgar_full::heals(&report, "edgar_field_heal");
        let contact = hits[2]["time_us"].as_u64().unwrap();
        assert!(wake.first().unwrap()["time_us"].as_u64().unwrap() < contact);
        assert!(wake.last().unwrap()["time_us"].as_u64().unwrap() > contact);
        assert_eq!(report["final_actor_states"][0]["spent_energy"], 100);
    }
}
