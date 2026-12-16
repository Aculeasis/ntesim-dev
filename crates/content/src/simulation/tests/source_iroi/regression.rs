use super::{GameActionCommand, PreparedSourceScenario, completed, run};
use crate::simulation::tests::assert_native_replay;

const IROI: &str =
    "iroi char lvl=80/80 awakening=0 talent=8,8,8 qte=8 start_energy=100 start_moon=100;";
const MINT: &str = "mint char lvl=80/80 awakening=0 talent=1,1,1 qte=1 start_hp%=0.01;";
const REVIVE: &str =
    "iroi skill[hold=400ms]; wait_until(2); iroi burst; wait(1); set iroi.res.cycle=0;";

fn party(actors: &str, incoming: &str, actions: &str) -> String {
    format!(
        "options stop=victory crit=fixed; {actors}
        target hp=100000000 def=0 resist%=0; {incoming} active iroi; {actions}"
    )
}

#[test]
fn revived_ally_cannot_switch_or_request_support_from_another_lamb() {
    let team = format!("{IROI} zero char lvl=80/80 awakening=0 talent=8,8,8 qte=8; {MINT}");
    for input in ["mint swap;", "mint attack;"] {
        let actions = format!(
            "{REVIVE} zero swap; wait(2); set zero.res.cycle=100;
            if !.zero.onfield || .mint.support.ready {{let fail=1/0;}} {input}"
        );
        let result = run(&party(&team, "", &actions));
        let rejected = result.report.rejected_action.as_ref().unwrap();
        assert_eq!(rejected.actor_index, 1);
        assert!(matches!(
            result.request.actions[rejected.command_index],
            GameActionCommand::SwitchActor {
                target_actor_index: 2,
                ..
            }
        ));
        assert!(
            result
                .report
                .halt_diagnostic
                .as_ref()
                .unwrap()
                .contains("Regression")
        );
        assert_eq!(result.report.final_buff_state.active_actor_index, 1);
        let cycle = result.report.final_actor_states[1].cycle.as_ref().unwrap();
        assert_eq!((cycle.current, cycle.spent), (100, 0));
        assert_native_replay(&result);
    }
}

#[test]
fn revival_uses_live_max_hp_and_restores_incoming_eligibility() {
    let incoming = "incoming mint at=100ms damage=10;
        incoming mint at=1s damage=100; incoming mint at=3s damage=20;";
    for awakening in ["0", "[6]"] {
        let iroi = IROI.replace("awakening=0", &format!("awakening={awakening}"));
        let team = format!("{iroi} {MINT} mint add cartridge=tinybigadventure count=4;");
        let result = run(&party(
            &team,
            incoming,
            "wait(200ms); iroi skill[hold=400ms]; wait(1);
            iroi burst; wait(1); set iroi.res.cycle=0; mint swap; wait(1);",
        ));
        completed(&result);
        let hits = &result.report.incoming_damage_receipts;
        let base = result.request.actors[1].static_stats.base_hp.unwrap();
        // One 4% stack from the first hit plus the 10% two-piece bonus.
        let live_max = (base * 114 + 50) / 100;
        let restored = if awakening == "0" {
            (live_max + 5) / 10
        } else {
            live_max
        };
        assert_eq!(hits[0].actual_hp_loss, 10);
        assert_eq!(hits[1].hp_before, hits[0].hp_after);
        assert_eq!(hits[1].hp_after, hits[1].hp_before);
        assert_eq!(hits[1].prevented_hp_loss, 100);
        assert_eq!((hits[2].hp_before, hits[2].actual_hp_loss), (restored, 20));
    }
}

#[test]
fn fallen_ally_retains_overflow_until_ivory_revival() {
    let result = run(&party(
        &format!("{IROI} mint char lvl=80/80 awakening=0 talent=1,1,1 qte=1 start_hp=100;"),
        "incoming mint at=100ms damage=100; incoming mint at=200ms damage=30;",
        "wait(300ms); iroi burst; wait(1); set iroi.res.cycle=0; mint swap;",
    ));
    completed(&result);
    let hits = &result.report.incoming_damage_receipts;
    assert!(hits[0].defeated);
    assert_eq!((hits[1].actual_hp_loss, hits[1].overflow), (0, 30));
    assert_eq!(hits[1].prevented_hp_loss, 0);
    let mint = &result.report.final_actor_states[1];
    assert_eq!(mint.hp, (mint.hp_max + 5) / 10);
    assert_eq!(result.report.final_buff_state.active_actor_index, 1);
}

#[test]
fn lambs_neither_receive_nor_redirect_fadias_incoming_shares() {
    let team = format!("{IROI} fadia char lvl=80/80 awakening=0 talent=8,8,8 qte=8; {MINT}");
    let result = run(&party(
        &team,
        "incoming mint at=1s damage=100; incoming iroi at=1s damage=100;",
        "iroi skill[hold=400ms]; wait(2);",
    ));
    completed(&result);
    let hits = &result.report.incoming_damage_receipts;
    assert!(hits.iter().all(|hit| hit.redirected.is_empty()));
    assert_eq!(hits[0].prevented_hp_loss, 100);
    assert_eq!(hits[1].actual_hp_loss, 100);

    let result = run(&party(
        &team,
        "incoming fadia at=6s damage=1000000; incoming fadia at=6000001us damage=101;",
        &format!("{REVIVE} fadia swap; wait(4);"),
    ));
    completed(&result);
    let hits = &result.report.incoming_damage_receipts;
    assert_eq!(hits[0].hp_after, 1);
    let shares = &hits[1].redirected;
    assert_eq!(shares.len(), 1);
    assert_eq!((shares[0].actor_index, shares[0].actual_hp_loss), (0, 50));
}

#[test]
fn party_and_lowest_hp_heals_ignore_regressed_bodies() {
    for (healer, actions, expected) in [
        (
            "jiuyuan char lvl=80/80 awakening=[2] talent=8,8,8 qte=8 start_energy=100;",
            "jiuyuan swap; jiuyuan skill; wait(6); jiuyuan burst; wait(1);",
            &[0, 1][..],
        ),
        (
            "edgar char lvl=80/80 awakening=0 talent=8,8,8 qte=8;",
            "edgar swap; edgar skill; wait(3);",
            &[1][..],
        ),
    ] {
        let result = run(&party(
            &format!("{IROI} {healer} {MINT}"),
            "",
            &format!("{REVIVE} {actions}"),
        ));
        completed(&result);
        let recipients = result
            .report
            .healing_receipts
            .iter()
            .filter(|heal| heal.source_actor_index == 1)
            .map(|heal| heal.recipient_actor_index)
            .collect::<Vec<_>>();
        assert_eq!(recipients, expected, "{actions}");
        assert_eq!(
            result.report.final_actor_states[2].hp,
            result.request.actors[2].initial_hp
        );
    }
}

#[test]
fn nakupeda_selects_the_lowest_ratio_among_real_bodies() {
    let team = format!(
        "haniel char lvl=80/80 awakening=0 talent=1,1,1 qte=1 start_energy=120;
        haniel add weapon=fork_nakupeda refine=1; {IROI} {MINT}"
    );
    let source = party(
        &team,
        "",
        &format!("{REVIVE} haniel swap; haniel burst; wait(1);"),
    );
    // Seed 4 selects the lowest-HP heal for slot zero.
    let result = PreparedSourceScenario::new(&source, Default::default(), &Default::default())
        .unwrap()
        .run(4)
        .unwrap();
    completed(&result);
    let heal = result
        .report
        .trace
        .iter()
        .find(|event| event.event_kind == "nakupeda_heal")
        .unwrap();
    assert_eq!(heal.to_actor, Some(0));
    assert_eq!(
        result.report.final_actor_states[2].hp,
        result.request.actors[2].initial_hp
    );
}

#[test]
fn dream_expiry_cancels_only_unissued_revived_montage_hits() {
    // At 100 Moon the Dream ends 12.5 seconds after Burst release.
    let end = 2_000_000 + 4_004_747 + 12_500_000;
    for offset in [-1, 0, 1] {
        let start = end - 200_178 + offset;
        let result = run(&party(
            &format!("{IROI} {MINT}"),
            "",
            &format!("{REVIVE} mint swap; wait_until({start}us); mint skill; wait(2);"),
        ));
        completed(&result);
        let hits: Vec<_> = result
            .report
            .hit_receipts
            .iter()
            .filter(|hit| hit.actor_index == 1)
            .map(|hit| hit.time_us)
            .collect();
        if offset < 0 {
            assert_eq!(hits, [end as u64 - 1]);
        } else {
            assert!(hits.is_empty(), "{offset}: {hits:?}");
        }
        assert_eq!(result.report.final_buff_state.active_actor_index, 0);
    }
}

fn gun_times(result: &crate::simulation::SourceScenarioReport, since: u64) -> Vec<u64> {
    result
        .report
        .hit_receipts
        .iter()
        .filter(|hit| {
            hit.time_us > since
                && result
                    .report
                    .hit_metadata(hit)
                    .unwrap()
                    .packet
                    .damage_effect_id
                    == "GE_Player_Oneiroi_GunAI_Skill1_Damage"
        })
        .map(|hit| hit.time_us - since)
        .collect()
}

#[test]
fn revived_body_defeat_returns_control_and_restarts_one_lamb() {
    let result = run(&party(
        &format!("{IROI} {MINT}"),
        "incoming mint at=8 damage=1000000;",
        &format!("{REVIVE} mint swap; wait_until(22);"),
    ));
    completed(&result);
    assert_eq!(result.report.final_actor_states[1].hp, 0);
    assert_eq!(result.report.final_buff_state.active_actor_index, 0);
    let death = result.report.incoming_damage_receipts[0].time_us;
    assert_eq!(
        gun_times(&result, death),
        [
            1_500_000, 3_000_000, 4_500_000, 6_000_000, 7_500_000, 9_000_000
        ]
    );
}

#[test]
fn lamb_resumes_after_iroi_defeat_with_another_living_ally() {
    let team = format!("{IROI} {MINT} zero char lvl=80/80 awakening=0 talent=1,1,1 qte=1;");
    let result = run(&party(
        &team,
        "incoming mint at=100ms damage=1000000; incoming iroi at=8 damage=1000000;",
        "wait_until(2); iroi burst; wait(1); set iroi.res.cycle=0; mint swap; wait_until(17);",
    ));
    completed(&result);
    let death = result.report.incoming_damage_receipts[1].time_us;
    assert_eq!(gun_times(&result, death), [1_500_000, 3_000_000, 4_500_000]);
}

#[test]
fn surviving_lambs_cannot_complete_a_wiped_party_rotation() {
    for (incoming, rotation) in [
        (
            "incoming iroi at=1s damage=1000000;",
            "iroi skill[hold=400ms]; wait(10);".to_string(),
        ),
        (
            "incoming iroi at=8s damage=1000000;",
            format!("{REVIVE} mint swap; wait_until(17);"),
        ),
    ] {
        for stop in ["stop=victory", "duration=10"] {
            let text =
                party(&format!("{IROI} {MINT}"), incoming, &rotation).replace("stop=victory", stop);
            let result = run(&text);
            assert!(!result.report.success);
            assert!(!result.report.execution_completed);
            assert!(!result.report.game_dps_computed);
            assert_eq!(
                result.report.absolute_elapsed_us,
                result.report.incoming_damage_receipts[0].time_us
            );
            assert_eq!(result.report.final_actor_states[0].hp, 0);
            assert!(result.report.final_actor_states[1].hp > 0);
            assert!(
                result
                    .report
                    .halt_diagnostic
                    .as_ref()
                    .unwrap()
                    .contains("PARTY_DEFEATED")
            );
            assert_native_replay(&result);
        }
    }
}

#[test]
fn fatal_debt_lamb_uses_the_settled_event_ordinal_on_replay() {
    use crate::simulation::{GameCausalTrigger, GameStateBoundary};
    for lost_iroi in [false, true] {
        let fatal = if lost_iroi {
            "incoming iroi at=2s damage=1000000;"
        } else {
            ""
        };
        let result = run(&format!(
            "options stop=victory crit=fixed;
            baicang char lvl=80/80 awakening=0 talent=1,1,1 qte=1 start_energy=120 start_hp=1000;
            {IROI} target hp=1000000000 def=1080 resist%=0.2; active baicang;
            {fatal} incoming baicang at=3s damage=2000; baicang burst; wait_until(15);"
        ));
        let report = &result.report;
        let death = report
            .trace
            .iter()
            .find(|e| e.event_kind == "actor_defeated")
            .unwrap()
            .time_us;
        assert_eq!(report.final_actor_states[0].hp, 0);
        if lost_iroi {
            assert_eq!(report.absolute_elapsed_us, death);
            assert_native_replay(&result);
            assert!(!report.success && !report.execution_completed);
        } else {
            completed(&result);
            let trigger = report.autonomous_events.first().unwrap().trigger;
            assert!(report.state_timeline.iter().any(|frame| {
                matches!(frame.boundary, GameStateBoundary::Event { ordinal }
                    if frame.time_us == death && trigger == GameCausalTrigger::VitalChange {event_sequence: ordinal as u64})
            }));
        }
    }
}

#[test]
fn ivory_revival_does_not_restore_deliveries_canceled_by_defeat() {
    for (who, cast, death, restore, packet, count) in [
        (
            "zero",
            "wait_until(7); zero skill; hotori swap; set hotori.res.cycle=0;",
            "3595253us",
            "7.7",
            "GE_Player_Female046_Skill4_Damage",
            1,
        ),
        (
            "elyms",
            "elyms burst; wait_until(12); set elyms.res.cycle=0;",
            "2497487us",
            "12.15",
            "GE_Player_Elyms_XieTongSkillA1_Damage",
            4,
        ),
    ] {
        let team = format!(
            "{IROI}
            {who} char lvl=80/80 awakening=0 talent=8,8,8 qte=8 start_energy=100;
            hotori char lvl=80/80 awakening=0 talent=8,8,8 qte=8;"
        );
        for (incoming, expected) in [
            (String::new(), count),
            (format!("incoming {who} at={death} damage=99999;"), 0),
        ] {
            let result = run(&party(
                &team,
                &incoming,
                &format!(
                    "iroi burst; wait_until(5); {who} swap; {cast} iroi swap;
                 wait_until({restore}); set iroi.res.cycle=0; {who} swap; wait(2);"
                ),
            ));
            completed(&result);
            let report = &result.report;
            assert_eq!(report.final_buff_state.active_actor_index, 1);
            assert!(report.final_actor_states[1].hp > 0);
            assert_eq!(
                report
                    .hit_receipts
                    .iter()
                    .filter(
                        |hit| report.hit_metadata(hit).unwrap().packet.damage_effect_id == packet
                    )
                    .count(),
                expected,
                "{who} {incoming}"
            );
            assert_native_replay(&result);
        }
    }
}

#[test]
fn baicang_defeat_cancels_bless_damage_and_healing_even_before_revival() {
    for restore in ["", "set iroi.res.cycle=0; baicang swap;"] {
        let result = run(&party(
            &format!(
                "{IROI} baicang char lvl=80/80 awakening=0 talent=8,8,8 qte=8 start_energy=120;"
            ),
            "incoming baicang at=6.1 damage=99999; incoming baicang at=6.1 damage=99999;",
            &format!(
                "iroi burst; wait_until(5); baicang swap; baicang attack:3;
                wait_until(10); baicang burst; iroi swap; wait_until(13.1); {restore} wait(2);"
            ),
        ));
        completed(&result);
        let report = &result.report;
        assert!(report.incoming_damage_receipts[1].defeated);
        assert_eq!(report.final_actor_states[1].hp > 0, !restore.is_empty());
        assert!(!report.hit_receipts.iter().any(|hit| {
            report
                .hit_metadata(hit)
                .unwrap()
                .packet
                .damage_effect_id
                .starts_with("GE_Player_Cang_WorldC")
        }));
        assert!(
            !report
                .trace
                .iter()
                .any(|e| e.event_kind == "baicang_word_heal")
        );
        assert_native_replay(&result);
    }
}

fn fallen_owner(name: &str, nodes: &str, actions: &str) -> String {
    party(
        &format!("{IROI} {name} char lvl=80/80 awakening={nodes} talent=8,8,8 qte=8 start_hp=100;"),
        &format!("incoming {name} at=100ms damage=100;"),
        &format!(
            "wait(300ms); iroi burst; wait_until(6); set iroi.res.cycle=0; {name} swap; {actions}"
        ),
    )
}

#[test]
fn ivory_revival_restores_hathor_gaze_before_held_skill() {
    let result = run(&fallen_owner(
        "hathor",
        "0",
        "hathor skill[hold=1]; wait(3);",
    ));
    completed(&result);
    assert!(result.report.incoming_damage_receipts[0].defeated);
    assert!(result.report.trace.iter().any(|e| {
        e.event_kind == "hathor_gaze"
            && e.data.as_ref().and_then(|d| d.mark.as_deref()) == Some("enhanced")
    }));
    assert_native_replay(&result);
}

#[test]
fn ivory_revival_restarts_zankous_permanent_delusion_before_any_cast() {
    let result = run(&fallen_owner("zankou", "[1,3]", "wait(2200ms);"));
    completed(&result);
    assert!(result.report.incoming_damage_receipts[0].defeated);
    let trace = &result.report.trace;
    let heals: Vec<_> = trace
        .iter()
        .filter(|e| e.event_kind == "zankou_a3_heal")
        .map(|e| e.time_us)
        .collect();
    assert_eq!(heals, [7_000_000, 8_000_000]);
    assert_native_replay(&result);
}

#[test]
fn ivory_revival_restarts_shinku_watch_after_defeat() {
    let result = run(&fallen_owner(
        "shinku",
        "[3]",
        "wait(3200ms);
         if !.shinku.menacing_gaze.active || .shinku.res.menacing_gaze!=1 {let fail=1/0;}",
    ));
    completed(&result);
    assert!(result.report.incoming_damage_receipts[0].defeated);
    assert_native_replay(&result);
}

#[test]
fn voluntary_regression_does_not_restart_hathors_proximity() {
    let result = run(&party(
        &format!("{IROI} hathor char lvl=80/80 awakening=0 talent=8,8,8 qte=8;"),
        "",
        &format!("{REVIVE} hathor swap; wait(6);"),
    ));
    completed(&result);
    let deadlines: Vec<_> = result
        .report
        .trace
        .iter()
        .filter(|e| {
            e.event_kind == "hathor_gaze_deadline"
                && e.data.as_ref().and_then(|d| d.mark.as_deref()) == Some("proximity")
        })
        .map(|e| e.time_us)
        .collect();
    assert_eq!(deadlines.first(), Some(&0));
    let entry = result
        .report
        .trace
        .iter()
        .find(|e| e.event_kind == "switch_actor")
        .unwrap()
        .time_us;
    assert!(!deadlines.contains(&entry));
}

#[test]
fn renewed_proximity_uses_only_world_observations_available_at_revival() {
    // At 6 s absolute the initial cinematic leaves World at 1.995253 s.
    // The dummy is outside range until World 3 s, then needs all five seconds.
    let result = run(&party(
        &format!("{IROI} hathor char lvl=80/80 awakening=0 talent=8,8,8 qte=8 start_hp=100;"),
        "incoming hathor at=100ms damage=100;
        dummy proximity at=100ms in_proximity=false target=t0;
        dummy proximity at=3 in_proximity=true target=t0;",
        "wait(300ms); iroi burst; wait_until(6); set iroi.res.cycle=0; hathor swap; wait(7);",
    ));
    completed(&result);
    let applications: Vec<_> = result
        .report
        .trace
        .iter()
        .filter(|e| {
            e.event_kind == "hathor_gaze"
                && e.data.as_ref().and_then(|d| d.action.as_deref()) == Some("applied")
        })
        .map(|e| e.time_us)
        .collect();
    assert_eq!(applications, [12_004_747]);
    assert_native_replay(&result);
}
