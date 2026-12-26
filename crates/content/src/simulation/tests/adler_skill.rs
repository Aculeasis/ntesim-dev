use super::adler_actions::{def_action, request};
use super::*;
use crate::simulation::tests::support::make_action;
use crate::simulation::tests::support::run_completed;
use serde_json::json;

const SKILL_ARRIVAL_US: u64 = 683_512;
const SKILL_READY_US: u64 = 16_049_439;

fn skill(at: u64) -> GameActionCommand {
    def_action(
        at,
        "GA_Adler_Skill",
        "GE_Player_Adler_Skill2_Damage",
        Ratio::one(),
    )
}

#[test]
fn adler_skill_captures_and_clears_karma_in_final_damage_zone() {
    let mut req = request();
    req.actors[0].awakening = ntesim_data::AwakeningSelection::prefix(2);
    req.actors[0].static_stats.base_def = Some(1000);
    req.actors[0].static_stats.def = 1000;
    req.actors[0].static_stats.damage_bonus = Ratio {
        numerator: 1,
        denominator: 2,
    };
    req.actors[0].initial_energy = 120;
    req.actors[0].energy_capacity = 120;
    req.targets[0].hp_current = 1_000_000;
    req.targets[0].hp_max = 1_000_000;
    req.targets[0].defense = 1080;
    req.targets[0].level = 80;
    req.targets[0].resistance = Ratio::zero();
    req.relative_duration_us = 32_000_000;
    req.actions = vec![
        make_action(
            0,
            0,
            "GA_Adler_UltraSkill",
            "GE_Player_Adler_UltraSkill_Damage",
            120,
            0,
        ),
        skill(3_100_000),
        make_action(
            4_100_000,
            0,
            "GA_Adler_Melee",
            "GE_Player_Adler_Melee1_Damage",
            0,
            0,
        ),
        skill(22_250_000),
    ];

    let report = run_completed(&req);
    let hits = report["hit_receipts"].as_array().unwrap();
    let skill_hits = hits
        .iter()
        .filter(|hit| {
            crate::simulation::tests::support::hit_metadata(&report, hit)["action"]["ability_id"]
                == "GA_Adler_Skill"
        })
        .collect::<Vec<_>>();
    assert_eq!(skill_hits.len(), 26);
    // Both casts use .7 × 1200 DEF × half mitigation × 1.5 additive damage.
    // A2 converts the 20 Burst stacks into a 1.6 final multiplier, then one Normal into 1.03.
    for (command, damage) in [(1, "1008/1"), (3, "6489/10")] {
        let direct: Vec<_> = skill_hits
            .iter()
            .filter(|hit| {
                hit["command_index"] == command
                    && crate::simulation::tests::support::hit_metadata(&report, hit)["packet"]["damage_effect_id"] != "GE_Player_Adler_Skill_Damage"
            })
            .collect();
        assert_eq!(direct.len(), 3);
        assert!(direct.iter().all(|hit| hit["non_crit_damage"] == damage));
    }
    let normal = hits
        .iter()
        .find(|hit| {
            crate::simulation::tests::support::hit_metadata(&report, hit)["action"]["ability_id"]
                == "GA_Adler_Melee"
        })
        .unwrap();
    assert_eq!(normal["non_crit_damage"], json!("603/4"));
    assert_eq!(report["final_actor_states"][0]["spent_energy"], 120);
}

#[test]
fn selected_effects_bind_individual_adler_effects_and_count_only_resonance() {
    let execute = |effects: &[u8]| {
        let mut req = request();
        req.actors[0].awakening =
            ntesim_data::AwakeningSelection::selected(effects.iter().copied()).unwrap();
        req.actors[0].initial_energy = 120;
        req.actors[0].energy_capacity = 120;
        req.actors[0].static_stats.base_def = Some(1000);
        req.actors[0].static_stats.def = 1000;
        req.targets[0].defense = 0;
        req.targets[0].resistance = Ratio::zero();
        req.relative_duration_us = 10_001_000;
        req.actions = vec![
            make_action(
                0,
                0,
                "GA_Adler_UltraSkill",
                "GE_Player_Adler_UltraSkill_Damage",
                120,
                0,
            ),
            skill(3_100_000),
        ];
        run_game_scenario(&req, &ExecutionLimits::default()).unwrap()
    };

    let only_a5 = execute(&[5]);
    let a1_a2_a5 = execute(&[5, 2, 1]);
    let no_effects = execute(&[]);
    assert_eq!(only_a5["final_actor_states"][0]["energy"], 24);
    assert_eq!(no_effects["final_actor_states"][0]["energy"], 4);
    assert_eq!(
        only_a5["final_actor_states"][0]["energy"].as_u64().unwrap()
            - no_effects["final_actor_states"][0]["energy"]
                .as_u64()
                .unwrap(),
        20
    );
    assert_eq!(
        only_a5["trace"]
            .as_array()
            .unwrap()
            .iter()
            .filter(|event| event["energy_change"]["source"] == "adler_a5")
            .count(),
        1
    );
    let a5_refund = only_a5["trace"]
        .as_array()
        .unwrap()
        .iter()
        .find(|event| event["energy_change"]["source"] == "adler_a5")
        .unwrap();
    assert_eq!(a5_refund["energy_change"]["gross"], 20);
    let first_skill = |report: &serde_json::Value| {
        report["hit_receipts"]
            .as_array()
            .unwrap()
            .iter()
            .find(|hit| {
                crate::simulation::tests::support::hit_metadata(report, hit)["action"]["ability_id"] == "GA_Adler_Skill"
                    && crate::simulation::tests::support::hit_metadata(report, hit)["packet"]["damage_effect_id"] == "GE_Player_Adler_Skill2_Damage"
            })
            .unwrap()["non_crit_damage"]
            .clone()
    };
    let baseline = first_skill(&only_a5);
    assert_eq!(first_skill(&no_effects), baseline);
    let selected = first_skill(&a1_a2_a5);
    let baseline_exact: crate::simulation::ExactFraction =
        serde_json::from_value(baseline.clone()).unwrap();
    let selected_exact: crate::simulation::ExactFraction =
        serde_json::from_value(selected.clone()).unwrap();
    assert_eq!(
        selected_exact.numerator * baseline_exact.denominator * 125,
        baseline_exact.numerator * selected_exact.denominator * 216,
        "selected {selected}, baseline {baseline}"
    );
}

#[test]
fn adler_aim_and_normal_grant_distinct_karma_before_the_next_skill() {
    for (effect, count, zero_attack, expected_pct) in [
        ("GE_Player_Adler_Aim_Damage", 1, false, 104),
        ("GE_Player_Adler_Melee1_Damage", 1, false, 102),
        ("GE_Player_Adler_Aim_Damage", 11, false, 140),
        ("GE_Player_Adler_Melee1_Damage", 1, true, 100),
    ] {
        let mut req = request();
        req.actors[0].static_stats.base_def = Some(1000);
        req.actors[0].static_stats.def = 1000;
        if zero_attack {
            req.actors[0].static_stats.atk = Ratio::zero();
        }
        req.targets[0].defense = 1080;
        req.targets[0].hp_current = 100_000;
        req.targets[0].hp_max = 100_000;
        req.actions = (0..count)
            .map(|index| make_action(index * 1_100_000, 0, "GA_Adler_Melee", effect, 0, 0))
            .collect();
        req.actions.push(skill(count * 1_100_000));
        let report = super::support::run_completed(&req);
        let hit = report["hit_receipts"]
            .as_array()
            .unwrap()
            .iter()
            .find(|h| {
                h["command_index"] == count
                    && crate::simulation::tests::support::hit_metadata(&report, h)["packet"]["damage_effect_id"] == "GE_Player_Adler_Skill2_Damage"
            })
            .unwrap();
        // B4 raises DEF to 1200. Skill2 deals .7 × 1200 × .5 before Karma.
        assert_eq!(
            hit["non_crit_damage"],
            json!(ExactFraction::new(420 * expected_pct, 100).unwrap())
        );
    }
}

#[test]
fn adler_skill_ticks_continue_off_field_and_stop_after_owner_or_target_defeat() {
    let mut off_field = request();
    off_field.actors[0].static_stats.base_def = Some(1000);
    off_field.actors[0].static_stats.def = 1000;
    let mut ally = off_field.actors[0].clone();
    ally.slot = 1;
    ally.character_id = "character:1019".into();
    off_field.actors.push(ally);
    off_field.actions = vec![def_action(
        0,
        "GA_Adler_Skill",
        "GE_Player_Adler_Skill2_Damage",
        Ratio::one(),
    )];
    off_field.actions.push(GameActionCommand::SwitchActor {
        timestamp_us: 900_000,
        target_actor_index: 1,
        cooldown_us: 0,
    });
    off_field.relative_duration_us = 1_673_512;
    let report = run_game_scenario(&off_field, &ExecutionLimits::default()).unwrap();
    assert_eq!(report["final_buff_state"]["active_actor_index"], 1);
    assert!(report["hit_receipts"].as_array().unwrap().iter().any(|h| {
        crate::simulation::tests::support::hit_metadata(&report, h)["packet"]["damage_effect_id"]
            == "GE_Player_Adler_Skill_Damage"
            && h["actor_index"] == 0
    }));

    for (owner_dies, target_dies) in [(true, false), (false, true)] {
        let mut req = request();
        req.actors[0].static_stats.base_def = Some(1000);
        req.actors[0].static_stats.def = 1000;
        req.actions = vec![def_action(
            0,
            "GA_Adler_Skill",
            "GE_Player_Adler_Skill2_Damage",
            Ratio::one(),
        )];
        if owner_dies {
            req.actors[0].initial_hp = 100;
            req.actors[0].initial_hp_max = 100;
            req.incoming_damage_events = vec![crate::simulation::GameActorDamageEvent {
                timestamp_us: 2_000_000,
                actor_index: 0,
                delivered_damage: u64::MAX,
            }];
        }
        if target_dies {
            req.targets[0].hp_current = 1;
            req.targets[0].hp_max = 1;
        }
        req.relative_duration_us = 2_663_512;
        let report = run_game_scenario(&req, &ExecutionLimits::default()).unwrap();
        if owner_dies {
            assert_eq!(report["final_actor_states"][0]["hp"], 0, "{report}");
        }
        assert_eq!(
            report["hit_receipts"]
                .as_array()
                .unwrap()
                .iter()
                .filter(|h| crate::simulation::tests::support::hit_metadata(&report, h)["packet"]["damage_effect_id"] == "GE_Player_Adler_Skill_Damage")
                .count(),
            usize::from(owner_dies),
            "owner_dies={owner_dies} target_dies={target_dies}"
        );
    }
}

#[test]
fn adler_defeat_ends_the_train_even_when_iroi_revives_him_before_the_next_tick() {
    for (death, expected) in [(2_663_511, 1), (2_663_512, 1), (2_663_513, 2)] {
        let result = super::support::run_completed_source(&format!(
            "options stop=victory crit=fixed;
             adler char lvl=80/80 awakening=0 talent=8;
             iroi char lvl=80/80 awakening=0 talent=8 start_energy=100 start_moon=100;
             target hp=1000000000 def=0 resist%=0;
             active adler; incoming adler at={death}us damage=1000000;
             adler skill; wait_until(2); iroi swap; iroi burst; wait(1);
             set iroi.res.cycle=0; adler swap; wait_until(15);"
        ));
        super::assert_native_replay(&result);
        let report = result.report;
        assert!(report.incoming_damage_receipts[0].defeated);
        assert!(report.final_actor_states[0].hp > 0);
        let ticks = report.hit_receipts.iter().filter(|hit| {
            report.hit_metadata(hit).unwrap().packet.damage_effect_id
                == "GE_Player_Adler_Skill_Damage"
        });
        assert_eq!(ticks.count(), expected, "defeat at {death}");
    }
}

#[test]
fn adler_skill_train_keeps_unexpired_ticks_pending_at_a_short_horizon() {
    let mut req = request();
    req.actions = vec![def_action(
        0,
        "GA_Adler_Skill",
        "GE_Player_Adler_Skill2_Damage",
        Ratio::one(),
    )];
    req.relative_duration_us = 500_000;
    let report = run_game_scenario(&req, &ExecutionLimits::default()).unwrap();
    assert_eq!(report["execution_completed"], true);
    assert!(report["pending_events"].as_u64().unwrap() > 0);
    assert!(!report["hit_receipts"].as_array().unwrap().iter().any(|h| {
        crate::simulation::tests::support::hit_metadata(&report, h)["packet"]["damage_effect_id"]
            == "GE_Player_Adler_Skill_Damage"
    }));
}

#[test]
fn adler_burst_preserves_a_launched_skill_and_its_periodic_damage() {
    // The trigger actor starts between Blessing and the initial Skill2 hit.
    for (delay, launched) in [(580, false), (630, true), (720, true)] {
        let result = super::support::run_completed_source(&format!(
            "options duration=20;
            adler char lvl=80/80 awakening=6 talent=8 start_energy=120;
            target hp=1000000000 def=1080 resist%=0.2; active adler;
            adler skill; adler burst[after={delay}ms]; while 1 {{ adler attack:5; }}"
        ));
        let report = &result.report;
        let timing = json!({ "timer_pauses": report.timer_pauses });
        let contacts = |effect: &str| {
            report
                .hit_receipts
                .iter()
                .filter(|hit| report.hit_metadata(hit).unwrap().packet.damage_effect_id == effect)
                .map(|hit| {
                    assert_eq!(hit.command_index, Some(0));
                    super::support::world_time_at(&timing, hit.time_us)
                })
                .collect::<Vec<_>>()
        };
        assert_eq!(contacts("GE_Player_Adler_Skill3_Damage"), [84_078, 333_907]);
        let arrival = launched.then_some(SKILL_ARRIVAL_US);
        assert_eq!(
            contacts("GE_Player_Adler_Skill2_Damage"),
            arrival.as_slice()
        );
        let ticks = arrival
            .into_iter()
            .flat_map(|at| (1..=10).map(move |i| at + i * 990_000))
            .collect::<Vec<_>>();
        assert_eq!(contacts("GE_Player_Adler_Skill_Damage"), ticks);
        super::assert_native_replay(&result);
    }
}

#[test]
fn adler_skill_train_matches_native_def_coordinates_and_horizon() {
    for (level, awakening, initial_milli, tick_rate) in [
        (
            1,
            0,
            700,
            Ratio {
                numerator: 1,
                denominator: 5,
            },
        ),
        (
            8,
            0,
            1200,
            Ratio {
                numerator: 343,
                denominator: 1000,
            },
        ),
        (
            8,
            3,
            1296,
            Ratio {
                numerator: 37,
                denominator: 100,
            },
        ),
    ] {
        let mut req = request();
        req.actors[0].talent_levels = Some([level, level, level]);
        req.actors[0].awakening = ntesim_data::AwakeningSelection::prefix(awakening);
        req.actors[0].static_stats.base_def = Some(1000);
        req.actors[0].static_stats.def = 1000;
        req.actors[0].initial_energy = 0;
        req.targets[0].hp_current = 100_000;
        req.targets[0].hp_max = 100_000;
        req.targets[0].defense = 1080;
        req.targets[0].level = 80;
        req.targets[0].resistance = Ratio::zero();
        req.relative_duration_us = 10_000_000 + SKILL_ARRIVAL_US;
        req.actions = vec![skill(0)];
        let report = run_completed(&req);
        assert_eq!(report["pending_events"], 0);
        assert_eq!(report["hits_settled"], 13);
        assert_eq!(report["final_actor_states"][0]["spent_energy"], 0);
        let hits = report["hit_receipts"].as_array().unwrap();
        let initial = hits
            .iter()
            .filter(|hit| {
                crate::simulation::tests::support::hit_metadata(&report, hit)["packet"]["damage_effect_id"] == "GE_Player_Adler_Skill2_Damage"
                    || crate::simulation::tests::support::hit_metadata(&report, hit)["packet"]["damage_effect_id"] == "GE_Player_Adler_Skill3_Damage"
            })
            .collect::<Vec<_>>();
        assert_eq!(initial.len(), 3);
        let per_initial = ExactFraction::new(initial_milli * 600, 1000).unwrap();
        for (hit, time) in initial.into_iter().zip([84_078, 333_907, SKILL_ARRIVAL_US]) {
            assert_eq!(hit["time_us"], time);
            assert_eq!(hit["non_crit_damage"], json!(per_initial));
        }
        let ticks = hits
            .iter()
            .filter(|hit| crate::simulation::tests::support::hit_metadata(&report, hit)["packet"]["damage_effect_id"] == "GE_Player_Adler_Skill_Damage")
            .collect::<Vec<_>>();
        assert_eq!(ticks.len(), 10);
        assert!(ticks.iter().enumerate().all(|(index, hit)| {
            hit["time_us"].as_u64() == Some((index as u64 + 1) * 990_000 + SKILL_ARRIVAL_US)
                && hit["scaling_rate"] == json!(tick_rate)
                && hit["non_crit_damage"]
                    == json!(
                        ExactFraction::new(
                            600 * u128::from(tick_rate.numerator),
                            u128::from(tick_rate.denominator)
                        )
                        .unwrap()
                    )
        }));
    }
}

#[test]
fn adler_skill_groups_area_contacts_and_grants_energy_once() {
    let mut req = request();
    req.actors[0].talent_levels = Some([8; 3]);
    req.actors[0].static_stats.base_def = Some(1000);
    req.actors[0].static_stats.def = 1000;
    req.actors[0].initial_energy = 0;
    req.targets[0].hp_current = 100_000;
    req.targets[0].hp_max = 100_000;
    req.targets[0].defense = 1080;
    req.targets[0].resistance = Ratio::zero();
    let mut second_target = req.targets[0].clone();
    second_target.target_index = 1;
    req.targets.push(second_target);
    req.relative_duration_us = 10_000_000 + SKILL_ARRIVAL_US;
    req.actions = vec![skill(0)];

    let report = run_completed(&req);
    assert_eq!(report["hits_settled"], 26);
    let hits = report["hit_receipts"].as_array().unwrap();
    let skill_hits = hits
        .iter()
        .filter(|hit| {
            crate::simulation::tests::support::hit_metadata(&report, hit)["action"]["ability_id"]
                == "GA_Adler_Skill"
        })
        .collect::<Vec<_>>();
    assert_eq!(skill_hits.len(), 26);
    assert_eq!(
        skill_hits[..6]
            .iter()
            .map(|hit| hit["target_index"].as_u64().unwrap())
            .collect::<Vec<_>>(),
        [0, 1, 0, 1, 0, 1]
    );
    let tick_hits = skill_hits
        .iter()
        .filter(|hit| crate::simulation::tests::support::hit_metadata(&report, hit)["packet"]["damage_effect_id"] == "GE_Player_Adler_Skill_Damage")
        .collect::<Vec<_>>();
    assert_eq!(tick_hits.len(), 20);
    for pair in tick_hits.as_chunks::<2>().0 {
        assert_eq!(pair[0]["time_us"], pair[1]["time_us"]);
        assert_eq!(pair[0]["target_index"], 0);
        assert_eq!(pair[1]["target_index"], 1);
    }
    for target_index in 0..2 {
        let target_hits = skill_hits
            .iter()
            .filter(|hit| hit["target_index"] == target_index)
            .copied()
            .collect::<Vec<_>>();
        assert_eq!(target_hits.len(), 13);
        assert_eq!(
            target_hits[..3]
                .iter()
                .map(|hit| crate::simulation::tests::support::hit_metadata(&report, hit)["packet"]["damage_effect_id"].as_str().unwrap())
                .collect::<Vec<_>>(),
            [
                "GE_Player_Adler_Skill3_Damage",
                "GE_Player_Adler_Skill3_Damage",
                "GE_Player_Adler_Skill2_Damage"
            ]
        );
        let ticks = target_hits
            .iter()
            .filter(|hit| crate::simulation::tests::support::hit_metadata(&report, hit)["packet"]["damage_effect_id"] == "GE_Player_Adler_Skill_Damage")
            .collect::<Vec<_>>();
        assert_eq!(ticks.len(), 10);
        assert!(ticks.iter().enumerate().all(|(index, hit)| {
            hit["time_us"].as_u64() == Some((index as u64 + 1) * 990_000 + SKILL_ARRIVAL_US)
                && hit["scaling_rate"]
                    == json!(Ratio {
                        numerator: 343,
                        denominator: 1000
                    })
        }));
        assert!(target_hits.iter().all(|hit| {
            hit["non_crit_damage"] == json!("720/1") || hit["non_crit_damage"] == json!("1029/5")
        }));
    }
    assert_eq!(report["final_actor_states"][0]["spent_energy"], 0);
    assert_eq!(report["final_actor_states"][0]["energy"], 4);
}

#[test]
fn adler_skill_stops_only_the_defeated_targets_periodic_stream() {
    let mut req = request();
    req.actors[0].static_stats.base_def = Some(1000);
    req.actors[0].static_stats.def = 1000;
    req.targets[0].hp_current = 100_000;
    req.targets[0].hp_max = 100_000;
    let mut low_hp_target = req.targets[0].clone();
    low_hp_target.target_index = 1;
    low_hp_target.hp_current = 1;
    low_hp_target.hp_max = 1;
    req.targets.push(low_hp_target);
    req.relative_duration_us = 10_000_000 + SKILL_ARRIVAL_US;
    req.actions = vec![def_action(
        0,
        "GA_Adler_Skill",
        "GE_Player_Adler_Skill2_Damage",
        Ratio::one(),
    )];

    let report = run_game_scenario(&req, &ExecutionLimits::default()).unwrap();
    let hits = report["hit_receipts"].as_array().unwrap();
    let skill_hits = hits
        .iter()
        .filter(|hit| {
            crate::simulation::tests::support::hit_metadata(&report, hit)["action"]["ability_id"]
                == "GA_Adler_Skill"
        })
        .collect::<Vec<_>>();
    assert_eq!(
        skill_hits
            .iter()
            .filter(|hit| hit["target_index"] == 0)
            .count(),
        13
    );
    assert_eq!(
        skill_hits
            .iter()
            .filter(|hit| hit["target_index"] == 1)
            .count(),
        1
    );
    assert_eq!(report["final_target_states"][1]["hp_current"], 0);
}

#[test]
fn adler_skill_recast_starts_a_fresh_stream_for_each_target() {
    let mut req = request();
    req.actors[0].static_stats.base_def = Some(1000);
    req.actors[0].static_stats.def = 1000;
    req.targets[0].hp_current = 100_000;
    req.targets[0].hp_max = 100_000;
    let mut second_target = req.targets[0].clone();
    second_target.target_index = 1;
    req.targets.push(second_target);
    req.actions = vec![skill(0), skill(SKILL_READY_US)];
    let first_new_tick = SKILL_READY_US + SKILL_ARRIVAL_US + 990_000;
    req.relative_duration_us = first_new_tick;

    let report = super::support::run_completed(&req);
    let skill_hits = report["hit_receipts"]
        .as_array()
        .unwrap()
        .iter()
        .filter(|hit| {
            crate::simulation::tests::support::hit_metadata(&report, hit)["action"]["ability_id"]
                == "GA_Adler_Skill"
        })
        .collect::<Vec<_>>();
    let ticks = skill_hits
        .iter()
        .filter(|hit| crate::simulation::tests::support::hit_metadata(&report, hit)["packet"]["damage_effect_id"] == "GE_Player_Adler_Skill_Damage")
        .collect::<Vec<_>>();
    assert_eq!(ticks.len(), 22);
    assert!(ticks[..20].iter().all(|hit| hit["command_index"] == 0));
    assert!(
        ticks[20..]
            .iter()
            .all(|hit| { hit["command_index"] == 1 && hit["time_us"] == first_new_tick })
    );
    assert_eq!(
        ticks[20..]
            .iter()
            .map(|hit| hit["target_index"].as_u64().unwrap())
            .collect::<Vec<_>>(),
        [0, 1]
    );
}
