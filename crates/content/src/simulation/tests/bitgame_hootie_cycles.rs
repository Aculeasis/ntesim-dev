use super::*;
use serde_json::json;

#[test]
fn bitgame_refinements_use_real_off_field_ensembles_across_continuing_cycles() {
    for (tier, numerator, denominator) in [
        (1, 624, 5),
        (2, 3146, 25),
        (3, 3172, 25),
        (4, 3198, 25),
        (5, 3224, 25),
    ] {
        let source = include_str!("../../../../../examples/bitgame-hootie-cycles.nte")
            .replace("refine=1", &format!("refine={tier}"));
        let result = support::run_source_with(&source, |config| {
            for compiled in &mut config.actors {
                support::isolate_atk_damage(&mut compiled.actor.static_stats);
            }
        });
        let report = serde_json::to_value(result.report).unwrap();
        let hits = report["hit_receipts"].as_array().unwrap();
        let ensemble: Vec<_> = hits
            .iter()
            .filter(|hit| crate::simulation::tests::support::hit_metadata(&report, hit)["packet"]["damage_effect_id"] == crate::characters::haniel::hootie::ENSEMBLE)
            .collect();
        assert_eq!(ensemble.len(), 8); // Four uncapped two-recipient packets, two per speaker.
        for hit in ensemble {
            assert_eq!(hit["actor_index"], 0);
            let retained = support::fraction(110 + 2 * tier, 100);
            assert_eq!(
                support::exact(&hit["non_crit_damage"]),
                support::fraction(220, 1).mul(retained).unwrap()
            );
        }
        let mint = hits.iter().find(|hit| hit["actor_index"] == 1).unwrap();
        // .104 * (1000 * (1 + off-field base) + 100 Hootie flat ATK).
        assert_eq!(
            mint["non_crit_damage"],
            json!(format!("{}/{}", numerator, denominator))
        );
        let buffs = crate::simulation::tests::support::final_buffs(&report);
        let stacks = buffs
            .iter()
            .find(|buff| buff["id"] == "buff_fork_BitGame_off_field_stack")
            .unwrap();
        assert_eq!(stacks["stacks"], 2); // Re-entering Haniel cleared cycle one's two stacks.
        let grants: Vec<_> = report["trace"]
            .as_array()
            .unwrap()
            .iter()
            .filter(|event| event["event_kind"] == "bit_game_off_field_stack")
            .collect();
        assert_eq!(grants.len(), 4); // Same-time AoE does not double proc the 2s ICD.
    }
}
