use super::*;

#[test]
fn forgotten_native_hp_thresholds_and_team_healing_keep_live_atk_through_continuing_cycles() {
    for (tier, boosted_atk) in [(1, 1200), (2, 1240), (3, 1280), (4, 1320), (5, 1360)] {
        let source = include_str!("../../../../../examples/forgotten-hp-cycles.nte")
            .replace("refine=1", &format!("refine={tier}"));
        let result = support::run_source_with(&source, |config| {
            for compiled in &mut config.actors {
                let actor = &mut compiled.actor;
                support::isolate_atk_damage(&mut actor.static_stats);
                actor.static_stats.base_hp = Some(1000);
                actor.static_stats.hp = 1000;
                actor.initial_hp_max = 1000;
                actor.initial_hp = 1000;
            }
            config.actors[0].actor.initial_hp = 501;
            for ((event, _), damage) in config.incoming_damage.iter_mut().zip([1, 1, 501]) {
                event.delivered_damage = damage;
            }
        });
        let report = serde_json::to_value(result.report).unwrap();
        let hits: Vec<_> = report["hit_receipts"]
            .as_array()
            .unwrap()
            .iter()
            .filter(|hit| hit["actor_index"] == 0)
            .collect();
        assert_eq!(hits.len(), 6);
        // Native Haniel Normal1 = .419 ATK. HP501 and HP500 qualify.
        // HP499 does not. Iroi supplies flat200 team ATK
        // from her base1000, so her .943*1200=1131.6 heal fills this MaxHP.
        // Her second Skill replaces the flat grant rather than stacking it.
        for (hit, atk) in hits.iter().zip([
            boosted_atk,
            boosted_atk,
            1000,
            boosted_atk + 200,
            1200,
            boosted_atk + 200,
        ]) {
            assert_eq!(
                crate::simulation::tests::support::hit_metadata(&report, hit)["packet"]["damage_effect_id"],
                "GE_Player_Haniel_Melee1_Damage"
            );
            let expected = ExactFraction::new(atk * 419, 1000).unwrap();
            assert_eq!(
                hit["non_crit_damage"],
                serde_json::to_value(expected).unwrap(),
                "tier {tier} at {}",
                hit["time_us"]
            );
        }
        let damage = report["incoming_damage_receipts"].as_array().unwrap();
        assert_eq!(
            damage
                .iter()
                .map(|receipt| receipt["hp_after"].as_u64().unwrap())
                .collect::<Vec<_>>(),
            [500, 499, 499]
        );
        assert_eq!(report["final_actor_states"][0]["hp"], 1000);
        assert_eq!(report["final_actor_states"][0]["spent_energy"], 0);
        assert!(
            report["final_actor_states"][0]["granted_energy"]
                .as_u64()
                .unwrap()
                > 10
        );
    }
}
