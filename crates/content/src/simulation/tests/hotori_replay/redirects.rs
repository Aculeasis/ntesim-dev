use super::*;
use crate::simulation::tests::support::run_completed_source;

fn playback_time(report: &GameScenarioReport) -> u64 {
    report
        .trace
        .iter()
        .find(|e| e.event_kind == "hotori_replay_dispatch")
        .unwrap()
        .time_us
}

#[test]
fn nanally_finishes_during_hotori_setup_and_replays_without_off_field_authority() {
    let result = run_completed_source(
        "options stop=victory crit=fixed swap_delay=200ms;
        hotori char lvl=80/80 awakening=0 talent=8;
        nanally char lvl=80/80 awakening=0 talent=8;
        target hp=1000000000 def=1080 resist%=0.2;
        active hotori;
        hotori skill; nanally swap; nanally skill;
        wait_until(18); nanally skill; hotori burst;
        while .hotori.time_stop.active { hotori attack; }
        wait(1);
        if .nanally.authority.active || .nanally.skill.cd + .time != 34.2 { let fail = 1/0; }",
    );
    let report = &result.report;
    let dispatch = playback_time(report);
    let pauses = report.timer_pauses.as_ref().unwrap();
    let setup = &pauses[0];
    assert_eq!(setup.start_absolute_us, 18_200_000);
    assert_eq!(setup.end_absolute_us, 20_383_333);
    assert_eq!(dispatch, 22_416_431);
    let hits: Vec<_> = report
        .hit_receipts
        .iter()
        .filter(|hit| hit.actor_index == 1)
        .collect();
    assert_eq!(hits.len(), 15);
    // The second real Skill lands during setup. The copy belongs to the first cast.
    for ((first, second), copy) in hits[..5].iter().zip(&hits[5..10]).zip(&hits[10..]) {
        assert!((setup.start_absolute_us..setup.end_absolute_us).contains(&second.time_us));
        assert_ne!(second.command_index, first.command_index);
        assert_eq!(copy.command_index, first.command_index);
        assert_eq!(copy.time_us - dispatch, first.time_us - 200_000);
    }
    super::super::assert_native_replay(&result);
}

#[test]
fn jiuyuan_replay_keeps_contact_pauses_after_the_owner_starts_another_action() {
    for followup in ["delay(900ms);", "jiuyuan attack;"] {
        let result = run_completed_source(&format!(
            "options stop=victory crit=fixed;
            hotori char lvl=80/80 awakening=0 talent=8;
            jiuyuan char lvl=80/80 awakening=0 talent=8;
            target hp=1000000000 def=0 resist%=0; active hotori;
            hotori skill; wait_until(2); jiuyuan skill; {followup}
            hotori swap; wait(27); hotori burst; wait(20);"
        ));
        let dispatch = playback_time(&result.report);
        let contacts = result
            .report
            .hit_receipts
            .iter()
            .filter(|hit| {
                hit.actor_index == 1
                    && hit.time_us >= dispatch
                    && result
                        .report
                        .hit_metadata(hit)
                        .unwrap()
                        .packet
                        .damage_effect_id
                        .starts_with("GE_Player_Kuhara_Skill")
            })
            .map(|hit| hit.time_us - dispatch)
            .collect::<Vec<_>>();
        assert_eq!(
            contacts,
            [166_614, 516_593, 649_971, 916_628, 916_628, 1_416_646],
            "{followup}"
        );
        super::super::assert_native_replay(&result);
    }
}

#[test]
fn iroi_replay_keeps_its_finite_contacts_during_active_stop() {
    let result = run_completed_source(
        "options stop=victory crit=fixed;
        hotori char lvl=80/80 awakening=0 talent=8;
        iroi char lvl=80/80 awakening=0 talent=8;
        target hp=1000000000 def=0 resist%=0; active hotori;
        hotori skill; wait_until(2); iroi skill; delay(900ms); hotori swap;
        wait(27); hotori burst; wait(20);",
    );
    let dispatch = playback_time(&result.report);
    let contacts = |start, end| {
        result
            .report
            .hit_receipts
            .iter()
            .filter(|hit| hit.actor_index == 1 && (start..end).contains(&hit.time_us))
            .map(|hit| hit.time_us - start)
            .collect::<Vec<_>>()
    };
    let original = contacts(2_000_000, dispatch);
    assert_eq!(original.len(), 10);
    let stop = result.report.timer_pauses.as_ref().unwrap().last().unwrap();
    assert_eq!(contacts(dispatch, stop.end_absolute_us), original);
    super::super::assert_native_replay(&result);
}

#[test]
fn elyms_replays_the_recorded_redirect_with_live_optical_illusion() {
    for (setup, awakening, skill) in [
        ("", 0, "Skill2"),
        ("elyms skill; elyms attack:3;", 0, "Skill3"),
        ("elyms skill;", 6, "Skill3"),
    ] {
        let result = run_completed_source(&format!(
            "options duration=84 crit=fixed;
            hotori char lvl=80/80 awakening=0 talent=8;
            elyms char lvl=80/80 awakening={awakening} talent=8;
            target hp=1000000000 def=0 resist%=0; active elyms;
            elyms skill; {setup}
            hotori swap; hotori skill; delay(900ms); elyms swap; elyms skill;
            hotori swap; wait(22); hotori burst; wait(16);
            if .elyms.res.connection != 2 {{ let fail = 1 / 0; }}
            wait(90);"
        ));
        let report = &result.report;
        let dispatch = playback_time(report);
        let primary = format!("GE_Player_Elyms_{skill}_Damage");
        let hits: Vec<_> = report
            .hit_receipts
            .iter()
            .filter(|h| {
                h.actor_index == 1
                    && report.hit_metadata(h).unwrap().packet.damage_effect_id == primary
            })
            .collect();
        assert_eq!(hits.len(), 10);
        assert_eq!(hits[5].time_us, dispatch + 97_422);
        let playback: Vec<_> = report
            .hit_receipts
            .iter()
            .filter(|h| h.actor_index == 1 && h.time_us >= dispatch)
            .collect();
        // The R6 extra hit and original multiplier require new stacks.
        assert_eq!(playback.len(), 6);
        assert_eq!(playback[5].time_us, dispatch + 1_186_104);
        if skill == "Skill3" {
            let original_multiplier = if awakening == 0 { 2 } else { 5 };
            assert_eq!(
                hits[0].non_crit_damage,
                hits[5]
                    .non_crit_damage
                    .mul(ExactFraction::new(original_multiplier, 1).unwrap())
                    .unwrap()
            );
        }
        super::super::assert_native_replay(&result);
    }
}

#[test]
fn akane_replays_the_synced_variant_and_target_without_a_second_payment() {
    for (input, expected) in [
        ("target=t1", &[(429_237, 1)][..]),
        ("hold=0.3s,target=t1", &[(1_004_348, 0), (1_004_348, 1)][..]),
    ] {
        let result = run_completed_source(&format!(
            "options duration=85 crit=fixed;
            hotori char lvl=80/80 awakening=0 talent=8;
            akane char lvl=80/80 awakening=6 talent=8 start_string_energy=30;
            target hp=1000000000 def=0 resist%=0; target hp=1000000000 def=0 resist%=0;
            active akane; akane skill[{input}]; wait_until(2.5);
            hotori swap; hotori skill; delay(900ms); akane swap; akane skill[target=t0]; akane attack;
            wait(2); hotori swap; let saved = .akane.res.string; wait(32);
            hotori burst; wait(16);
            if .akane.res.string != saved {{ let fail = 1 / 0; }}
            wait(90);"
        ));
        let report = &result.report;
        let dispatch = playback_time(report);
        let hits: Vec<_> = report
            .hit_receipts
            .iter()
            .filter(|h| {
                h.time_us >= dispatch
                    && report.hit_metadata(h).unwrap().packet.damage_effect_id
                        == "GE_Player_Akane_UpgradeSkill_Damage"
            })
            .map(|h| (h.time_us - dispatch, h.target_index))
            .collect();
        assert_eq!(hits, expected);
        super::super::assert_native_replay(&result);
    }
}

#[test]
fn blackbird_replays_evolved_actions_after_the_original_permission_or_form_ends() {
    for (setup, recorded, follow_up, effect, count) in [
        (
            "blackbird attack:5;",
            "delay(900ms); blackbird swap; blackbird skill; wait(2);",
            "",
            "GE_Player_BlackBird_Evolve_Skill_Damage",
            8,
        ),
        // The second N5 grants a fresh permission for the real owner.
        (
            "blackbird attack:5;",
            "delay(900ms); blackbird swap; blackbird skill; blackbird attack:5; wait(2);",
            "blackbird swap; blackbird skill;",
            "GE_Player_BlackBird_Evolve_Skill_Damage",
            12,
        ),
        (
            "wait_until(6);",
            "wait(1.2); lacrimosa swap; wait(1.1); blackbird swap; wait(25);",
            "",
            "GE_Player_BlackBird_Evolve_QTE_Damage",
            2,
        ),
    ] {
        let result = run_completed_source(&format!(
            "options duration=105 crit=fixed;
            hotori char lvl=80/80 awakening=0 talent=8;
            blackbird char lvl=80/80 awakening=0 talent=8 start_energy=100;
            lacrimosa char lvl=80/80 awakening=0 talent=8 start_cycle=100;
            target hp=1000000000 def=0 resist%=0; active blackbird;
            blackbird burst; {setup} hotori swap; hotori skill; {recorded}
            hotori swap; wait(18); hotori burst; wait(16); {follow_up} wait(110);"
        ));
        let report = &result.report;
        let hits = report
            .hit_receipts
            .iter()
            .filter(|h| report.hit_metadata(h).unwrap().packet.damage_effect_id == effect)
            .count();
        assert_eq!(hits, count, "{effect}");
        super::super::assert_native_replay(&result);
    }
}

#[test]
fn playback_preserves_baicangs_banked_objurgate_cooldown_reduction() {
    let result = run_completed_source(
        "options stop=victory swap_delay=200ms;
         hotori char lvl=80/80 awakening=[5] talent=8;
         baicang char lvl=80/80 awakening=[1] talent=8 start_energy=120;
         target hp=1000000000 lvl=80 resist%=0.2; active hotori;
         hotori skill; baicang attack, attack[hold=200ms], skill; hotori swap;
         while .baicang.skill.cd > 1 { hotori attack; }
         baicang burst, attack:4;
         hotori burst; while .hotori.time_stop.active { hotori attack; }
         baicang skill; wait(.baicang.skill.cd); baicang skill;",
    );
    let dispatch = playback_time(&result.report);
    let skills: Vec<_> = result
        .request
        .actions
        .iter()
        .filter_map(|action| match action {
            GameActionCommand::InvokeAbility {
                ability_id,
                timestamp_us,
                ..
            } if ability_id == "GA_Cang_Skill" => Some(*timestamp_us),
            _ => None,
        })
        .collect();
    assert_eq!(skills.len(), 3);
    assert!(skills[0] < dispatch && dispatch < skills[1]);
    // Objurgate landed after the original Skill was ready. The next paid
    // cooldown receives the four seconds saved before the recording played.
    assert_eq!(skills[2] - skills[1], 10_000_000);
    super::super::assert_native_replay(&result);
}

#[test]
fn lacrimosa_playback_uses_its_own_followup_timing_on_return() {
    let charge = "hotori swap; while !.hotori.burst.ready { hotori attack; }";
    let first = "GE_Player_Lacrimosa_Melee1_Damage";
    let fifth = "GE_Player_Lacrimosa_Melee5_Damage";
    for (technique, attacks, setup, delay, expected) in [
        // Return 902,244 or 1,252,244 World us after the replayed Skill.2.
        ("", 1, charge, 0, fifth),
        ("", 1, charge, 350, first),
        // The recorded spin cannot accept a new Normal on field entry.
        ("+params=[technique=rider]", 2, charge, 0, first),
        // Spend Sleep In just before Time Stop. The recorded Gift cannot
        // erase the real Morning Tomato follow-up earned during the opening.
        (
            "+params=[technique=tomato]",
            5,
            "while !.hotori.burst.ready { lacrimosa attack; } lacrimosa skill;",
            0,
            fifth,
        ),
    ] {
        let result = run_completed_source(&format!(
            "options stop=victory swap_delay=200ms;
             hotori char lvl=80/80 awakening=[3] talent=8;
             lacrimosa char lvl=80/80 awakening=0 talent=8 {technique};
             target hp=1000000000 lvl=80 resist%=0.2; active hotori;
             hotori skill; lacrimosa swap, skill, attack:{attacks}; {setup}
             hotori burst; while .hotori.time_stop.active {{ hotori attack; }}
             lacrimosa swap; delay({delay}ms); lacrimosa attack;"
        ));
        let report = &result.report;
        assert!(
            report
                .hit_receipts
                .iter()
                .any(|hit| hit.actor_index == 1 && hit.cast_instance.is_some())
        );
        let command = result.request.actions.len() - 1;
        let hit = report
            .hit_receipts
            .iter()
            .find(|hit| hit.command_index == Some(command))
            .unwrap();
        assert_eq!(
            report.hit_metadata(hit).unwrap().packet.damage_effect_id,
            expected
        );
        super::super::assert_native_replay(&result);
    }
}

#[test]
fn hotori_replay_preserves_lacrimosa_sleep_in_and_ordinary_cooldown() {
    let result = run_completed_source(
        "options stop=victory swap_delay=200ms;
         hotori char lvl=80/80 awakening=[3] talent=8;
         lacrimosa char lvl=80/80 awakening=0 talent=8 +params=[technique=tomato];
         target hp=1000000000 lvl=80 resist%=0.2; active hotori;
         hotori skill; lacrimosa swap, skill, attack:5; hotori swap;
         while !.hotori.burst.ready { hotori attack; }
         hotori burst; while .hotori.time_stop.active { hotori attack; }
         lacrimosa swap, skill;
         if .lacrimosa.skill.cd + .time == 16.430524 { lacrimosa attack; }",
    );
    let report = &result.report;
    let count = |effect| {
        report
            .hit_receipts
            .iter()
            .filter(|h| report.hit_metadata(h).unwrap().packet.damage_effect_id == effect)
            .count()
    };
    // Two Tomato Devil casts (original and playback). The returning owner
    // spends Sleep In on Morning Tomato and continues with the fifth Normal.
    assert_eq!(count("GE_boss_018_act019_Steal_Dmg_BP"), 64);
    assert_eq!(count("GE_Player_Lacrimosa_Skill1_Damage"), 1);
    assert_eq!(count("GE_Player_Lacrimosa_Melee5_Damage"), 2);
    super::super::assert_native_replay(&result);
}

#[test]
fn replayed_scarlet_descent_cannot_restore_an_expired_stance_charge() {
    let result = run_completed_source(
        "options stop=victory swap_delay=200ms;
         hotori char lvl=80/80 awakening=[5] talent=8;
         shinku char lvl=80/80 awakening=[3,5] talent=8;
         target hp=1000000000 lvl=80 resist%=0.2 boss=true; active hotori;
         hotori skill; shinku burst;
         while !.shinku.skill.ready { shinku attack; }
         shinku skill; hotori swap;
         while !.hotori.burst.ready { hotori attack; }
         hotori burst; while .hotori.time_stop.active { hotori attack; }
         if .shinku.res.crimson_judgment > 0 { shinku attack; }",
    );
    let report = &result.report;
    let dispatch = playback_time(report);
    for effect in [
        "GE_Player_Shinku_Skill1_Rage_Damage",
        "GE_Player_Shinku_Skill2_Rage_Damage",
    ] {
        assert!(report.hit_receipts.iter().any(|hit| {
            hit.cast_instance.is_some()
                && report.hit_metadata(hit).unwrap().packet.damage_effect_id == effect
        }));
    }
    assert!(report.trace.iter().any(|event| {
        event.time_us > dispatch && event.event_kind == "shinku_a5_scarlet_descent_heal"
    }));
    assert!(!result.request.actions.iter().any(|action| {
        action.timestamp_us() > dispatch && matches!(action, GameActionCommand::SwitchActor { .. })
    }));
    super::super::assert_native_replay(&result);
}

#[test]
fn hotori_replay_does_not_spend_chiz_skill_stocks() {
    for (record, spend, stocks) in [
        ("skill[hold=6s,stocks=2]", "", 3),
        ("skill", "chiz skill:3;", 0),
    ] {
        let result = run_completed_source(&format!(
            "options stop=victory swap_delay=200ms;
             hotori char lvl=80/80 awakening=[3] talent=8;
             chiz char lvl=80/80 awakening=6 talent=8;
             target hp=1000000000 lvl=80 resist%=0.2; active hotori;
             hotori skill; chiz swap, {record}; delay(700ms); hotori swap;
             while !.hotori.burst.ready {{ hotori attack; }}
             {spend} hotori burst; wait(6);"
        ));
        let report = &result.report;
        let dispatch = playback_time(report);
        assert_eq!(
            report.final_actor_states[1].resources["chiz.skill_stocks"].current(),
            stocks
        );
        assert!(report.hit_receipts.iter().any(|hit| {
            hit.actor_index == 1 && hit.command_index == Some(2) && hit.time_us > dispatch
        }));
        super::super::assert_native_replay(&result);
    }
}
