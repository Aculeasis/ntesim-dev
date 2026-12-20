use super::*;

fn adler_recast_ticks(followup: &str) -> [Vec<(u64, usize, u64)>; 2] {
    let targets = "target hp=1000000000 def=0 resist%=0;".repeat(21);
    let result = crate::simulation::tests::support::run_completed_source(&format!(
        "options duration=21 crit=fixed;
         adler char lvl=80/80 awakening=0 talent=1,1,1 qte=1 start_karma=20;
         zankou char lvl=80/80 awakening=0 talent=1,1,1 qte=1;
         {targets} active adler;
         adler skill; wait_until(8); zankou swap; zankou skill; zankou attack;
         wait_until(14); adler swap; wait_until(16.1); adler skill;
         {followup} wait_until(21);"
    ));
    super::assert_native_replay(&result);
    let report = result.report;
    let mut ticks = [Vec::new(), Vec::new()];
    for hit in &report.hit_receipts {
        if hit.time_us > 17_000_000
            && matches!(hit.target_index, 0 | 20)
            && report.hit_metadata(hit).unwrap().packet.damage_effect_id
                == "GE_Player_Adler_Skill_Damage"
        {
            assert_eq!(hit.actor_index, 0);
            ticks[usize::from(hit.target_index == 20)].push((
                hit.time_us,
                hit.command_index.unwrap(),
                hit.rounded_damage,
            ));
        }
    }
    ticks
}

#[test]
fn adler_recast_replaces_only_the_twenty_direct_recipients() {
    let [direct, spread] = adler_recast_ticks("");
    assert_eq!(spread, [(17_513_512, 0, 334), (18_503_512, 0, 334)]);
    assert_eq!(
        direct,
        (1..=4)
            .map(|n| (16_783_512 + n * 990_000, 8, 239))
            .collect::<Vec<_>>()
    );
    // After the first spread expires, a new recipient joins the new donor's phase.
    let [_, renewed] =
        adler_recast_ticks("wait_until(19); zankou swap; zankou skill; zankou attack;");
    assert_eq!(renewed, [spread.as_slice(), &direct[3..]].concat());
}

#[test]
fn spread_copies_the_old_adler_cast_and_karma_but_keeps_live_recipients_phase() {
    // t20 has delivered its last queued tick. Its first spread expires at 19.168823s.
    let run = |start| {
        adler_recast_ticks(&format!(
            "wait_until({start}us); zankou swap; zankou skill; zankou attack[target=t20];"
        ))
    };
    let [direct, spread] = run(17_999_999);
    assert_eq!(
        direct,
        [
            (17_773_512, 8, 239),
            (18_763_512, 8, 239),
            (19_753_512, 0, 334),
            (20_743_512, 0, 334)
        ]
    );
    assert_eq!(
        spread,
        (17..=20)
            .map(|n| (683_512 + n * 990_000, 0, 334))
            .collect::<Vec<_>>()
    );
    let expired = adler_recast_ticks("");
    assert_eq!(run(18_000_000), expired);
    assert_eq!(run(18_000_001), expired);
}

#[test]
fn qualifying_illusion_spread_caps_both_independent_trains_and_preserves_vile_ash_phase() {
    let rotation =
        "repeat 4 {zankou attack; wait(0);} zankou skill; wait(4); zankou skill; zankou burst; zankou burst;
        zankou attack[hold=200ms]; while .zankou.skill.cd>0 {wait(.zankou.skill.cd);} zankou skill; zankou attack; mint swap;";
    let report = run(&request(8, 1, 65, rotation));
    assert_eq!(
        report["execution_completed"], true,
        "{}",
        report["halt_diagnostic"]
    );
    let ticks = packets(&report, "GE_Player_Zankou_DotUltraDamage");
    // Both cinematics retain the original phase. The short Hunt modifier
    // expires before the second tick. Spreading doubles stacks without
    // restarting the next tick's remaining 99,105us.
    assert_eq!(ticks[0]["time_us"], 24_845_713);
    assert_eq!(ticks[0]["non_crit_damage"], "375/4");
    assert_eq!(ticks[1]["non_crit_damage"], "75/1");
    assert_eq!(ticks[2]["time_us"], 26_845_713);
    assert_eq!(ticks[2]["non_crit_damage"], "75/1");
    assert_eq!(ticks[3]["time_us"], 27_845_713);
    assert!(ticks[3..].iter().all(|h| h["non_crit_damage"] == "150/1"));
    assert!(
        ticks
            .windows(2)
            .all(|pair| pair[1]["time_us"].as_u64().unwrap()
                - pair[0]["time_us"].as_u64().unwrap()
                == 1_000_000)
    );
    let heart = packets(&report, "GE_Player_Zankou_DotDamage");
    assert_eq!(heart.last().unwrap()["non_crit_damage"], "260/1");
    let spreads = report["trace"]
        .as_array()
        .unwrap()
        .iter()
        .filter(|e| e["event_kind"] == "zankou_dot_spread")
        .collect::<Vec<_>>();
    assert_eq!(spreads.len(), 1);
    assert_eq!(spreads[0]["data"]["count"], 2);
    assert_eq!(spreads[0]["time_us"], 27_746_608);
}

#[test]
fn spread_preserves_four_carriers_and_the_original_nightmare_owner_without_recursion() {
    let source = "options duration=55 crit=fixed;
        adler char lvl=80/80 awakening=0 talent=1,1,1 qte=1 start_cycle=100;
        lacrimosa char lvl=80/80 awakening=[4] talent=1,1,1 qte=1 start_cycle=100;
        zankou char lvl=80/80 awakening=[4] talent=1,1,1 qte=1 start_energy=120;
        target hp=100000000 def=0 resist%=0; target hp=100000000 def=0 resist%=0;
        active adler; adler skill; lacrimosa swap; lacrimosa skill; zankou swap;
        zankou burst; zankou skill; zankou attack; wait(.duration);";
    let result = crate::simulation::PreparedSourceScenario::new(
        source,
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
    let report = serde_json::to_value(result.report).unwrap();
    let spreads = report["trace"]
        .as_array()
        .unwrap()
        .iter()
        .filter(|e| e["event_kind"] == "zankou_dot_spread")
        .collect::<Vec<_>>();
    assert_eq!(spreads.len(), 1);
    assert_eq!(spreads[0]["data"]["count"], 4);
    for tick in all_packets(&report, "GE_Player_Lacrimosa_Blood_Damage") {
        assert_eq!(tick["actor_index"], 1);
    }
    assert!(
        all_packets(&report, "GE_Player_Zankou_DotUltraDamage")
            .iter()
            .any(|h| h["time_us"].as_u64().unwrap() > 30_000_000)
    );
}

#[test]
fn illusion_spread_refreshes_adler_attached_dot_without_restarting_its_native_phase() {
    let source =
        "options duration=20 crit=fixed; adler char lvl=80/80 awakening=0 talent=1,1,1 qte=1;
        zankou char lvl=80/80 awakening=0 talent=1,1,1 qte=1;
        target hp=100000000 def=0 resist%=0; target hp=100000000 def=0 resist%=0;
        active adler; adler skill; wait(0); zankou swap; zankou skill; zankou attack; wait(.duration);";
    let result = crate::simulation::PreparedSourceScenario::new(
        source,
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
    let report = serde_json::to_value(result.report).unwrap();
    let ticks = packets(&report, "GE_Player_Adler_Skill_Damage");
    assert_eq!(ticks.len(), 11);
    for (i, tick) in ticks.iter().enumerate() {
        assert_eq!(tick["time_us"], 683_512 + (i as u64 + 1) * 990_000);
        assert_eq!(tick["actor_index"], 0);
    }
    let spread = report["trace"]
        .as_array()
        .unwrap()
        .iter()
        .find(|e| e["event_kind"] == "zankou_dot_spread")
        .unwrap();
    assert_eq!(spread["data"]["count"], 2);
}

#[test]
fn overlapping_hunt_and_delusion_contribute_once_to_live_dot_damage_and_critical_damage() {
    let report = run(&request(
        8,
        1,
        35,
        "repeat 4 {zankou attack; wait(0);} zankou skill; wait(0); zankou attack; wait(3); zankou skill; wait(0); mint swap;",
    ));
    assert_eq!(
        report["execution_completed"], true,
        "{} {}",
        report["halt_diagnostic"], report["rejected_action"]
    );
    let ticks = packets(&report, "GE_Player_Zankou_DotDamage");
    // Ten stacks*.026*1000*1.25 Hunt, then1.25 critical multiplier from Delusion.
    assert_eq!(ticks[0]["time_us"], 6_999_438);
    assert_eq!(ticks[0]["non_crit_damage"], "325/1");
    assert_eq!(ticks[0]["crit_damage"], "1625/4");
}

#[test]
fn heartwrench_reapplication_preserves_phase_and_state_through_two_cycles() {
    let report = run(&request(
        8,
        8,
        60,
        "repeat 4 {zankou attack; wait(0);} zankou skill; wait(12);
        repeat 4 {zankou attack; wait(0);} zankou skill; wait(0); mint swap;",
    ));
    assert_eq!(
        report["execution_completed"], true,
        "{} {}",
        report["halt_diagnostic"], report["rejected_action"]
    );
    let ticks = packets(&report, "GE_Player_Zankou_DotDamage");
    // Applications at5.999438 and24.362771:18 five-stack ticks, then30 ten-stack ticks.
    assert_eq!(ticks.len(), 48);
    let mut total = ExactFraction::new(0, 1).unwrap();
    for (i, hit) in ticks.iter().enumerate() {
        assert_eq!(hit["time_us"], 6_999_438 + i as u64 * 1_000_000);
        let damage = if i < 18 {
            if !(7..12).contains(&i) {
                ExactFraction::new(325, 2).unwrap()
            } else {
                ExactFraction::new(130, 1).unwrap()
            }
        } else {
            ExactFraction::new(260, 1).unwrap()
        };
        total = total.add(damage).unwrap();
        assert_eq!(
            serde_json::from_value::<ExactFraction>(hit["non_crit_damage"].clone()).unwrap(),
            damage
        );
    }
    assert_eq!(total, ExactFraction::new(21125, 2).unwrap());
    assert_eq!(report["final_buff_state"]["active_actor_index"], 1);
}

#[test]
fn heartwrench_and_burst_keep_distinct_native_classes_stacks_and_targets() {
    let report = run(&request(
        8,
        1,
        60,
        "zankou attack:4; zankou skill; wait(4); zankou skill; zankou burst; mint swap;",
    ));
    assert_eq!(
        report["execution_completed"], true,
        "{} {}",
        report["halt_diagnostic"], report["rejected_action"]
    );
    let normal = all_packets(&report, "GE_Player_Zankou_DotDamage");
    let burst = all_packets(&report, "GE_Player_Zankou_DotUltraDamage");
    assert_eq!(normal.len(), 72);
    assert_eq!(burst.len(), 58);
    assert_eq!(normal[0]["non_crit_damage"], "325/2");
    assert!(normal.iter().any(|h| h["non_crit_damage"] == "260/1"));
    assert!(burst.iter().all(|h| h["non_crit_damage"] == "75/1"));
    for hit in normal {
        assert_eq!(
            super::support::hit_metadata(&report, hit)["binding"]["packet_ga_name"],
            "GA_Zankou_Melee"
        );
    }
    for hit in burst {
        assert_eq!(
            super::support::hit_metadata(&report, hit)["binding"]["packet_ga_name"],
            "GA_Zankou_UltraSkill"
        );
    }
}

#[test]
fn zero_damage_periodics_continue_without_energy_or_equipment_procs_and_owner_death_cancels() {
    let mut req = request(8, 1, 40, "repeat 4 {zankou attack; wait(0);} zankou skill;");
    req.input_time_contexts.clear();
    // Immune contacts add no pause: submit Skill at Normal4's unpaused end.
    let tail = req.actions.len() - 2;
    for action in &mut req.actions[tail..] {
        action.set_timestamp_us(5_317_583);
    }
    req.actors[0].weapon_id = "weapon:fork_NestBird".into();
    req.actors[0].gear_procs.push(GearProcConfig::NestBirdGaze {
        damage_reduction: Ratio {
            numerator: 9,
            denominator: 50,
        },
        duration_us: 20_000_000,
    });
    for target in &mut req.targets {
        target.resistance = Ratio::one();
    }
    let report = run(&req);
    assert_eq!(packets(&report, "GE_Player_Zankou_DotDamage").len(), 29);
    assert_eq!(report["final_actor_states"][0]["granted_energy"], 0);
    assert!(
        crate::simulation::tests::support::final_buffs(&report)
            .iter()
            .all(|buff| !buff["id"].as_str().unwrap().contains("nest_bird"))
    );
    assert!(report["trace"].as_array().unwrap().iter().all(|event| {
        !event["event_kind"]
            .as_str()
            .unwrap_or("")
            .starts_with("nest_bird")
    }));
    for target in &mut req.targets {
        target.resistance = Ratio::zero();
    }
    req.actors[0].weapon_id.clear();
    req.actors[0].gear_procs.clear();
    req.incoming_damage_events
        .push(crate::simulation::GameActorDamageEvent {
            timestamp_us: 7_000_000,
            actor_index: 0,
            delivered_damage: req.actors[0].initial_hp,
        });
    let report = run(&req);
    assert_eq!(
        report["execution_completed"], true,
        "{} {}",
        report["halt_diagnostic"], report["rejected_action"]
    );
    assert_eq!(packets(&report, "GE_Player_Zankou_DotDamage").len(), 1);
    assert_eq!(report["final_actor_states"][0]["hp"], 0);
    assert!(
        packets(&report, "GE_Player_Zankou_DotDamage")
            .iter()
            .all(|hit| hit["time_us"].as_u64().unwrap() < 7_000_000)
    );
}

#[test]
fn heartwrench_refresh_after_last_old_tick_preserves_phase_and_expiry_drops_old_stacks() {
    for (wait, expected, first_new, damage) in [
        ("23.136667", 59, 35_999_438, 260),
        ("24.136667", 58, 37_499_438, 130),
    ] {
        let report = run(&request(
            8,
            1,
            75,
            &format!(
                "repeat 4 {{zankou attack; wait(0);}} zankou skill; wait({wait});
                repeat 4 {{zankou attack; wait(0);}} zankou skill; wait(0); mint swap;"
            ),
        ));
        assert_eq!(
            report["execution_completed"], true,
            "{} {}",
            report["halt_diagnostic"], report["rejected_action"]
        );
        let ticks = packets(&report, "GE_Player_Zankou_DotDamage");
        assert_eq!(ticks.len(), expected);
        assert_eq!(ticks[29]["time_us"], first_new);
        assert_eq!(ticks[29]["non_crit_damage"], format!("{damage}/1"));
    }
}

#[test]
fn continuing_heartwrench_caps_at_ten_with_live_energy_carry_and_overflow() {
    let rotation = "repeat 4 {zankou attack; wait(0);} zankou skill; wait(12);".repeat(8);
    let report = run(&request(8, 1, 190, &rotation));
    assert_eq!(
        report["execution_completed"], true,
        "{} {}",
        report["halt_diagnostic"], report["rejected_action"]
    );
    let ticks = packets(&report, "GE_Player_Zankou_DotDamage");
    assert_eq!(ticks.last().unwrap()["time_us"], 163_999_438);
    assert_eq!(ticks.last().unwrap()["non_crit_damage"], "260/1");
    assert!(ticks.iter().all(|hit| {
        let d: ExactFraction = serde_json::from_value(hit["non_crit_damage"].clone()).unwrap();
        d.numerator <= d.denominator * 325
    }));
    // Eight(12.287 Normal+3.8 enhanced-entry) Charge, no DoT Charge.
    assert_eq!(report["final_actor_states"][0]["granted_energy"], 128);
    assert_eq!(report["final_actor_states"][0]["overflow_energy"], 8);
    assert_eq!(
        report["final_actor_states"][0]["charge_remainder"],
        "87/125"
    );
}
