use super::*;

const SOURCE: &str = include_str!("../../../../../examples/spider-knowledge-cycles.nte");

#[test]
fn spider_continuing_cycles_consume_knowledge_stacks_into_team_atk_windows() {
    // At base ATK 1000, these are the frozen per-stack additions by refinement.
    for (tier, per_stack_atk) in [(1, 100), (2, 115), (3, 130), (4, 145), (5, 160)] {
        let source = SOURCE.replace("refine=1", &format!("refine={tier}"));
        let mut req = super::support::live_source_request(&source);
        for actor in &mut req.actors {
            actor.static_stats.base_atk = 1000;
            actor.static_stats.damage_bonus = Ratio::zero();
            actor.static_stats.elemental_bonus = Ratio::zero();
            actor.static_stats.elemental_bonuses.clear();
        }
        let report = super::support::run_completed(&req);
        let trace = report["trace"].as_array().unwrap();
        let casts: Vec<_> = req
            .actions
            .iter()
            .filter_map(|command| match command {
                GameActionCommand::InvokeAbility {
                    timestamp_us,
                    ability_id,
                    ..
                } if ability_id == "GA_Sagiri_UltraSkill" => Some(*timestamp_us),
                _ => None,
            })
            .collect();
        assert_eq!(casts.len(), 2);
        let windows: Vec<_> = trace
            .iter()
            .filter(|event| event["event_kind"] == "spider_team_atk")
            .collect();
        assert_eq!(windows.len(), 2);
        for ((window, time), stacks) in windows.iter().zip(&casts).zip([5, 7]) {
            assert_eq!(window["time_us"], *time);
            let percent: ExactFraction =
                serde_json::from_value(window["data"]["atk_percent"].clone()).unwrap();
            assert_eq!(
                percent,
                ExactFraction::new(stacks * per_stack_atk, 10_000).unwrap()
            );
            assert_eq!(window["data"]["duration_us"], 10_000_000);
        }
        let grants: Vec<_> = trace
            .iter()
            .filter(|event| event["event_kind"] == "spider_knowledge_stack")
            .map(|event| {
                assert_eq!(event["from_actor"], 0);
                assert_eq!(event["data"]["max_stacks"], 8);
                event["data"]["stacks"].as_u64().unwrap()
            })
            .collect();
        assert_eq!(
            grants,
            [
                1, 2, 3, 4, 5, 1, 2, 3, 4, 5, 6, 7, 8, 8, 8, 1, 2, 3, 4, 5, 6, 7
            ]
        );

        let mut bare_req = req.clone();
        bare_req.actors[0]
            .gear_procs
            .retain(|proc| !matches!(proc, GearProcConfig::SpiderTeamAtk { .. }));
        let bare = super::support::run_completed(&bare_req);
        let hits = report["hit_receipts"].as_array().unwrap();
        let baseline = bare["hit_receipts"].as_array().unwrap();
        assert_eq!(hits.len(), baseline.len());
        let mut mint_hits_in_window = [0; 2];
        for (hit, control) in hits.iter().zip(baseline) {
            assert_eq!(
                crate::simulation::tests::support::hit_metadata(&bare, hit)["packet"]["damage_effect_id"],
                crate::simulation::tests::support::hit_metadata(&bare, control)["packet"]["damage_effect_id"]
            );
            assert_eq!(hit["time_us"], control["time_us"]);
            let damage: ExactFraction =
                serde_json::from_value(hit["non_crit_damage"].clone()).unwrap();
            let base: ExactFraction =
                serde_json::from_value(control["non_crit_damage"].clone()).unwrap();
            let time = support::world_time_at(&report, hit["time_us"].as_u64().unwrap());
            let window = casts.iter().position(|&start| {
                let start = support::world_time_at(&report, start);
                (start..start + 10_000_000).contains(&time)
            });
            let expected = if let Some(window) = window.filter(|_| {
                hit["actor_index"] == 1
                    && crate::simulation::tests::support::hit_metadata(&bare, hit)["packet"]["damage_effect_id"]
                        .as_str()
                        .unwrap()
                        .starts_with("GE_Player_Mint_Melee")
            }) {
                mint_hits_in_window[window] += 1;
                let coefficient = ExactFraction::from_ratio(
                    serde_json::from_value(hit["scaling_rate"].clone()).unwrap(),
                )
                .unwrap();
                base.add(
                    coefficient
                        .mul(ExactFraction::new([5, 7][window] * per_stack_atk, 10).unwrap())
                        .unwrap(),
                )
                .unwrap()
            } else if hit["actor_index"] == 1
                && crate::simulation::tests::support::hit_metadata(&bare, hit)["packet"]["damage_effect_id"]
                    .as_str()
                    .unwrap()
                    .starts_with("GE_Player_Mint_Melee")
            {
                base
            } else {
                continue;
            };
            assert_eq!(damage, expected, "tier {tier} at {time}");
        }
        assert!(mint_hits_in_window.into_iter().all(|count| count > 0));
        assert_eq!(report["final_actor_states"][0]["spent_energy"], 240);
        assert_eq!(report["final_actor_states"][0]["energy_conserved"], true);
        assert!(
            support::final_buffs(&report)
                .iter()
                .all(|buff| buff["id"] != "spider.knowledge")
        );
    }
}
