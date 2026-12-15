use super::*;

#[test]
fn zero_burst_multi_target_aoe_dummy_strict_acceptance() {
    let mut req = request();
    let mut target2 = req.targets[0].clone();
    target2.target_index = 1;
    req.targets.push(target2);
    req.actors[0].talent_levels = None;
    req.actions = vec![make_action(
        0,
        0,
        "GA_Female046_UltraSkill",
        "GE_Player_Female046_UltraSkill1_Damage",
        100,
        20_000_000,
    )];
    let report = run_completed(&req);
    assert_eq!(report["hits_settled"], 14);
}

#[test]
fn zero_burst_delivery_and_recipient_limits_under_dummy_model() {
    let mut req = request();
    req.actors[0].talent_levels = Some([1, 1, 1]);
    req.actors[0].initial_energy = 100;
    req.actors[0].energy_capacity = 100;

    // 3 targets: target 0 alive, target 1 dead, target 2 alive.
    let mut target1 = req.targets[0].clone();
    target1.target_index = 1;
    target1.hp_current = 0;
    req.targets.push(target1);

    let mut target2 = req.targets[0].clone();
    target2.target_index = 2;
    target2.hp_current = 100_000;
    req.targets.push(target2);

    req.actions = vec![
        make_action(
            0,
            0,
            "GA_Female046_Melee",
            "GE_Player_Female046_Melee1_Damage",
            0,
            0,
        ),
        make_action(
            1_000_000,
            0,
            "GA_Female046_Skill",
            "GE_Player_Female046_Skill1_Damage",
            0,
            6_000_000,
        ),
        make_action(
            3_000_000,
            0,
            "GA_Female046_UltraSkill",
            "GE_Player_Female046_UltraSkill1_Damage",
            100,
            20_000_000,
        ),
    ];
    req.relative_duration_us = 4_000_000;

    let report = run_completed(&req);

    let receipts = report["hit_receipts"].as_array().unwrap();
    let melee_hits: Vec<_> = receipts
        .iter()
        .filter(|hit| {
            crate::simulation::tests::support::hit_metadata(&report, hit)["action"]["ability_id"]
                == "GA_Female046_Melee"
        })
        .collect();
    assert_eq!(melee_hits.len(), 2);
    assert_eq!(melee_hits[0]["target_index"], 0);
    assert_eq!(melee_hits[1]["target_index"], 2);

    let skill_hits: Vec<_> = receipts
        .iter()
        .filter(|hit| {
            crate::simulation::tests::support::hit_metadata(&report, hit)["action"]["ability_id"]
                == "GA_Female046_Skill"
        })
        .collect();
    assert_eq!(skill_hits.len(), 8);
    for pair in skill_hits.as_chunks::<2>().0 {
        assert_eq!(pair[0]["target_index"], 0);
        assert_eq!(pair[1]["target_index"], 2);
    }

    let burst_hits: Vec<_> = receipts
        .iter()
        .filter(|hit| {
            crate::simulation::tests::support::hit_metadata(&report, hit)["action"]["ability_id"]
                == "GA_Female046_UltraSkill"
        })
        .collect();
    assert_eq!(burst_hits.len(), 14);
    assert!(burst_hits.iter().all(|hit| hit["target_index"] != 1));

    let burst_targets: Vec<_> = burst_hits
        .iter()
        .map(|hit| hit["target_index"].as_u64().unwrap())
        .collect();
    assert_eq!(burst_targets, [vec![0; 7], vec![2; 7]].concat());
}

fn zero_continuing_cycle_actions() -> Vec<GameActionCommand> {
    let mut actions = Vec::new();
    // 0.0s: Switch in Zero (triggers QTE Support)
    actions.push(GameActionCommand::SwitchActor {
        timestamp_us: 0,
        target_actor_index: 0,
        cooldown_us: 0,
    });

    let push_chain = |actions: &mut Vec<GameActionCommand>, start_us: u64| {
        for i in 0..5 {
            actions.push(make_action(
                start_us + i * 800_000,
                0,
                "GA_Female046_Melee",
                "GE_Player_Female046_Melee1_Damage",
                0,
                0,
            ));
        }
    };

    // Cycle 1 (0.0s - 60.0s)
    push_chain(&mut actions, 1_000_000);
    actions.push(make_action(
        5_000_000,
        0,
        "GA_Female046_Skill",
        "GE_Player_Female046_Skill1_Damage",
        0,
        12_000_000,
    ));
    push_chain(&mut actions, 7_000_000);
    push_chain(&mut actions, 11_000_000);
    for i in 0..4 {
        actions.push(make_action(
            14_400_000 + i * 600_000,
            0,
            "GA_Female046_Melee",
            "GE_Player_Female046_Melee1_Damage",
            0,
            0,
        ));
    }
    actions.push(make_action(
        17_000_000,
        0,
        "GA_Female046_Skill",
        "GE_Player_Female046_Skill1_Damage",
        0,
        12_000_000,
    ));
    actions.push(make_action(
        19_000_000,
        0,
        "GA_Female046_UltraSkill",
        "GE_Player_Female046_UltraSkill1_Damage",
        100,
        20_000_000,
    ));
    push_chain(&mut actions, 22_000_000);
    actions.push(make_action(
        29_000_000,
        0,
        "GA_Female046_Skill",
        "GE_Player_Female046_Skill1_Damage",
        0,
        12_000_000,
    ));
    push_chain(&mut actions, 31_000_000);
    push_chain(&mut actions, 36_000_000);
    actions.push(make_action(
        41_000_000,
        0,
        "GA_Female046_Skill",
        "GE_Player_Female046_Skill1_Damage",
        0,
        12_000_000,
    ));
    push_chain(&mut actions, 45_000_000);

    // Cycle 2 (60.0s - 120.0s): Starts seamlessly from live state at 60s
    actions.push(make_action(
        60_000_000,
        0,
        "GA_Female046_UltraSkill",
        "GE_Player_Female046_UltraSkill1_Damage",
        100,
        20_000_000,
    ));
    actions.push(make_action(
        63_000_000,
        0,
        "GA_Female046_Skill",
        "GE_Player_Female046_Skill1_Damage",
        0,
        12_000_000,
    ));
    push_chain(&mut actions, 65_000_000);
    push_chain(&mut actions, 70_000_000);
    actions.push(make_action(
        77_000_000,
        0,
        "GA_Female046_Skill",
        "GE_Player_Female046_Skill1_Damage",
        0,
        12_000_000,
    ));
    push_chain(&mut actions, 80_000_000);
    push_chain(&mut actions, 85_000_000);
    actions.push(make_action(
        90_000_000,
        0,
        "GA_Female046_Skill",
        "GE_Player_Female046_Skill1_Damage",
        0,
        12_000_000,
    ));
    actions.push(make_action(
        92_000_000,
        0,
        "GA_Female046_UltraSkill",
        "GE_Player_Female046_UltraSkill1_Damage",
        100,
        20_000_000,
    ));
    push_chain(&mut actions, 95_000_000);
    push_chain(&mut actions, 100_000_000);
    actions.push(make_action(
        104_000_000,
        0,
        "GA_Female046_Skill",
        "GE_Player_Female046_Skill1_Damage",
        0,
        12_000_000,
    ));
    push_chain(&mut actions, 107_000_000);
    push_chain(&mut actions, 112_000_000);
    actions.push(make_action(
        117_000_000,
        0,
        "GA_Female046_Skill",
        "GE_Player_Female046_Skill1_Damage",
        0,
        12_000_000,
    ));

    // This independent fixture authors World offsets. Three explicitly modeled
    // two-second Zero cinematics project later admissions onto A.
    for action in &mut actions {
        if let GameActionCommand::InvokeAbility { timestamp_us, .. } = action {
            let world = *timestamp_us;
            *timestamp_us += [19_000_000, 60_000_000, 92_000_000]
                .iter()
                .filter(|&&cast| cast < world)
                .count() as u64
                * 2_000_000;
        }
    }
    actions
}

#[test]
fn zero_two_continuing_cycles_preserve_resources_passives_and_burst_delivery() {
    let mut req = request();
    req.actors[0].character_level = 80;
    req.actors[0].character_max_level = Some(80);
    req.actors[0].talent_levels = Some([8, 8, 8]);
    req.actors[0].awakening = ntesim_data::AwakeningSelection::selected([1, 2, 3, 4, 5]).unwrap();
    req.actors[0].initial_energy = 0;
    req.actors[0].energy_capacity = 100;
    req.actors[0].static_stats.base_atk = 1188;
    req.actors[0].static_stats.atk = Ratio {
        numerator: 27663,
        denominator: 10,
    };

    let mut ally = req.actors[0].clone();
    ally.slot = 1;
    ally.character_id = "character:1019".into();
    ally.weapon_id.clear();
    ally.gear_procs.clear();
    ally.initial_cycle = 100;
    req.actors.push(ally);

    req.targets[0].level = 80;
    req.targets[0].hp_current = 100_000_000;
    req.targets[0].hp_max = 100_000_000;
    req.targets[0].defense = 1080;
    req.targets[0].resistance = Ratio::zero();

    // Start with Ally 1 active so Zero enters with Support QTE at t=0
    req.active_actor_index = 1;
    req.actions = zero_continuing_cycle_actions();
    req.relative_duration_us = 120_000_000;

    let report = run_completed(&req);
    assert_eq!(report["invariants_passed"], true);

    let zero_state = &report["final_actor_states"][0];
    assert_eq!(zero_state["character_id"], "character:1046");
    assert_eq!(zero_state["energy_conserved"], true);
    // 3 Bursts paid at 100 energy each = 300 energy spent
    assert_eq!(zero_state["spent_energy"], 300);
    // Live energy pool ended at 100 cap
    assert_eq!(zero_state["energy"], 100);

    let trace = report["trace"].as_array().unwrap();
    // QTE granted A5 ATK buff
    assert!(trace.iter().any(|e| e["event_kind"] == "zero_a5_atk_buff"));
    // Skills granted A2 energy refund (8 energy per cast)
    let a2_grants = trace
        .iter()
        .filter(|e| e["event_kind"] == "zero_a2_energy_grant")
        .count();
    assert_eq!(a2_grants, 9); // 4 skills in cycle 1 + 5 skills in cycle 2

    // Receipts: A1 execution hit occurred on skills
    let a1_hits = report["hit_receipts"]
        .as_array()
        .unwrap()
        .iter()
        .filter(|h| crate::simulation::tests::support::hit_metadata(&report, h)["packet"]["damage_effect_id"] == "GE_Player_Female046_Skill_Kill_Damage_lv1")
        .count();
    assert_eq!(a1_hits, 9);

    // Burst delivered 3 * 7 = 21 hits
    let burst_hits = report["hit_receipts"]
        .as_array()
        .unwrap()
        .iter()
        .filter(|h| {
            crate::simulation::tests::support::hit_metadata(&report, h)["action"]["ability_id"]
                == "GA_Female046_UltraSkill"
        })
        .count();
    assert_eq!(burst_hits, 21);
}
