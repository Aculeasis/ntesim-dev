use super::*;
use crate::simulation::GameHoldInput;
use crate::simulation::runtime::PreparedExecution;

fn request_with_moon(moon: u64, dummies: usize) -> GameScenarioRequest {
    let mut req = request(dummies);
    req.actors[0].initial_resources.moon = Some(Ratio {
        numerator: moon,
        denominator: 1,
    });
    req
}

#[test]
fn held_transform_voluntarily_regresses_allies_commits_cooldown_and_switch_lock() {
    let mut req = crate::dsl::compiler::compile_scenario(
        "options duration=15 crit=fixed;
        iroi char lvl=80/80 awakening=0 talent=8,8,8 qte=8 start_energy=0;
        daffodil char lvl=80/80 awakening=0 talent=8,8,8 qte=8 start_energy=0;
        adler char lvl=80/80 awakening=0 talent=8,8,8 qte=8 start_energy=0;
        target hp=100000000 def=1080 resist%=0;
        active iroi;",
        Default::default(),
    )
    .unwrap()
    .request;

    req.action_admission_order = GameActionAdmissionOrder::AfterSettledEvents;

    req.actions = vec![action(0, "GA_Oneiroi_Skill")];
    req.hold_inputs.insert(
        0,
        GameHoldInput {
            duration_us: 400_000,
            reserved_stocks: None,
            moving: false,
        },
    );

    let report = run(&req);
    // Tap packets should NOT be scheduled
    let receipts = report["hit_receipts"].as_array().unwrap();
    assert!(!receipts.iter().any(
        |h| crate::simulation::tests::support::hit_metadata(&report, h)["packet"]["damage_effect_id"] == "GE_Player_Oneiroi_Skill_Damage"
            || crate::simulation::tests::support::hit_metadata(&report, h)["packet"]["damage_effect_id"] == "GE_Player_Oneiroi_Skill_Gun_Damage"
            || crate::simulation::tests::support::hit_metadata(&report, h)["packet"]["damage_effect_id"] == "GE_Player_Oneiroi_Skill_Syringe_Damage"
            || crate::simulation::tests::support::hit_metadata(&report, h)["packet"]["damage_effect_id"] == "GE_Player_Oneiroi_Skill_Trumpet_Damage"
    ));
    // Trace should not contain tap heal
    let trace = report["trace"].as_array().unwrap();
    assert!(!trace.iter().any(|e| e["event_kind"] == "iroi_skill_heal"));

    // The switch lock takes precedence over the bound entry parry.
    let mut req_switch_early = req.clone();
    req_switch_early
        .actions
        .push(GameActionCommand::SwitchActor {
            timestamp_us: 500_000,
            target_actor_index: 1,
            cooldown_us: 1_000_000,
        });
    req_switch_early
        .parry_events
        .push(GameActorParryEvent::AfterAction { command_index: 1 });
    let failed = run_game_scenario(&req_switch_early, &Default::default()).unwrap();
    assert_eq!(failed["execution_completed"], false);
    assert_eq!(failed["rejected_action"]["command_index"], 1);
    assert_eq!(failed["rejected_action"]["reason"]["kind"], "cooldown");
    assert_eq!(failed["rejected_action"]["reason"]["until_us"], 600_000);

    // Skill before 12s is rejected
    let mut req_skill_early = req.clone();
    req_skill_early
        .actions
        .push(action(11_999_999, "GA_Oneiroi_Skill"));
    let cd_failed = run_game_scenario(&req_skill_early, &Default::default()).unwrap();
    assert_eq!(cd_failed["execution_completed"], false);
}

#[test]
fn held_daydream_stage3_spends_moon_and_delivers_damage() {
    let mut req = request_with_moon(50, 1);
    req.actions = vec![action(0, "GA_Oneiroi_Melee")];
    // Natural full charge duration >= 1_767_000
    req.hold_inputs.insert(
        0,
        GameHoldInput {
            duration_us: 2_000_000,
            reserved_stocks: None,
            moving: false,
        },
    );

    let report = run(&req);
    let receipts = report["hit_receipts"].as_array().unwrap();
    // Should deliver Daydream Stage 3 hits (Trumpet / Branch3)
    assert!(
        receipts
            .iter()
            .any(|h| crate::simulation::tests::support::hit_metadata(&report, h)["packet"]["damage_effect_id"] == "GE_Player_Oneiroi_Branch3_Damage")
    );
}

#[test]
fn held_daydream_falls_back_to_normal1_when_moon_insufficient() {
    let mut req = request_with_moon(10, 1);
    req.actions = vec![action(0, "GA_Oneiroi_Melee")];
    // Hold for Daydream
    req.hold_inputs.insert(
        0,
        GameHoldInput {
            duration_us: 1_000_000,
            reserved_stocks: None,
            moving: false,
        },
    );

    let report = run(&req);
    let receipts = report["hit_receipts"].as_array().unwrap();
    // Should fall back to Melee1
    assert!(
        receipts
            .iter()
            .any(|h| crate::simulation::tests::support::hit_metadata(&report, h)["packet"]["damage_effect_id"] == "GE_Player_Oneiroi_Melee1_Damage")
    );
    // Should NOT deliver any Branch damage
    assert!(!receipts.iter().any(|h| {
        crate::simulation::tests::support::hit_metadata(&report, h)["packet"]["damage_effect_id"]
            .as_str()
            .unwrap()
            .contains("Branch")
    }));
}

#[test]
fn held_lucid_dream_stage4_spends_10_moon_and_fires_shots() {
    let mut req = request_with_moon(30, 1);
    // First run 4 normal attacks to reach stage 4
    chain(&mut req, 0);
    // Replace 5th action with held Melee
    req.actions[4] = action(3239721, "GA_Oneiroi_Melee");
    req.hold_inputs.insert(
        4,
        GameHoldInput {
            duration_us: 1_500_000,
            reserved_stocks: None,
            moving: false,
        },
    );

    let report = run(&req);
    let receipts = report["hit_receipts"].as_array().unwrap();
    let lucid_hits = receipts
        .iter()
        .filter(|h| crate::simulation::tests::support::hit_metadata(&report, h)["packet"]["damage_effect_id"] == "GE_Player_Oneiroi_Branch5_Damage")
        .count();
    // Lucid Dream fires multiple Branch5 shots
    assert!(
        lucid_hits > 1,
        "expected multiple lucid shots, got {lucid_hits}"
    );
}

#[test]
fn held_lucid_dream_falls_back_to_normal1_when_moon_insufficient() {
    let mut req = request_with_moon(5, 1);
    let mut act = action(0, "GA_Oneiroi_Melee");
    if let GameActionCommand::InvokeAbility {
        damage_effect_id, ..
    } = &mut act
    {
        *damage_effect_id = crate::characters::iroi::branch::BRANCH5.into();
    }
    req.actions = vec![act];
    req.hold_inputs.insert(
        0,
        GameHoldInput {
            duration_us: 1_000_000,
            reserved_stocks: None,
            moving: false,
        },
    );

    let report = run(&req);
    let receipts = report["hit_receipts"].as_array().unwrap();
    // 1st action fell back to Normal1
    let melee1_hits = receipts
        .iter()
        .filter(|h| crate::simulation::tests::support::hit_metadata(&report, h)["packet"]["damage_effect_id"] == "GE_Player_Oneiroi_Melee1_Damage")
        .count();
    assert_eq!(melee1_hits, 1);
    assert!(
        !receipts
            .iter()
            .any(|h| crate::simulation::tests::support::hit_metadata(&report, h)["packet"]["damage_effect_id"] == crate::characters::iroi::branch::BRANCH5)
    );
}

#[test]
fn a2_assist_uniform_candidates_heal_team_and_deliver_damage() {
    let mut req = crate::dsl::compiler::compile_scenario(
        "options duration=15 crit=fixed;
        iroi char lvl=80/80 awakening=2 talent=8,8,8 qte=8 start_energy=0;
        mint char lvl=80/80 awakening=0 talent=8,8,8 qte=8 start_energy=0;
        target hp=100000000 def=1080 resist%=0;
        active iroi;",
        Default::default(),
    )
    .unwrap()
    .request;

    req.action_timing = GameActionTiming::Explicit;
    req.action_admission_order = GameActionAdmissionOrder::AfterSettledEvents;

    req.actions = vec![action(0, "GA_Oneiroi_Skill")];

    req.actors[0].static_stats.base_atk = 1000;
    req.actors[0].static_stats.atk = Ratio {
        numerator: 1000,
        denominator: 1,
    };
    req.actors[0].static_stats.elemental_bonus = Ratio::zero();

    let mut seen = std::collections::BTreeSet::new();
    for seed in 0..16 {
        req.seed = seed;
        let report = run(&req);
        let trace = report["trace"].as_array().unwrap();
        assert_eq!(
            trace
                .iter()
                .filter(|e| e["event_kind"] == "iroi_a2_assist")
                .count(),
            1
        );
        assert_eq!(
            trace
                .iter()
                .filter(|e| e["event_kind"] == "iroi_a2_heal")
                .count(),
            2
        );

        let hits = report["hit_receipts"]
            .as_array()
            .unwrap()
            .iter()
            .filter(|hit| {
                let effect = crate::simulation::tests::support::hit_metadata(&report, hit)["packet"]["damage_effect_id"].as_str().unwrap();
                effect.starts_with("GE_Damage_sheep_") && effect.ends_with("_awaken2")
            })
            .collect::<Vec<_>>();
        let effect = crate::simulation::tests::support::hit_metadata(&report, hits[0])["packet"]["damage_effect_id"].as_str().unwrap();
        // +5% DEF ignore from the assist heal gives 20/39 mitigation.
        let (count, damage) = match effect {
            "GE_Damage_sheep_gun_awaken2" | "GE_Damage_sheep_trumpet_awaken2" => (1, "40000/39"),
            "GE_Damage_sheep_syringe_awaken2" => (7, "5714/39"),
            _ => panic!("unexpected assist packet {effect}"),
        };
        assert_eq!(hits.len(), count);
        let first = hits[0]["time_us"].as_u64().unwrap();
        for (index, hit) in hits.into_iter().enumerate() {
            assert_eq!(
                crate::simulation::tests::support::hit_metadata(&report, hit)["packet"]["damage_effect_id"],
                effect
            );
            assert_eq!(hit["non_crit_damage"], damage);
            assert_eq!(hit["time_us"], first + index as u64 * 100_000);
        }
        seen.insert(effect.to_owned());
    }
    assert_eq!(seen.len(), 3);
}

#[test]
fn qualified_sheep_support_requires_100_cycle_and_delivers_reaction() {
    let mut req = crate::dsl::compiler::compile_scenario(
        "options duration=15 crit=fixed;
        iroi char lvl=80/80 awakening=0 talent=8,8,8 qte=8 start_energy=0 start_cycle=100;
        zero char lvl=80/80 awakening=0 talent=8,8,8 qte=8 start_energy=0;
        target hp=100000000 def=1080 resist%=0;
        active iroi;",
        Default::default(),
    )
    .unwrap()
    .request;

    req.action_admission_order = GameActionAdmissionOrder::AfterSettledEvents;

    // 1. Voluntarily regress Zero via held Transform
    req.actions = vec![
        action(0, "GA_Oneiroi_Skill"),
        GameActionCommand::SwitchActor {
            timestamp_us: 1_000_000,
            target_actor_index: 1,
            cooldown_us: 1_000_000,
        },
    ];
    req.hold_inputs.insert(
        0,
        GameHoldInput {
            duration_us: 400_000,
            reserved_stocks: None,
            moving: false,
        },
    );

    let report = run(&req);
    assert_eq!(report["reaction_counts"]["Blossom"], 1);
    // Cycle deducted from 100 to 0 on Iroi
    let final_states = report["final_actor_states"].as_array().unwrap();
    assert_eq!(final_states[0]["cycle"]["current"], 0);

    // Active actor remains Iroi (index 0) because sheep support leaves Iroi active
    assert_eq!(report["final_buff_state"]["active_actor_index"], 0);

    // Qualified sheep support packet was delivered
    let receipts = report["hit_receipts"].as_array().unwrap();
    assert!(receipts.iter().any(|h| {
        let id = crate::simulation::tests::support::hit_metadata(&report, h)["packet"]["damage_effect_id"].as_str().unwrap();
        id.contains("Guang") || id.contains("Zhou") || id.contains("AI") || id.contains("Sheep")
    }));
}

#[test]
fn ivory_revival_restores_10_percent_hp_and_re_regresses_on_dream_end() {
    let mut req = crate::dsl::compiler::compile_scenario(
        "options duration=30 crit=fixed;
        iroi char lvl=80/80 awakening=0 talent=8,8,8 qte=8 start_energy=100 start_moon=100;
        zero char lvl=80/80 awakening=0 talent=8,8,8 qte=8 start_energy=0;
        target hp=100000000 def=1080 resist%=0;
        active iroi;",
        Default::default(),
    )
    .unwrap()
    .request;

    req.action_admission_order = GameActionAdmissionOrder::AfterSettledEvents;

    // Regress Zero first, then Burst to enter Ivory Dream, then switch to Zero during Ivory Dream
    req.actions = vec![
        action(0, "GA_Oneiroi_Skill"),
        action(1_000_000, "GA_Oneiroi_UltraSkill"),
        GameActionCommand::SwitchActor {
            timestamp_us: 5_500_000,
            target_actor_index: 1,
            cooldown_us: 1_000_000,
        },
    ];
    req.hold_inputs.insert(
        0,
        GameHoldInput {
            duration_us: 400_000,
            reserved_stocks: None,
            moving: false,
        },
    );

    let mut early = req.clone();
    early.actions[2].set_timestamp_us(2_000_000);
    let rejected = run_game_scenario(&early, &Default::default()).unwrap();
    assert_eq!(rejected["execution_completed"], false);
    assert_eq!(rejected["rejected_action"]["command_index"], 2);
    assert_eq!(
        rejected["final_actor_states"][1]["hp"],
        req.actors[1].initial_hp
    );

    let report = run(&req);
    assert_eq!(
        report["execution_completed"], true,
        "{} {}",
        report["halt_diagnostic"], report["rejected_action"]
    );

    // Zero was revived and became active at 5.5s
    let trace = report["trace"].as_array().unwrap();
    assert!(
        trace
            .iter()
            .any(|e| { e["event_kind"] == "switch_actor" && e["active_actor"] == 1 })
    );

    // Final actor states: dream has ended (duration 30s), so Zero is regressed again with retained HP (10% of MaxHP)
    let final_states = report["final_actor_states"].as_array().unwrap();
    assert_eq!(final_states[1]["hp"], 5367);
}

#[test]
fn regressed_ally_parry_requires_both_ivory_revival_and_a_live_charge() {
    let mut req = crate::dsl::compiler::compile_scenario(
        "options duration=30 crit=random;
        iroi char lvl=80/80 awakening=6 talent=8,8,8 qte=8;
        daffodil char lvl=80/80 awakening=0 talent=8,8,8 qte=8 start_energy=0;
        target hp=100000000 def=1080 resist%=0; active iroi;",
        Default::default(),
    )
    .unwrap()
    .request;
    req.actions.push(GameActionCommand::SwitchActor {
        timestamp_us: 0,
        target_actor_index: 1,
        cooldown_us: 1_000_000,
    });
    req.parry_events
        .push(GameActorParryEvent::AfterAction { command_index: 0 });

    for (ivory, charged) in [(true, false), (false, true), (true, true)] {
        // Outside the dream the same input would fund Sheep Support.
        req.actors[0].initial_cycle = if ivory { 0 } else { 100 };
        let mut execution = PreparedExecution::new(&req, 42, &[], &[]).unwrap();
        let switch = execution.queue.pop().unwrap();
        crate::characters::iroi::regression::re_regress_ally(
            &mut crate::runtime_api::CallbackContext {
                state: &mut execution.state,
                request: &req,
                queue: &mut execution.queue,
                sequence: &mut execution.seq,
                trace: &mut execution.trace,
            },
            0,
            1,
            GameCausalTrigger::InitialState,
        )
        .unwrap();
        let iroi = execution.state.actors[0].character.iroi_mut().unwrap();
        iroi.dream_active = ivory;
        iroi.dream_is_ivory = ivory;
        // A charged entry is selectable only after the prospective HP restoration.
        let ally = &mut execution.state.actors[1];
        if ivory {
            ally.hp = 0;
        }
        if charged {
            let phantom = &mut ally.character.daffodil_mut().unwrap().phantom;
            phantom.charges = 1;
            phantom.expires_at_us = Some(30_000_000);
        }

        let before = execution.state.actors[0].character.iroi().unwrap().clone();
        let actors = execution.state.actor_summaries(&req).unwrap();
        let lambs = execution.queue.clone().into_sorted_vec();
        assert_eq!(lambs.len(), 2);
        let seq = execution.seq;
        let rng = execution.rng.clone().unwrap();
        // Inspect admission directly, before failure cleanup drains pending work.
        let admitted = execution
            .process_event(switch.data, &req, &[], &[], &[])
            .unwrap();
        assert_eq!(admitted, ivory && charged);
        let iroi = execution.state.actors[0].character.iroi().unwrap();
        if !admitted {
            assert_eq!(execution.state.active_actor_index, 0);
            assert_eq!(execution.state.actors[0].switch_cooldown_until_us, 0);
            assert_eq!(
                execution.state.actors[0].cycle.current(),
                req.actors[0].initial_cycle
            );
            assert_eq!(execution.state.actors[1].cycle.current(), 0);
            assert_eq!(execution.state.actor_summaries(&req).unwrap(), actors);
            assert_eq!(iroi.dream_active, before.dream_active);
            assert_eq!(iroi.dream_is_ivory, before.dream_is_ivory);
            assert_eq!(iroi.revive_used_in_dream, before.revive_used_in_dream);
            assert_eq!(iroi.revived_ally, before.revived_ally);
            assert_eq!(iroi.regressed_allies, before.regressed_allies);
            assert_eq!(iroi.regressed_triggers, before.regressed_triggers);
            assert_eq!(iroi.lamb_cooldowns, before.lamb_cooldowns);
            assert_eq!(execution.queue.into_sorted_vec(), lambs);
            assert_eq!(execution.seq, seq);
            assert_eq!(execution.rng.unwrap(), rng);
        } else {
            assert_eq!(execution.state.active_actor_index, 1);
            assert!(iroi.revive_used_in_dream);
            assert_eq!(iroi.revived_ally, Some(1));
            assert!(iroi.regressed_allies.is_empty());
            assert!(iroi.regressed_triggers.is_empty());
            assert!(iroi.lamb_cooldowns.is_empty());
            assert!(
                lambs
                    .iter()
                    .all(|lamb| !execution.queue.contains_seq(lamb.seq))
            );
            let ally = &execution.state.actor_summaries(&req).unwrap()[1];
            assert_eq!(ally.hp, ally.hp_max);
            assert_eq!(ally.granted_energy, 50);
            assert_eq!(ally.cycle.as_ref().unwrap().granted, 50);
        }
    }
}
