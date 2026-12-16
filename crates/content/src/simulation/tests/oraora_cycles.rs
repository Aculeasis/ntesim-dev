use super::*;
use std::collections::VecDeque;

const SOURCE: &str = include_str!("../../../../../examples/oraora-puncher-cycles.nte");

#[test]
fn oraora_stacks_have_independent_deadlines_across_field_visits() {
    for (tier, per_stack) in [(1, 20), (2, 24), (3, 28), (4, 32), (5, 36)] {
        let source = SOURCE.replace("refine=1", &format!("refine={tier}"));
        let req = super::support::live_source_request(&source);
        let report = super::support::run_completed(&req);
        let mut bare_req = req.clone();
        bare_req.actors[0].gear_procs.clear();
        let bare = super::support::run_completed(&bare_req);
        let hits = report["hit_receipts"].as_array().unwrap();
        let baseline = bare["hit_receipts"].as_array().unwrap();
        assert_eq!(hits.len(), baseline.len());

        let mut events = report["trace"].as_array().unwrap().iter().filter(|event| {
            matches!(
                event["event_kind"].as_str(),
                Some("oraora_basic_attack_stack" | "oraora_stack_capped")
            )
        });
        let mut deadlines = VecDeque::new();
        let mut new_windows = 0;
        let mut ready_at = 0;
        let mut suppressed = 0;
        let mut supports = 0;
        let mut carried_into_return = false;
        for (hit, control) in hits.iter().zip(baseline) {
            assert_eq!(
                crate::simulation::tests::support::hit_metadata(&report, hit)["packet"]["damage_effect_id"],
                crate::simulation::tests::support::hit_metadata(&bare, control)["packet"]["damage_effect_id"]
            );
            assert_eq!(hit["time_us"], control["time_us"]);
            let time = hit["time_us"].as_u64().unwrap();
            let effect = crate::simulation::tests::support::hit_metadata(&report, hit)["packet"]["damage_effect_id"].as_str().unwrap();
            if effect == "ntesim.reaction.hexed_followup" {
                continue;
            }
            let base: ExactFraction =
                serde_json::from_value(control["non_crit_damage"].clone()).unwrap();
            let expected =
                if hit["actor_index"] == 0 && effect.starts_with("GE_Player_Nanally_Melee") {
                    while deadlines.front().is_some_and(|&until| until <= time) {
                        deadlines.pop_front();
                    }
                    let live = deadlines.len();
                    new_windows += usize::from(live == 0);
                    if (14_000_000..15_000_000).contains(&time) {
                        carried_into_return |= live > 0;
                    }
                    if time >= ready_at {
                        ready_at = time + 300_000;
                        let grant = events.next().unwrap();
                        assert_eq!(grant["time_us"], time);
                        assert_eq!(grant["from_actor"], 0);
                        if live == 10 {
                            assert_eq!(grant["event_kind"], "oraora_stack_capped");
                            assert_eq!(grant["data"]["stacks"], 10);
                            assert!(grant["data"].get("expires_at_us").is_none());
                        } else {
                            deadlines.push_back(time + 10_000_000);
                            assert_eq!(grant["event_kind"], "oraora_basic_attack_stack");
                            assert_eq!(grant["data"]["stacks"], deadlines.len());
                            assert_eq!(grant["data"]["expires_at_us"], time + 10_000_000);
                        }
                    } else {
                        suppressed += 1;
                    }
                    base.mul(ExactFraction::new(1000 + live as u128 * per_stack, 1000).unwrap())
                        .unwrap()
                } else {
                    supports += usize::from(effect == "GE_Player_Nanally_QTE1_Damage");
                    base
                };
            let damage: ExactFraction =
                serde_json::from_value(hit["non_crit_damage"].clone()).unwrap();
            assert_eq!(damage, expected, "T{tier} {effect} at {time}");
        }
        assert!(events.next().is_none());
        assert_eq!(supports, 2);
        assert!(new_windows >= 2);
        assert!(suppressed > 0);
        assert!(carried_into_return);
    }
}

#[test]
fn oraora_stack_damage_uses_native_tags_before_the_source_category() {
    for (actor, actions, effect, expected, admitted) in [
        (
            "nanally",
            "nanally attack; wait_until(2); nanally plunge[airtime=800ms,height_bonus%=0];",
            "GE_Player_Nanally_AirAttack1_Damage",
            510,
            2,
        ),
        (
            "linko",
            "linko attack; linko attack[hold=300ms];",
            "GE_Player_Radio072_Branch_Damage",
            1000,
            1,
        ),
    ] {
        let source = format!(
            "options stop=victory stamina_capacity=100 initial_stamina=100 stamina_use_efficiency%=1 stamina_recovery_rate=10;
            {actor} char lvl=80/80 awakening=0 talent=1,1,1 qte=1 start_energy=0;
            {actor} add weapon=fork_oulaquantao refine=1;
            target hp=100000000 def=0 resist%=0;
            active {actor};
            {actions}"
        );
        let mut request = super::support::live_source_request(&source);
        let stats = &mut request.actors[0].static_stats;
        stats.atk = Ratio {
            numerator: 1000,
            denominator: 1,
        };
        stats.crit_rate = Ratio::zero();
        stats.damage_bonus = Ratio::zero();
        stats.elemental_bonus = Ratio::zero();
        stats.elemental_bonuses.clear();

        let report = run_game_scenario(&request, &ExecutionLimits::default()).unwrap();
        assert_eq!(report["execution_completed"], true, "{report}");
        let hit = report["hit_receipts"]
            .as_array()
            .unwrap()
            .iter()
            .find(|hit| crate::simulation::tests::support::hit_metadata(&report, hit)["packet"]["damage_effect_id"] == effect)
            .unwrap();
        // After one normal, the .50 Melee-tagged plunge takes +2%. The
        // 1.00 Skill-tagged branch receives the unmodified damage amount.
        assert_eq!(
            serde_json::from_value::<ExactFraction>(hit["non_crit_damage"].clone()).unwrap(),
            ExactFraction::new(expected, 1).unwrap()
        );
        assert_eq!(
            report["trace"]
                .as_array()
                .unwrap()
                .iter()
                .filter(|entry| entry["event_kind"] == "oraora_basic_attack_stack")
                .count(),
            admitted
        );
    }
}
