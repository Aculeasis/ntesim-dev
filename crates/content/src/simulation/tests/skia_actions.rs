use super::*;
use crate::simulation::tests::support::formula_damage_total;
use crate::simulation::tests::support::run_completed;
use serde_json::json;

use crate::simulation::tests::support::make_action;

pub(super) fn request() -> GameScenarioRequest {
    super::support::action_request(
        "character:1008",
        make_action(0, 0, "GA_Skia_Melee", "GE_Player_Skia_Melee1_Damage", 0, 0),
    )
}

#[test]
fn skia_a3_gnaw_bonus_depends_on_living_locked_recipients() {
    let mut req = request();
    req.actors[0].awakening = ntesim_data::AwakeningSelection::prefix(3);
    req.actions = vec![make_action(
        0,
        0,
        "GA_Skia_Skill",
        "GE_Player_Skia_Skill1_Damage",
        0,
        0,
    )];
    let single = run_game_scenario(&req, &ExecutionLimits::default()).unwrap();
    let mut second = req.targets[0].clone();
    second.target_index = 1;
    req.targets.push(second);
    let multiple = run_completed(&req);
    // Skill.3 locks surviving recipients after damage. Gnaw uses +8% with
    // one lock or +4% with two, applied to 594 × 0.5 per hit.
    for (report, targets, gnaw) in [(&single, 1, "8019/25"), (&multiple, 2, "7722/25")] {
        let hits = report["hit_receipts"].as_array().unwrap();
        assert_eq!(hits.len(), 20 * targets);
        for target in 0..targets {
            let contacts: Vec<_> = hits
                .iter()
                .filter(|hit| hit["target_index"] == target)
                .collect();
            assert_eq!(contacts.len(), 20);
            assert_eq!(contacts[5]["non_crit_damage"], "137/1");
            assert!(
                contacts[6..]
                    .iter()
                    .all(|hit| hit["non_crit_damage"] == gnaw)
            );
        }
    }
}

#[test]
fn skia_normal_skill_and_burst_use_native_talent_coefficients_and_resonance_bonus() {
    // Normal attack (GA_Skia_Melee / GE_Player_Skia_Melee1_Damage)
    // Coeffs: Lv1 = 0.304, Lv8 = 0.521, Lv9 (A3 resonance) = 0.563.
    // At A0: ATK = 1000, DEF factor = 0.5 (1080 / (1080 + 1080) = 1/2).
    //   Lv1: 1000 * 0.304 * 0.5 = 152 / 1
    //   Lv8: 1000 * 0.521 * 0.5 = 521 / 2
    // At A3: resonance_3 grants +1 level -> Lv9:
    //   Lv9: 1000 * 0.563 * 0.5 = 563 / 2
    for (level, awakening, expected_num, expected_den) in [
        (1, 0, 152, 1),
        (8, 0, 521, 2),
        (8, 1, 521, 2),
        (8, 3, 563, 2),
    ] {
        let mut req = request();
        req.actors[0].talent_levels = Some([level, 1, 1]);
        req.actors[0].awakening = ntesim_data::AwakeningSelection::prefix(awakening);
        let report = run_completed(&req);
        super::support::assert_single_basic_hit(&report, expected_num, expected_den);
    }

    // Skill (GA_Skia_Skill / Shadow Hound Chase: 4x Skill1 + 1x Skill2 + 1x Skill3 = 6 hits)
    // Coeffs:
    //   Lv1: Skill1 = 0.300, Skill2 = 0.046, Skill3 = 0.254 (Sum = 1.500)
    //   Lv8: Skill1 = 0.514, Skill2 = 0.079, Skill3 = 0.435 (Sum = 2.570)
    //   Lv9 (A3 resonance): Skill1 = 0.555, Skill2 = 0.085, Skill3 = 0.470 (Sum = 2.775)
    // The last direct hit creates the lock after damage.
    //
    // Damage at ATK=1000, DEF factor=0.5:
    //   Lv1, A0:
    //     Skill1 (x4): 1000 * 0.300 * 0.5 = 150 / 1
    //     Skill2: 1000 * 0.046 * 0.5 = 23 / 1
    //     Skill3: 1000 * 0.254 * 0.5 = 127 / 1
    //     Total: 4 * 150 + 23 + 127 = 750 / 1
    //   Lv8, A0:
    //     Skill1 (x4): 1000 * 0.514 * 0.5 = 257 / 1
    //     Skill2: 1000 * 0.079 * 0.5 = 79 / 2
    //     Skill3: 1000 * 0.435 * 0.5 = 435 / 2
    //     Total: 4 * 257 + 79/2 + 435/2 = 1285 / 1
    //   Lv8, A3 uses Lv9 with no lock bonus on the six direct contacts.
    for (level, awakening, s1, s2, s3, total) in [
        (1, 0, (150, 1), (23, 1), (127, 1), (750, 1)),
        (8, 0, (257, 1), (79, 2), (435, 2), (1285, 1)),
        (8, 3, (555, 2), (85, 2), (235, 1), (2775, 2)),
    ] {
        let mut req = request();
        req.actors[0].talent_levels = Some([1, level, 1]);
        req.actors[0].awakening = ntesim_data::AwakeningSelection::prefix(awakening);
        req.actions = vec![make_action(
            0,
            0,
            "GA_Skia_Skill",
            "GE_Player_Skia_Skill1_Damage",
            0,
            6_000_000,
        )];
        req.relative_duration_us = 1_398_983;
        let report = run_completed(&req);
        assert_eq!(report["hits_settled"], 6);
        for i in 0..4 {
            assert_eq!(
                report["hit_receipts"][i]["non_crit_damage"],
                json!(format!("{}/{}", s1.0, s1.1))
            );
            assert_eq!(
                super::support::hit_metadata(&report, &report["hit_receipts"][i])["packet"]["native_damage_source_category"],
                "EExecutionDamageSourceCategory::DAMAGE_SOURCE_CATEGORY_E"
            );
            assert_eq!(
                crate::simulation::tests::support::json_hit_at(&report, i)["packet"]["damage_effect_id"],
                "GE_Player_Skia_Skill1_Damage"
            );
        }
        assert_eq!(
            report["hit_receipts"][4]["non_crit_damage"],
            json!(format!("{}/{}", s2.0, s2.1))
        );
        assert_eq!(
            super::support::hit_metadata(&report, &report["hit_receipts"][4])["packet"]["native_damage_source_category"],
            "EExecutionDamageSourceCategory::DAMAGE_SOURCE_CATEGORY_E"
        );
        assert_eq!(
            crate::simulation::tests::support::json_hit_at(&report, 4)["packet"]["damage_effect_id"],
            "GE_Player_Skia_Skill2_Damage"
        );
        assert_eq!(
            report["hit_receipts"][5]["non_crit_damage"],
            json!(format!("{}/{}", s3.0, s3.1))
        );
        assert_eq!(
            super::support::hit_metadata(&report, &report["hit_receipts"][5])["packet"]["native_damage_source_category"],
            "EExecutionDamageSourceCategory::DAMAGE_SOURCE_CATEGORY_E"
        );
        assert_eq!(
            crate::simulation::tests::support::json_hit_at(&report, 5)["packet"]["damage_effect_id"],
            "GE_Player_Skia_Skill3_Damage"
        );
        assert_eq!(
            serde_json::json!(formula_damage_total(&report)),
            json!(format!("{}/{}", total.0, total.1))
        );
    }

    // Burst (GA_Skia_UltraSkill / The Pack: 1x UltraSkill1 Spread + 3x UltraSkill2 Converge = 4 hits)
    // Coeffs:
    //   Lv1: UltraSkill1 = 2.902, UltraSkill2 = 0.699 (Sum = 4.999)
    //   Lv8: UltraSkill1 = 4.974, UltraSkill2 = 1.198 (Sum = 8.568)
    //   Lv9 (A3 resonance): UltraSkill1 = 5.371, UltraSkill2 = 1.294 (Sum = 9.253)
    //
    // Damage at ATK=1000, DEF factor=0.5 (no pre-existing fang_thrust status):
    //   Lv1, A0:
    //     UltraSkill1: 1000 * 2.902 * 0.5 = 1451 / 1
    //     UltraSkill2 (x3): 1000 * 0.699 * 0.5 = 699 / 2
    //     Total: 1451 + 3 * (699/2) = 4999 / 2
    //   Lv8, A0:
    //     UltraSkill1: 1000 * 4.974 * 0.5 = 2487 / 1
    //     UltraSkill2 (x3): 1000 * 1.198 * 0.5 = 599 / 1
    //     Total: 2487 + 3 * 599 = 4284 / 1
    //   Lv8, A3 (effective Lv9):
    //     UltraSkill1: 1000 * 5.371 * 0.5 = 5371 / 2
    //     UltraSkill2 (x3): 1000 * 1.294 * 0.5 = 647 / 1
    //     Total: 5371/2 + 3 * 647 = 9253 / 2
    for (level, awakening, u1, u2, total) in [
        (1, 0, (1451, 1), (699, 2), (4999, 2)),
        (8, 0, (2487, 1), (599, 1), (4284, 1)),
        (8, 3, (5371, 2), (647, 1), (9253, 2)),
    ] {
        let mut req = request();
        req.actors[0].talent_levels = Some([1, 1, level]);
        req.actors[0].awakening = ntesim_data::AwakeningSelection::prefix(awakening);
        req.actions = vec![make_action(
            0,
            0,
            "GA_Skia_UltraSkill",
            "GE_Player_Skia_UltraSkill1_Damage",
            100,
            20_000_000,
        )];
        let report = run_completed(&req);
        assert_eq!(report["hits_settled"], 4);
        assert_eq!(
            report["hit_receipts"][0]["non_crit_damage"],
            json!(format!("{}/{}", u1.0, u1.1))
        );
        assert_eq!(
            crate::simulation::tests::support::json_hit_at(&report, 0)["packet"]["damage_effect_id"],
            "GE_Player_Skia_UltraSkill1_Damage"
        );
        assert_eq!(
            super::support::hit_metadata(&report, &report["hit_receipts"][0])["packet"]["native_damage_source_category"],
            "EExecutionDamageSourceCategory::DAMAGE_SOURCE_CATEGORY_Q"
        );
        for i in 1..=3 {
            assert_eq!(
                report["hit_receipts"][i]["non_crit_damage"],
                json!(format!("{}/{}", u2.0, u2.1))
            );
            assert_eq!(
                crate::simulation::tests::support::json_hit_at(&report, i)["packet"]["damage_effect_id"],
                "GE_Player_Skia_UltraSkill2_Damage"
            );
            assert_eq!(
                super::support::hit_metadata(&report, &report["hit_receipts"][i])["packet"]["native_damage_source_category"],
                "EExecutionDamageSourceCategory::DAMAGE_SOURCE_CATEGORY_Q"
            );
        }
        assert_eq!(
            serde_json::json!(formula_damage_total(&report)),
            json!(format!("{}/{}", total.0, total.1))
        );
    }
}

#[test]
fn skia_a2_crit_rate_buff_begins_after_first_skill_hit() {
    let mut req = request();
    req.actors[0].talent_levels = Some([1, 8, 1]);
    req.actors[0].awakening = ntesim_data::AwakeningSelection::prefix(2);
    req.actors[0].static_stats.crit_rate = Ratio {
        numerator: 1,
        denominator: 20,
    };
    req.actions = vec![make_action(
        0,
        0,
        "GA_Skia_Skill",
        "GE_Player_Skia_Skill1_Damage",
        0,
        6_000_000,
    )];
    req.relative_duration_us = 1_398_983;
    let report = run_completed(&req);
    assert_eq!(report["hits_settled"], 6);
    assert_eq!(report["hit_receipts"][0]["crit_rate"], json!("1/20"));
    for i in 1..6 {
        assert_eq!(report["hit_receipts"][i]["crit_rate"], json!("3/20"));
    }
}

#[test]
fn skia_a2_follows_the_continuing_skill_while_gnaw_ends_on_exit() {
    let result = super::support::run_exported_source(
        "options stop=victory crit=fixed;
        skia char lvl=80/80 awakening=2 talent=1;
        elyms char lvl=80/80 awakening=0 talent=1 start_energy=100;
        target hp=1000000000 def=0 resist%=0;
        active skia; skia skill; elyms burst; wait(2s);",
    );
    super::support::assert_completed_source(&result);
    let rates: Vec<_> = result
        .report
        .hit_receipts
        .iter()
        .filter(|hit| hit.actor_index == 0)
        .map(|hit| (hit.crit_rate.numerator, hit.crit_rate.denominator))
        .collect();
    assert_eq!(rates.len(), 6);
    assert_eq!(rates[0], (1, 20));
    assert_eq!(rates[1..], [(3, 20); 5]);
    assert!(
        !result
            .report
            .trace
            .iter()
            .any(|e| e.event_kind == "skia_gnaw_enter")
    );
}

#[test]
fn skia_gnaw_requires_the_skill_control_marker_on_field() {
    for (active, rotation, expected) in [
        (
            "skia",
            "skia skill, burst[after=1s], attack; jiuyuan swap, skill;",
            [6, 0],
        ),
        (
            "hotori",
            "hotori skill; skia skill; jiuyuan skill; haniel skill, attack:2;
            hotori swap;
            while .hotori.res.cycle < 100 || !.hotori.burst.ready { hotori attack; }
            hotori burst; while .hotori.time_stop.active { hotori attack; }
            skia swap;",
            [6, 6],
        ),
    ] {
        let run = super::support::run_completed_source(&format!(
            "options stop=victory swap_delay=200ms;
             skia char lvl=80/80 awakening=6 talent=8;
             jiuyuan char lvl=80/80 awakening=[1] talent=8;
             haniel char lvl=80/80 awakening=6 talent=8;
             hotori char lvl=80/80 awakening=[] talent=8;
             target hp=1000000000 lvl=80 resist%=0.2; active {active};
             {rotation} wait(2);"
        ));
        let report = &run.report;
        // The six contacts precede the marker, including on the recorded cast.
        let mut contacts = [0; 2];
        for hit in &report.hit_receipts {
            let id = &report.hit_metadata(hit).unwrap().packet.damage_effect_id;
            if id.starts_with("GE_Player_Skia_Skill")
                && id != "GE_Player_Skia_SkillShadowAtk_Damage"
            {
                contacts[usize::from(hit.cast_instance.is_some())] += 1;
            }
        }
        assert_eq!(contacts, expected);
        assert!(
            !report
                .trace
                .iter()
                .any(|e| e.event_kind == "skia_gnaw_enter"),
            "{active}"
        );
        super::assert_native_replay(&run);
    }
}

#[test]
fn skia_a2_crit_rate_buff_absent_below_effect2() {
    // AwakeningSelection::prefix(1) grants effects [1] only; Effect1 is a damage
    // bonus on GE_Player_Skia_SkillShadowAtk_Damage and never touches crit rate.
    // per DT_SkiaEffectFigure.json Skia_Leve2CritBase = 0.10 requires Effect2.
    let mut req = request();
    req.actors[0].talent_levels = Some([1, 8, 1]);
    req.actors[0].awakening = ntesim_data::AwakeningSelection::prefix(1);
    req.actors[0].static_stats.crit_rate = Ratio {
        numerator: 1,
        denominator: 20,
    };
    req.actions = vec![make_action(
        0,
        0,
        "GA_Skia_Skill",
        "GE_Player_Skia_Skill1_Damage",
        0,
        0,
    )];
    req.relative_duration_us = 1_398_983;
    let report = run_completed(&req);
    assert_eq!(report["hits_settled"], 6);
    for i in 0..6 {
        assert_eq!(report["hit_receipts"][i]["crit_rate"], json!("1/20"));
    }
}

#[test]
fn skia_a2_crit_rate_buff_expires_after_15s() {
    // per DT_SkiaEffectFigure.json Skia_Leve2Duaration = 15.0 -> 15_000_000 us.
    // The marker at 153991 us grants the bonus until 15153991 us.
    // Probe with a Normal at 16 s to avoid reapplying the bonus.
    let mut req = request();
    req.actors[0].talent_levels = Some([1, 8, 1]);
    req.actors[0].awakening = ntesim_data::AwakeningSelection::prefix(2);
    req.actors[0].static_stats.crit_rate = Ratio {
        numerator: 1,
        denominator: 20,
    };
    req.actions = vec![
        make_action(0, 0, "GA_Skia_Skill", "GE_Player_Skia_Skill1_Damage", 0, 0),
        make_action(
            16_000_000,
            0,
            "GA_Skia_Melee",
            "GE_Player_Skia_Melee1_Damage",
            0,
            0,
        ),
    ];
    let report = run_completed(&req);
    assert_eq!(report["hits_settled"], 21);
    let receipts = report["hit_receipts"].as_array().unwrap();
    assert_eq!(receipts[0]["crit_rate"], json!("1/20"));
    for hit in &receipts[1..20] {
        assert_eq!(hit["crit_rate"], json!("3/20"));
    }
    let last = receipts.last().unwrap();
    assert_eq!(
        crate::simulation::tests::support::hit_metadata(&report, last)["packet"]["damage_effect_id"],
        "GE_Player_Skia_Melee1_Damage"
    );
    assert_eq!(last["crit_rate"], json!("1/20"));
}

#[test]
fn skia_a2_crit_rate_buff_reapplies_at_native_skill_readiness() {
    // The 15 s A2 window ends before the native Skill can be recast.
    // Reapplication restores the bonus and starts a fresh window.
    let mut req = request();
    req.actors[0].talent_levels = Some([1, 8, 1]);
    req.actors[0].awakening = ntesim_data::AwakeningSelection::prefix(2);
    req.actors[0].static_stats.crit_rate = Ratio {
        numerator: 1,
        denominator: 20,
    };
    req.actions = vec![
        make_action(0, 0, "GA_Skia_Skill", "GE_Player_Skia_Skill1_Damage", 0, 0),
        make_action(
            15_154_028,
            0,
            "GA_Skia_Skill",
            "GE_Player_Skia_Skill1_Damage",
            0,
            0,
        ),
        make_action(
            16_500_000,
            0,
            "GA_Skia_Melee",
            "GE_Player_Skia_Melee1_Damage",
            0,
            0,
        ),
    ];
    let mut early = req.clone();
    early.actions[1].set_timestamp_us(15_154_027);
    let rejected = run_game_scenario(&early, &ExecutionLimits::default()).unwrap();
    assert_eq!(
        rejected["rejected_action"]["reason"]["until_us"],
        15_154_028
    );
    let report = run_completed(&req);
    assert_eq!(report["hits_settled"], 27);
    let receipts = report["hit_receipts"].as_array().unwrap();
    let last = receipts.last().unwrap();
    assert_eq!(
        crate::simulation::tests::support::hit_metadata(&report, last)["packet"]["damage_effect_id"],
        "GE_Player_Skia_Melee1_Damage"
    );
    assert_eq!(last["crit_rate"], json!("3/20"));
}

#[test]
fn skia_switch_leaves_sneak_and_dead_target_takes_no_damage() {
    let mut req = request();
    let mut ally = req.actors[0].clone();
    ally.character_id = "character:1019".into();
    ally.slot = 1;
    req.actors.push(ally);
    req.actions = vec![
        make_action(
            0,
            0,
            "GA_Skia_Skill",
            "GE_Player_Skia_Skill1_Damage",
            0,
            6_000_000,
        ),
        GameActionCommand::SwitchActor {
            timestamp_us: 1_335_873,
            target_actor_index: 1,
            cooldown_us: 0,
        },
    ];
    let report = run_completed(&req);
    assert_eq!(report["hits_settled"], 6);
    for i in 0..6 {
        assert_eq!(report["hit_receipts"][i]["actor_index"], 0);
    }

    let mut req_dead = request();
    req_dead.targets[0].hp_current = 0;
    let report_dead = run_game_scenario(&req_dead, &ExecutionLimits::default()).unwrap();
    assert_eq!(report_dead["execution_completed"], true);
    assert_eq!(report_dead["hits_settled"], 0);
}

#[test]
fn skia_two_skill_one_burst_rotation_hit_count_and_energy() {
    let mut req = request();
    req.actors[0].talent_levels = Some([1, 8, 8]);
    req.actors[0].initial_energy = 100;
    req.actors[0].energy_capacity = 100;
    req.relative_duration_us = 28_000_000;
    req.actions = vec![
        make_action(
            0,
            0,
            "GA_Skia_Skill",
            "GE_Player_Skia_Skill1_Damage",
            0,
            6_000_000,
        ),
        make_action(
            15_154_028,
            0,
            "GA_Skia_Skill",
            "GE_Player_Skia_Skill1_Damage",
            0,
            6_000_000,
        ),
        make_action(
            16_500_000,
            0,
            "GA_Skia_UltraSkill",
            "GE_Player_Skia_UltraSkill1_Damage",
            100,
            20_000_000,
        ),
    ];
    let report = run_completed(&req);
    assert_eq!(report["hits_settled"], 30);
    assert_eq!(report["final_actor_states"][0]["spent_energy"], 100);
}

#[test]
fn skia_normal_chain_damage_multiplicity_loop_and_resonance() {
    for (level, awakening, coefficients, total) in [
        (1, 0, [304, 37, 37, 189, 321, 459, 391, 294, 554, 304], 2890),
        (8, 0, [521, 63, 63, 324, 550, 787, 670, 504, 949, 521], 4952),
        (
            8,
            3,
            [563, 68, 68, 350, 594, 850, 724, 544, 1025, 563],
            5349,
        ),
    ] {
        let mut req = request();
        req.actors[0].talent_levels = Some([level, 1, 1]);
        req.actors[0].awakening = ntesim_data::AwakeningSelection::prefix(awakening);
        req.actions = (0..6)
            .map(|index| {
                make_action(
                    index * 300_000,
                    0,
                    "GA_Skia_Melee",
                    "GE_Player_Skia_Melee1_Damage",
                    0,
                    0,
                )
            })
            .collect();
        let report = run_completed(&req);
        assert_eq!(report["hits_settled"], 10);
        for (hit, coefficient) in report["hit_receipts"]
            .as_array()
            .unwrap()
            .iter()
            .zip(coefficients)
        {
            let divisor = if coefficient % 2 == 0 { 1 } else { 2 };
            assert_eq!(
                hit["non_crit_damage"],
                json!(format!("{}/{}", coefficient / (2 / divisor), divisor))
            );
        }
        assert_eq!(
            serde_json::json!(formula_damage_total(&report)),
            serde_json::to_value(ExactFraction::new(total, 2).unwrap()).unwrap()
        );
        let stages = [1, 2, 2, 4, 5, 6, 7, 8, 9, 1];
        for (hit, stage) in report["hit_receipts"]
            .as_array()
            .unwrap()
            .iter()
            .zip(stages)
        {
            assert_eq!(
                crate::simulation::tests::support::hit_metadata(&report, hit)["packet"]["damage_effect_id"],
                format!("GE_Player_Skia_Melee{stage}_Damage")
            );
        }
    }
}

#[test]
fn source_skia_projects_the_grounded_combo_and_skill_gates() {
    let setup = "options stop=victory crit=fixed;
        skia char lvl=80/80 awakening=0 talent=1;
        target hp=100000000 def=0 resist%=0; active skia;";
    let run = |rotation: &str| {
        crate::simulation::PreparedSourceScenario::new(
            &format!("{setup} {rotation}"),
            Default::default(),
            &ExecutionLimits::default(),
        )
        .unwrap()
        .run(42)
        .unwrap()
    };
    let chain = run("skia attack:6;");
    assert!(chain.report.execution_completed, "{:?}", chain.diagnostic);
    assert_eq!(
        chain
            .request
            .actions
            .iter()
            .map(GameActionCommand::timestamp_us)
            .collect::<Vec<_>>(),
        [0, 299_696, 965_193, 1_811_588, 2_679_445, 3_677_931]
    );
    super::assert_native_replay(&chain);

    let skill = run("skia attack:4; skia skill;");
    assert!(skill.report.execution_completed, "{:?}", skill.diagnostic);
    assert_eq!(
        skill.request.actions[4].timestamp_us(),
        1_811_588 + 1_499_692
    );
    super::assert_native_replay(&skill);

    let closed = run("skia attack; delay(723415us); skia attack;");
    assert!(closed.report.execution_completed, "{:?}", closed.diagnostic);
    assert_eq!(closed.request.actions[1].timestamp_us(), 1_023_111);
    assert!(closed.report.hit_receipts.iter().any(|hit| {
        hit.command_index == Some(1)
            && closed
                .report
                .hit_metadata(hit)
                .unwrap()
                .packet
                .damage_effect_id
                == "GE_Player_Skia_Melee1_Damage"
    }));
    super::assert_native_replay(&closed);

    let mut early = chain.request;
    early.actions[3].set_timestamp_us(1_811_587);
    early.input_time_contexts.clear();
    let report = run_game_scenario(&early, &ExecutionLimits::default()).unwrap();
    assert_eq!(report["rejected_action"]["reason"]["until_us"], 1_811_588);
}

#[test]
fn source_skia_grounded_direct_switch_uses_its_own_fallback() {
    let result = crate::simulation::PreparedSourceScenario::new(
        "options stop=victory crit=fixed;
        skia char lvl=80/80 awakening=0 talent=1;
        mint char lvl=80/80 awakening=0 talent=1;
        target hp=100000000 def=0 resist%=0; active skia;
        skia attack:4; mint swap;",
        Default::default(),
        &ExecutionLimits::default(),
    )
    .unwrap()
    .run(42)
    .unwrap();
    assert!(result.report.execution_completed, "{:?}", result.diagnostic);
    assert_eq!(
        result.request.actions[4].timestamp_us(),
        1_811_588 + 800_000
    );
    super::assert_native_replay(&result);
}

#[test]
fn source_skia_ordinary_dash_admits_ready_skill_at_the_same_timestamp() {
    let result = crate::simulation::PreparedSourceScenario::new(
        "options stop=victory crit=fixed;
        skia char lvl=80/80 awakening=0 talent=1;
        target hp=100000000 def=0 resist%=0; active skia;
        skia dash; skia skill;",
        Default::default(),
        &ExecutionLimits::default(),
    )
    .unwrap()
    .run(42)
    .unwrap();
    assert!(result.report.execution_completed, "{:?}", result.diagnostic);
    assert_eq!(result.request.actions[1].timestamp_us(), 0);
    assert!(result.report.hit_receipts.iter().any(|hit| {
        result
            .report
            .hit_metadata(hit)
            .unwrap()
            .packet
            .damage_effect_id
            == "GE_Player_Skia_Skill1_Damage"
    }));
    super::assert_native_replay(&result);
}

#[test]
fn source_skia_qte_contact_pauses_recovery_and_direct_switch_separately() {
    let setup = "options stop=victory crit=fixed;
        zero char lvl=80/80 awakening=0 talent=1 start_cycle=100;
        skia char lvl=80/80 awakening=0 talent=1;
        target hp=100000000 def=0 resist%=0; active zero;";
    for (next, expected) in [("zero swap", 1_530_463), ("skia attack", 1_645_741)] {
        let result = crate::simulation::PreparedSourceScenario::new(
            &format!("{setup} skia swap; {next};"),
            Default::default(),
            &ExecutionLimits::default(),
        )
        .unwrap()
        .run(42)
        .unwrap();
        assert!(result.report.execution_completed, "{:?}", result.diagnostic);
        assert!(result.report.hit_receipts.iter().any(|hit| {
            result
                .report
                .hit_metadata(hit)
                .unwrap()
                .packet
                .damage_effect_id
                == "GE_Player_Skia_QTE1_Damage"
                && hit.time_us == 1_077_783
        }));
        assert_eq!(result.request.actions[1].timestamp_us(), expected);
        super::assert_native_replay(&result);
    }
}

#[test]
fn skia_normal_chain_reset_and_noop_boundaries() {
    for boundary in 0..5 {
        let mut req = request();
        req.relative_duration_us = 4_000_000;
        let timestamp = match boundary {
            0 => 2_000_001,
            1 => 2_000_000,
            2 => 1_350_000,
            _ => 3000,
        };
        match boundary {
            2 => req.actions.push(make_action(
                1000,
                0,
                "GA_Skia_Skill",
                "GE_Player_Skia_Skill1_Damage",
                0,
                0,
            )),
            3 => {
                let mut ally = req.actors[0].clone();
                ally.slot = 1;
                ally.character_id = "character:1019".into();
                req.actors.push(ally);
                req.actions.push(GameActionCommand::SwitchActor {
                    timestamp_us: 1000,
                    target_actor_index: 1,
                    cooldown_us: 0,
                });
                req.actions.push(GameActionCommand::SwitchActor {
                    timestamp_us: 2000,
                    target_actor_index: 0,
                    cooldown_us: 0,
                });
            }
            4 => req.actions.push(GameActionCommand::SwitchActor {
                timestamp_us: 1000,
                target_actor_index: 0,
                cooldown_us: 0,
            }),
            _ => {}
        }
        req.actions.push(make_action(
            timestamp,
            0,
            "GA_Skia_Melee",
            "GE_Player_Skia_Melee1_Damage",
            0,
            0,
        ));
        let report = run_completed(&req);
        let expected = if boundary == 1 || boundary == 4 {
            "GE_Player_Skia_Melee4_Damage"
        } else {
            "GE_Player_Skia_Melee1_Damage"
        };
        assert_eq!(
            crate::simulation::tests::support::hit_metadata(
                &report,
                report["hit_receipts"].as_array().unwrap().last().unwrap()
            )["packet"]["damage_effect_id"],
            expected
        );
    }
}

#[test]
fn skia_normal_chain_and_off_field_three_hit_delivery() {
    let mut req = request();
    req.actors[0].talent_levels = None;
    req.actors[0].purchased_skill_level = 1;
    req.actors.push(req.actors[0].clone());
    req.actions = (0..2)
        .map(|index| {
            make_action(
                index * 1000,
                0,
                "GA_Skia_Melee",
                "GE_Player_Skia_Melee1_Damage",
                0,
                0,
            )
        })
        .collect();
    req.actions.push(GameActionCommand::SwitchActor {
        timestamp_us: 1050,
        target_actor_index: 1,
        cooldown_us: 0,
    });
    req.relative_duration_us = 1099;
    let pending = run_game_scenario(&req, &ExecutionLimits::default()).unwrap();
    assert_eq!(pending["hits_settled"], 1);
    req.relative_duration_us = 1100;
    let delivered = run_game_scenario(&req, &ExecutionLimits::default()).unwrap();
    assert_eq!(delivered["hits_settled"], 4);
    for (hit, stage) in delivered["hit_receipts"].as_array().unwrap()[1..]
        .iter()
        .zip([2, 2, 4])
    {
        assert_eq!(hit["actor_index"], 0);
        assert_eq!(
            crate::simulation::tests::support::hit_metadata(&delivered, hit)["packet"]["damage_effect_id"],
            format!("GE_Player_Skia_Melee{stage}_Damage")
        );
    }
}

#[test]
fn skia_gnaw_retains_lock_and_uses_native_packet_resources() {
    let mut req = request();
    req.actions = vec![make_action(
        0,
        0,
        "GA_Skia_Skill",
        "GE_Player_Skia_Skill1_Damage",
        0,
        12_000_000,
    )];
    req.relative_duration_us = 7_000_000;
    req.actors[0].initial_energy = 0;
    req.targets[0].break_profile = Some(crate::simulation::GameTargetBreakProfileConfig {
        capacity: Ratio {
            numerator: 100,
            denominator: 1,
        },
        current_gauge: Ratio {
            numerator: 100,
            denominator: 1,
        },
        broken_duration_us: 3_000_000,
        discord_fraction: None,
    });
    let report = run_completed(&req);
    assert_eq!(report["hits_settled"], 20);
    // Skill contributes 5.4 Energy / 9 Cycle / 1.1 Break. Fourteen Gnaw
    // contacts each add 1.814 Energy / 3.029 Cycle / .364 Break.
    let owner = &report["final_actor_states"][0];
    assert_eq!(owner["granted_energy"], 30);
    assert_eq!(owner["cycle"]["granted"], 51);
    assert_eq!(owner["cycle"]["carry"], "203/500");
    assert_eq!(
        report["final_target_states"][0]["break_state"]["gauge"],
        "23451/250"
    );

    let hits = report["hit_receipts"].as_array().unwrap();
    let shadow_hit = &hits[6];
    assert_eq!(
        crate::simulation::tests::support::hit_metadata(&report, shadow_hit)["packet"]["damage_effect_id"],
        "GE_Player_Skia_SkillShadowAtk_Damage"
    );
    assert_eq!(shadow_hit["time_us"], 1_398_984);
    for (index, hit) in hits[6..].iter().enumerate() {
        assert_eq!(
            crate::simulation::tests::support::hit_metadata(&report, hit)["packet"]["damage_effect_id"],
            "GE_Player_Skia_SkillShadowAtk_Damage"
        );
        assert_eq!(hit["time_us"], 1_398_984 + index as u64 * 350_000);
    }
    // At level 1, ATK=1000, DEF factor=0.5: rate=0.55 -> non_crit_damage = 275/1
    assert_eq!(shadow_hit["non_crit_damage"], json!("275/1"));
}

#[test]
fn skia_melee_exits_gnaw_before_the_first_contact() {
    let mut req = request();
    // Skill recovery finishes at 1_335_873. Cast Melee at 1_350_000 (after recovery, during sneak, before hound at 1_398_984).
    req.actions = vec![
        make_action(
            0,
            0,
            "GA_Skia_Skill",
            "GE_Player_Skia_Skill1_Damage",
            0,
            12_000_000,
        ),
        make_action(
            1_350_000,
            0,
            "GA_Skia_Melee",
            "GE_Player_Skia_Melee1_Damage",
            0,
            0,
        ),
    ];
    req.relative_duration_us = 3_000_000;
    let report = run_completed(&req);
    assert_eq!(report["hits_settled"], 7);
    assert_eq!(report["hit_receipts"][6]["time_us"], 1_350_100);
    assert_eq!(
        crate::simulation::tests::support::json_hit_at(&report, 6)["action"]["ability_id"],
        "GA_Skia_Melee"
    );
    assert_eq!(
        report["final_target_states"][0]["statuses"][0]["id"],
        "skia.fang_thrust"
    );
    assert_eq!(
        report["final_target_states"][0]["statuses"][0]["expires_at_us"],
        6_913_168
    );
    req.actors[0].awakening = ntesim_data::AwakeningSelection::selected([4]).unwrap();
    let a4 = run_game_scenario(&req, &ExecutionLimits::default()).unwrap();
    assert_eq!(
        a4["final_target_states"][0]["statuses"][0]["expires_at_us"],
        12_913_168
    );
}

#[test]
fn skia_suppression_reapplies_existing_remora_once_per_skill_lock() {
    let source = "options duration=10 crit=fixed;
        zero char lvl=80/80 awakening=0 talent=1 start_cycle=100;
        skia char lvl=80/80 awakening=0 talent=1;
        target hp=100000000 def=0 resist%=0; active zero;
        skia swap; wait_until(1.4); skia skill;";
    let req = crate::dsl::compiler::compile_scenario(source, Default::default())
        .unwrap()
        .request;
    let report = run_completed(&req);
    let remora: Vec<_> = report["trace"]
        .as_array()
        .unwrap()
        .iter()
        .filter(|event| event["event_kind"] == "reaction_remora_applied")
        .collect();
    assert_eq!(remora.len(), 2);
    let lock_hit = report["hit_receipts"]
        .as_array()
        .unwrap()
        .iter()
        .find(|hit| crate::simulation::tests::support::hit_metadata(&report, hit)["packet"]["damage_effect_id"] == "GE_Player_Skia_Skill3_Damage")
        .unwrap();
    assert_eq!(remora[1]["from_actor"], 1);
    assert_eq!(remora[1]["time_us"], lock_hit["time_us"]);
}

#[test]
fn skia_gnaw_ratio_uses_a6_and_post_burst_damage_uses_apprehension() {
    let mut req = request();
    req.actions = vec![make_action(
        0,
        0,
        "GA_Skia_Skill",
        "GE_Player_Skia_Skill1_Damage",
        0,
        12_000_000,
    )];
    req.relative_duration_us = 8_000_000;
    let a6 = ntesim_data::AwakeningSelection::selected([6]).unwrap();
    for (awakening, burst, expected) in [
        (ntesim_data::AwakeningSelection::prefix(1), false, "275/1"),
        (a6.clone(), false, "375/1"),
        (a6, true, "450/1"),
    ] {
        let mut req = req.clone();
        req.actors[0].awakening = awakening;
        if burst {
            req.actions = vec![
                make_action(
                    0,
                    0,
                    "GA_Skia_UltraSkill",
                    "GE_Player_Skia_UltraSkill1_Damage",
                    100,
                    20_000_000,
                ),
                make_action(
                    4_200_000,
                    0,
                    "GA_Skia_Skill",
                    "GE_Player_Skia_Skill1_Damage",
                    0,
                    12_000_000,
                ),
            ];
            req.relative_duration_us = 13_000_000;
        }
        let report = run_game_scenario(&req, &ExecutionLimits::default()).unwrap();
        assert_eq!(
            report["execution_completed"], true,
            "{}",
            report["halt_diagnostic"]
        );
        let hit = report["hit_receipts"]
            .as_array()
            .unwrap()
            .iter()
            .find(|hit| crate::simulation::tests::support::hit_metadata(&report, hit)["packet"]["damage_effect_id"] == "GE_Player_Skia_SkillShadowAtk_Damage")
            .unwrap();
        assert_eq!(hit["non_crit_damage"], expected);
    }
}

#[test]
fn skia_state_38_expires_after_5s_without_teammate_switch() {
    let mut req = request();
    req.actions = vec![make_action(
        0,
        0,
        "GA_Skia_Skill",
        "GE_Player_Skia_Skill1_Damage",
        0,
        12_000_000,
    )];
    req.relative_duration_us = 7_000_000;
    let report = run_completed(&req);
    assert_eq!(report["hits_settled"], 20);
}

#[test]
fn skia_two_continuing_cycles_fixture() {
    let mut req = request();
    req.actors[0].initial_energy = 100;
    req.actors[0].energy_capacity = 100;

    req.actions = vec![
        // Cycle 1
        make_action(
            0,
            0,
            "GA_Skia_Skill",
            "GE_Player_Skia_Skill1_Damage",
            0,
            15_154_028,
        ),
        make_action(
            3_000_000,
            0,
            "GA_Skia_UltraSkill",
            "GE_Player_Skia_UltraSkill1_Damage",
            100,
            15_000_000,
        ),
        // Cycle 2
        make_action(
            20_000_000,
            0,
            "GA_Skia_Skill",
            "GE_Player_Skia_Skill1_Damage",
            0,
            15_154_028,
        ),
        make_action(
            27_000_000,
            0,
            "GA_Skia_UltraSkill",
            "GE_Player_Skia_UltraSkill1_Damage",
            0,
            15_000_000,
        ),
    ];
    req.relative_duration_us = 30_000_000;
    let report = run_completed(&req);
    // First Burst cuts Gnaw after five contacts. The second Skill gets fourteen.
    assert_eq!(report["hits_settled"], 39);

    let hits = report["hit_receipts"].as_array().unwrap();
    let shadow_hits: Vec<_> = hits
        .iter()
        .filter(|h| crate::simulation::tests::support::hit_metadata(&report, h)["packet"]["damage_effect_id"] == "GE_Player_Skia_SkillShadowAtk_Damage")
        .collect();
    assert_eq!(shadow_hits.len(), 19);
    assert_eq!(shadow_hits[0]["time_us"], 1_398_984);
    assert_eq!(shadow_hits[5]["time_us"], 21_398_984);

    let burst_hits: Vec<_> = hits
        .iter()
        .filter(|h| crate::simulation::tests::support::hit_metadata(&report, h)["packet"]["damage_effect_id"] == "GE_Player_Skia_UltraSkill1_Damage")
        .collect();
    assert_eq!(burst_hits.len(), 2);
    assert_eq!(burst_hits[0]["time_us"], 3_000_100);
    assert_eq!(burst_hits[1]["time_us"], 27_000_100);
}
