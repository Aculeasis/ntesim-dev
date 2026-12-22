use super::*;

#[test]
fn sakiri_a4_burst_buff_excludes_self_and_grants_team_atk_to_allies() {
    let mut req = request();
    req.actors[0].awakening = ntesim_data::AwakeningSelection::prefix(4); // A4 Wishful Reliance: 30% of base ATK = 300 to allies
    req.actors[0].talent_levels = Some([1, 1, 1]);

    let mut ally = req.actors[0].clone();
    ally.slot = 1;
    ally.character_id = "character:1019".into();
    ally.awakening = ntesim_data::AwakeningSelection::prefix(0);
    ally.talent_levels = Some([1, 1, 1]);
    req.actors.push(ally);

    req.actions = vec![
        make_action(
            0,
            0,
            "GA_Sagiri_UltraSkill",
            "GE_Player_Sagiri_UltraSkill1_Damage",
            100,
            20_000_000,
        ),
        GameActionCommand::SwitchActor {
            timestamp_us: 1_000_000,
            target_actor_index: 1,
            cooldown_us: 0,
        },
        make_action(
            2_000_000,
            1,
            "GA_Mint019_Melee",
            "GE_Player_Mint_Melee1_Damage_New",
            0,
            0,
        ),
    ];
    req.relative_duration_us = 3_000_000;

    let report = run_completed(&req);
    assert_eq!(report["hits_settled"], 8);

    // Effect4 alone keeps ordinary+300 and separate A4+300 ATK, but lacks resonance_3.
    // Lv1 Burst = 1.2 x5 + 3.0; prefix(4) uses Lv2 = 1.296 x5 + 3.24.
    let mut only_a4 = req.clone();
    only_a4.actors[0].awakening = ntesim_data::AwakeningSelection::selected([4]).unwrap();
    let selected_report = run_game_scenario(&only_a4, &ExecutionLimits::default()).unwrap();
    assert_eq!(
        selected_report["hit_receipts"][0]["non_crit_damage"],
        json!("600/1")
    );
    assert_eq!(
        selected_report["hit_receipts"][5]["non_crit_damage"],
        json!("1500/1")
    );
    assert_eq!(
        selected_report["hit_receipts"][6]["non_crit_damage"],
        json!("416/5")
    );

    for i in 0..5 {
        assert_eq!(report["hit_receipts"][i]["non_crit_damage"], json!("648/1"));
    }
    assert_eq!(
        report["hit_receipts"][5]["non_crit_damage"],
        json!("1620/1")
    );

    // Hit 6: Ally Mint's Normal Attack at t=2.0001s.
    // Ally base ATK = 1000, but has+300 ordinary and+300 A4 ATK! Total ATK = 1600.
    // Mint Lv1 Melee coefficient = 0.104 (13/125).
    // Expected damage = 1600 * 0.104 * 0.5 = 83.2 -> exact: 1600 * (104/1000) * (1/2) = 416/5 = 83.2.
    assert_eq!(report["hit_receipts"][6]["non_crit_damage"], json!("416/5"));

    // Verify self-exclusion: Sakiri attacking after burst receives no self-buff.
    // Her Normal attack at A4 also benefits from resonance_3 (Lv1 + 1 = Lv2, coeff 0.435),
    // but remains at 1000 ATK (not 1300 ATK): 1000 * 0.435 * 0.5 = 435 / 2.
    let mut req_self = request();
    req_self.actors[0].awakening = ntesim_data::AwakeningSelection::prefix(4);
    req_self.actors[0].talent_levels = Some([1, 1, 1]);
    req_self.actions = vec![
        make_action(
            0,
            0,
            "GA_Sagiri_UltraSkill",
            "GE_Player_Sagiri_UltraSkill1_Damage",
            100,
            20_000_000,
        ),
        make_action(
            1_000_000,
            0,
            "GA_Sagiri_Melee",
            "GE_Player_Sagiri_Melee1_Damage",
            0,
            0,
        ),
    ];
    req_self.relative_duration_us = 2_000_000;
    let report_self = run_game_scenario(&req_self, &ExecutionLimits::default()).unwrap();
    assert_eq!(report_self["hits_settled"], 7);
    assert_eq!(
        report_self["hit_receipts"][6]["non_crit_damage"],
        json!("435/2")
    );
}

#[test]
fn sakiri_ordinary_and_a4_carriers_use_only_source_base_and_leave_break_damage_unchanged() {
    let run = |nodes: Vec<u8>, source_base: u64, source_atk: u64, recipient_base: u64| {
        let mut req = request();
        req.actors[0].awakening = ntesim_data::AwakeningSelection::selected(nodes).unwrap();
        req.actors[0].static_stats.base_atk = source_base;
        req.actors[0].static_stats.atk = Ratio {
            numerator: source_atk,
            denominator: 1,
        };
        let mut ally = req.actors[0].clone();
        ally.slot = 1;
        ally.character_id = "character:1019".into();
        ally.awakening = Default::default();
        ally.static_stats.base_atk = recipient_base;
        ally.static_stats.atk = Ratio {
            numerator: 1000,
            denominator: 1,
        };
        req.actors.push(ally);
        let mut off_field = req.actors[1].clone();
        off_field.slot = 2;
        off_field.character_id = "character:1046".into();
        req.actors.push(off_field);
        let mut dead = req.actors[1].clone();
        dead.slot = 3;
        dead.character_id = "character:1008".into();
        dead.initial_hp = 0;
        req.actors.push(dead);
        req.targets[0].break_profile = Some(crate::simulation::GameTargetBreakProfileConfig {
            capacity: Ratio {
                numerator: 1000,
                denominator: 1,
            },
            current_gauge: Ratio {
                numerator: 1000,
                denominator: 1,
            },
            broken_duration_us: 1_000_000,
            discord_fraction: None,
        });
        req.actions = vec![
            make_action(
                0,
                0,
                "GA_Sagiri_UltraSkill",
                "GE_Player_Sagiri_UltraSkill1_Damage",
                100,
                20_000_000,
            ),
            GameActionCommand::TargetGauge {
                timestamp_us: 500_000,
                target_index: 0,
                gauge: Ratio::zero(),
            },
            GameActionCommand::SwitchActor {
                timestamp_us: 1_000_000,
                target_actor_index: 1,
                cooldown_us: 0,
            },
            make_action(
                2_000_000,
                1,
                "GA_Mint019_Melee",
                "GE_Player_Mint_Melee1_Damage_New",
                0,
                0,
            ),
        ];
        req.relative_duration_us = 3_000_000;
        run_game_scenario(&req, &Default::default()).unwrap()
    };
    let baseline = run(vec![], 1000, 1000, 1000);
    let a4 = run(vec![4], 1000, 1000, 1000);
    for (nodes, base, atk, recipient) in [
        (vec![4], 1000, 5000, 9000),
        (vec![4], 1300, 1000, 1000),
        (vec![1, 2, 3], 1000, 1000, 1000),
    ] {
        let report = run(nodes.clone(), base, atk, recipient);
        assert_eq!(
            report["execution_completed"], true,
            "{}",
            report["halt_diagnostic"]
        );
        let buffs = super::support::final_buffs(&report);
        let grants = buffs
            .iter()
            .filter(|b| b["id"] == "Sagiri_QDamUp_AtkAdd" || b["id"] == "Sagiri_Level4_AtkAdd")
            .collect::<Vec<_>>();
        assert_eq!(grants.len(), if nodes.contains(&4) { 4 } else { 2 });
        for buff in grants {
            assert_eq!(
                buff["stat_modifiers"]["atk_add"],
                json!(format!("{}/1", base * 3 / 10))
            );
        }
    }
    let ally_hits = |report: &serde_json::Value| {
        report["hit_receipts"]
            .as_array()
            .unwrap()
            .iter()
            .filter(|h| {
                h["actor_index"] == 1 && crate::simulation::tests::support::hit_metadata(report, h)["packet"]["damage_effect_id"] == "GE_Player_Mint_Melee1_Damage_New"
            })
            .map(|h| serde_json::from_value::<ExactFraction>(h["non_crit_damage"].clone()).unwrap())
            .collect::<Vec<_>>()
    };
    for (a, b) in ally_hits(&baseline).iter().zip(ally_hits(&a4)) {
        assert_eq!(b, a.mul(ExactFraction::new(16, 13).unwrap()).unwrap());
    }
    let breaks = |report: &serde_json::Value| {
        report["hit_receipts"]
            .as_array()
            .unwrap()
            .iter()
            .filter(|h| crate::simulation::tests::support::hit_metadata(report, h)["packet"]["damage_effect_id"] == "ntesim.break.contribution")
            .map(|h| h["non_crit_damage"].clone())
            .collect::<Vec<_>>()
    };
    assert_eq!(breaks(&baseline).len(), 3);
    assert_eq!(breaks(&baseline), breaks(&a4));
}

#[test]
fn sakiri_burst_source_weapon_base_projection_and_rejected_refresh_preserve_both_carriers() {
    let run = |weapon: &str, console: &str, nodes: &str| {
        let source = format!(
            "options stop=victory crit=fixed;sakiri char lvl=80/80 awakening={nodes} talent=1,1,1 qte=1 start_energy=120;{weapon}{console}mint char lvl=80/80 awakening=0 talent=1,1,1 qte=1;target hp=100000000 def=0 resist%=0;active sakiri;sakiri burst;mint swap;mint attack;while .time<20 {{wait(20-.time);}}mint attack;"
        );
        let result = crate::simulation::PreparedSourceScenario::new(
            &source,
            Default::default(),
            &Default::default(),
        )
        .unwrap()
        .run(42)
        .unwrap();
        assert!(
            result.report.execution_completed,
            "{:?}",
            result.report.halt_diagnostic
        );
        super::assert_native_replay(&result);
        result
    };
    let low = run(
        "sakiri add weapon=fork_mofeikesi refine=1 lvl=1/20;",
        "",
        "[4]",
    );
    let high = run(
        "sakiri add weapon=fork_mofeikesi refine=1 lvl=80/80;",
        "",
        "[4]",
    );
    let console = run(
        "sakiri add weapon=fork_mofeikesi refine=1 lvl=80/80;",
        "sakiri add stats atk=5000 atk%=3;",
        "[4]",
    );
    let ordinary = run(
        "sakiri add weapon=fork_mofeikesi refine=1 lvl=80/80;",
        "",
        "[]",
    );
    let base =
        |r: &crate::simulation::SourceScenarioReport| r.request.actors[0].static_stats.base_atk;
    assert!(base(&high) > base(&low));
    assert_eq!(base(&high), base(&console));
    let grants = |r: &crate::simulation::SourceScenarioReport| {
        r.report
            .trace
            .iter()
            .filter(|e| e.event_kind == "sakiri_atk_buff")
            .map(|e| {
                e.data
                    .as_ref()
                    .unwrap()
                    .atk_add
                    .as_deref()
                    .copied()
                    .unwrap()
            })
            .collect::<Vec<_>>()
    };
    assert_eq!(grants(&high), grants(&console));
    assert_eq!(grants(&high).len(), 2);
    let hits = |r: &crate::simulation::SourceScenarioReport| {
        r.report
            .hit_receipts
            .iter()
            .filter(|h| {
                h.actor_index == 1
                    && r.report.hit_metadata(h).unwrap().packet.damage_effect_id
                        == "GE_Player_Mint_Melee1_Damage_New"
            })
            .map(|h| h.non_crit_damage)
            .collect::<Vec<_>>()
    };
    let a = hits(&ordinary);
    let b = hits(&high);
    assert_eq!(a.len(), 2);
    assert_eq!(b.len(), 2);
    assert_eq!(
        b[0].sub(a[0]).unwrap(),
        ExactFraction::new(u128::from(base(&high)) * 39, 1250).unwrap()
    );
    assert_eq!(a[1], b[1]);
    for (a, b) in grants(&low).iter().zip(grants(&high)) {
        assert_eq!(
            b.sub(*a).unwrap(),
            ExactFraction::new(u128::from(base(&high) - base(&low)) * 3, 10).unwrap()
        );
    }
    let mut req = high.request;
    req.input_time_contexts.clear();
    req.actions.truncate(1);
    req.source_exhausted = false;
    let mut rejected = req.actions[0].clone();
    rejected.set_timestamp_us(1_000_000);
    req.actions.push(rejected);
    let report = run_game_scenario(&req, &Default::default()).unwrap();
    assert_eq!(report["execution_completed"], false);
    assert_eq!(
        report["trace"]
            .as_array()
            .unwrap()
            .iter()
            .filter(|e| e["event_kind"] == "sakiri_atk_buff")
            .count(),
        2
    );
    req.actions.truncate(1);
    req.actors[0].initial_energy = 0;
    let report = run_game_scenario(&req, &Default::default()).unwrap();
    assert_eq!(report["execution_completed"], false);
    assert!(
        report["trace"]
            .as_array()
            .unwrap()
            .iter()
            .all(|e| e["event_kind"] != "sakiri_atk_buff")
    );
}

#[test]
fn sakiri_legal_a5_reset_refreshes_each_cap_one_atk_carrier_until_the_exact_new_deadline() {
    let mut req = request();
    req.actors[0].awakening = ntesim_data::AwakeningSelection::selected(vec![4, 5]).unwrap();
    let mut ally = req.actors[0].clone();
    ally.slot = 1;
    ally.character_id = "character:1019".into();
    ally.awakening = Default::default();
    req.actors.push(ally);
    req.targets[0].airborne_until_us = 5_000_000;
    req.targets[0].control_immune = false;
    req.actions = vec![
        make_action(
            0,
            0,
            "GA_Sagiri_UltraSkill",
            "GE_Player_Sagiri_UltraSkill1_Damage",
            100,
            20_000_000,
        ),
        make_action(
            2_000_000,
            0,
            "GA_Sagiri_Skill",
            "GE_Player_Sagiri_Skill3_Damage",
            0,
            12_000_000,
        ),
        make_action(
            3_000_000,
            0,
            "GA_Sagiri_UltraSkill",
            "GE_Player_Sagiri_UltraSkill1_Damage",
            100,
            20_000_000,
        ),
    ];
    req.source_exhausted = true;
    req.action_admission_order = crate::simulation::GameActionAdmissionOrder::AfterSettledEvents;
    for (now, count) in [(20_999_999, 2), (21_000_000, 0)] {
        req.relative_duration_us = now;
        let report = run_game_scenario(&req, &Default::default()).unwrap();
        assert_eq!(
            report["execution_completed"], true,
            "{}",
            report["halt_diagnostic"]
        );
        let buffs = super::support::final_buffs(&report)
            .into_iter()
            .filter(|b| b["id"] == "Sagiri_QDamUp_AtkAdd" || b["id"] == "Sagiri_Level4_AtkAdd")
            .collect::<Vec<_>>();
        assert_eq!(buffs.len(), count);
        for buff in buffs {
            assert_eq!(buff["stacks"], 1);
            assert_eq!(buff["duration"]["expires_at_us"], 21_000_000);
            assert_eq!(buff["stat_modifiers"]["atk_add"], "300/1");
        }
        assert_eq!(report["final_actor_states"][0]["spent_energy"], 200);
    }
}

#[test]
fn sakiri_a4_requires_effect_four_not_any_three_selected_effects() {
    let mut req = request();
    req.actors[0].awakening = ntesim_data::AwakeningSelection::selected([1, 2, 3]).unwrap();
    let mut ally = req.actors[0].clone();
    ally.slot = 1;
    ally.character_id = "character:1019".into();
    ally.awakening = ntesim_data::AwakeningSelection::default();
    req.actors.push(ally);
    req.actions = vec![
        make_action(
            0,
            0,
            "GA_Sagiri_UltraSkill",
            "GE_Player_Sagiri_UltraSkill1_Damage",
            100,
            20_000_000,
        ),
        GameActionCommand::SwitchActor {
            timestamp_us: 1_000_000,
            target_actor_index: 1,
            cooldown_us: 0,
        },
        make_action(
            2_000_000,
            1,
            "GA_Mint019_Melee",
            "GE_Player_Mint_Melee1_Damage_New",
            0,
            0,
        ),
    ];
    req.relative_duration_us = 3_000_000;
    let report = run_completed(&req);
    assert_eq!(report["hit_receipts"][6]["non_crit_damage"], json!("338/5"));
}
