use super::nitsa::hits;
use super::support::{assert_completed_source, fraction, prepare_source, run_completed_source};
use crate::simulation::{GameActionCommand, GameCausalTrigger};

const FRACTURED: &str = "GE_Player_Nitsa_Blur_1_Damage";
const SINGLE_TARGET: &str = "GE_Player_Nitsa_Level3_Houtai_1_Damage";

#[test]
fn replayed_hyperempathy_keeps_new_thoughts_and_cannot_reopen_dread_manifest() {
    let result = run_completed_source(
        "options stop=victory crit=fixed;
         hotori char lvl=80/80 awakening=0 talent=8;
         nitsa char lvl=80/80 awakening=1 talent=1;
         target hp=1000000000 def=0 resist%=0;
         active hotori; hotori skill; wait_until(2); nitsa skill, attack:2;
         wait_until(8); hotori swap; wait_until(25);
         if .nitsa.res.scattered_thoughts != 10 { let fail=1/0; }
         hotori burst; wait(16); nitsa swap;
         if .nitsa.res.scattered_thoughts != 10 || .nitsa.hyperempathy.active { let fail=1/0; }
         nitsa skill; wait(4);
         if .nitsa.res.scattered_thoughts != 40 { let fail=1/0; }",
    );
    let report = &result.report;
    assert_eq!(hits(report, "GE_Player_Nitsa_Sup_Skill_3_Damage").len(), 2);
    assert_eq!(hits(report, "GE_Player_Nitsa_Skill1_1_Damage").len(), 1);
    super::assert_native_replay(&result);
}

#[test]
fn multi_hit_redirect_spends_once_and_the_next_normal_preserves_the_remaining_emotion() {
    for (second_hp, living) in [(1, 1), (100_000_000, 2)] {
        let source = prepare_source(&format!(
            "options stop=victory crit=fixed;
             nitsa char lvl=80/80 awakening=[1,3] talent=1,2,3,4;
             elyms char lvl=80/80 awakening=0 talent=8;
             target hp=100000000 def=0 resist%=0.2;
             target hp={second_hp} def=0 resist%=0.2;
             active nitsa; nitsa skill:3;
             elyms skill; elyms attack; nitsa swap;
             if .nitsa.res.condensed_emotion != 1 || .nitsa.res.reforged_self != 1 {{ let fail=1/0; }}"
        ));
        let result = source.run(42).unwrap();
        assert_completed_source(&result);
        let report = &result.report;
        let primary = hits(report, FRACTURED);
        assert_eq!(primary.len(), living);
        let extra = hits(report, SINGLE_TARGET);
        assert_eq!(extra.len(), usize::from(living == 1));
        let event_index = primary[0].autonomous_event_index.unwrap();
        let event = &report.autonomous_events[event_index];
        let GameCausalTrigger::Action { command_index } = event.trigger else {
            panic!("expected allied cast parent");
        };
        let cast = &result.request.actions[command_index];
        assert!(matches!(
            cast,
            GameActionCommand::InvokeAbility { actor_index: 1, .. }
        ));
        assert_eq!((event.actor_index, event.active_actor_index), (0, 1));
        assert_eq!(event.ability_id, "GA_Nitsa_Skill");
        assert_eq!(event.time_us, cast.timestamp_us());
        let inspected = source.inspect_damage(42).unwrap();
        for (i, hit) in report.hit_receipts.iter().enumerate() {
            let metadata = report.hit_metadata(hit).unwrap();
            let expected = match metadata.packet.damage_effect_id.as_str() {
                // Nitsa's level 2 Skill gives 339.3% + 169.68% and a separate 183.3%.
                FRACTURED => fraction(33_930 + 16_968, 10_000),
                SINGLE_TARGET => fraction(1_833, 1_000),
                _ => continue,
            };
            assert_eq!(hit.actor_index, 0);
            assert_eq!(hit.command_index, None);
            assert_eq!(hit.autonomous_event_index, Some(event_index));
            assert_eq!(hit.time_us, event.time_us);
            assert!(metadata.packet.semantic_tags.contains("State.Damage.Skill"));
            assert!(
                !metadata
                    .packet
                    .semantic_tags
                    .contains("State.Damage.Followup")
            );
            let calculation = inspected.hits[i].calculation.as_ref().unwrap();
            assert_eq!(calculation.ratio, expected);
            assert_eq!(calculation.resistance_reduction, fraction(1, 25));
        }
    }
}

#[test]
fn support_on_departure_and_a_second_cast_stack_resistance_before_their_own_hits() {
    let source = prepare_source(
        "options stop=victory crit=fixed;
         nitsa char lvl=80/80 awakening=6 talent=1 start_energy=100 start_cycle=100;
         akane char lvl=80/80 awakening=0 talent=8 start_energy=100;
         target hp=100000000 def=0 resist%=0.2;
         active nitsa; nitsa burst; wait(2); nitsa skill:3;
         akane swap;
         if .nitsa.res.condensed_emotion != 1 || .nitsa.res.reforged_self != 2 { let fail=1/0; }
         akane burst;
         if .nitsa.res.condensed_emotion != 1 || .nitsa.res.reforged_self != 3 { let fail=1/0; }
         akane skill;
         if .nitsa.res.condensed_emotion != 0 || .nitsa.res.reforged_self != 4 { let fail=1/0; }",
    );
    let result = source.run(42).unwrap();
    assert_completed_source(&result);
    let report = &result.report;
    let primary = hits(report, FRACTURED);
    assert_eq!(primary.len(), 2);
    let event = &report.autonomous_events[primary[0].autonomous_event_index.unwrap()];
    let GameCausalTrigger::Action { command_index } = event.trigger else {
        panic!("expected Support parent");
    };
    assert!(matches!(
        result.request.actions[command_index],
        GameActionCommand::SwitchActor { .. }
    ));
    let inspected = source.inspect_damage(42).unwrap();
    let reductions = inspected
        .hits
        .iter()
        .filter(|hit| hit.metadata_id == primary[0].metadata_id)
        .map(|hit| hit.calculation.as_ref().unwrap().resistance_reduction)
        .collect::<Vec<_>>();
    assert_eq!(reductions, [fraction(1, 25), fraction(2, 25)]);
}

#[test]
fn hotori_replayed_support_is_a_new_cast_under_the_original_switch() {
    let result = run_completed_source(
        "options stop=victory crit=fixed;
         nitsa char lvl=80/80 awakening=1 talent=1;
         hotori char lvl=80/80 awakening=0 talent=8 start_cycle=100;
         akane char lvl=80/80 awakening=0 talent=8;
         target hp=1000000000 def=0 resist%=0;
         active nitsa; nitsa skill:4;
         hotori swap; wait_until(10); hotori skill; wait_until(12); akane swap;
         wait_until(15); hotori swap;
         if .nitsa.res.condensed_emotion != 1 || .nitsa.res.reforged_self != 2 { let fail=1/0; }
         wait_until(35); hotori burst; wait(16);
         if .nitsa.res.condensed_emotion != 0 || .nitsa.res.reforged_self != 3 { let fail=1/0; }",
    );
    let report = &result.report;
    let primary = hits(report, FRACTURED);
    assert_eq!(primary.len(), 3);
    let support = &report.autonomous_events[primary[1].autonomous_event_index.unwrap()];
    let replay = &report.autonomous_events[primary[2].autonomous_event_index.unwrap()];
    assert_eq!(support.trigger, replay.trigger);
    assert_eq!(
        (support.active_actor_index, replay.active_actor_index),
        (2, 1)
    );
    assert!(replay.time_us > support.time_us);
    assert!(
        report
            .trace
            .iter()
            .any(|e| { e.event_kind == "hotori_replay_dispatch" && e.time_us == replay.time_us })
    );
}
const THROW: &str = "GE_Player_Haniel_Skill1_Damage";

#[test]
fn haniel_throw_spends_on_first_contact_once_for_all_targets() {
    for (interrupt, contacts) in [
        ("interrupt haniel at=10.3;", 0),
        ("interrupt haniel at=10.6;", 1),
        ("", 2),
    ] {
        let spent = usize::from(contacts != 0);
        let source = prepare_source(&format!(
            "options stop=victory crit=fixed;
             nitsa char lvl=80/80 awakening=1 talent=1;
             haniel char lvl=80/80 awakening=0 talent=1;
             target hp=100000000 def=0 resist%=0.2;
             target hp=100000000 def=0 resist%=0.2;
             {interrupt} active nitsa; nitsa skill:4; wait_until(10); haniel skill; wait(2);
             if .nitsa.res.condensed_emotion != {remaining} || .nitsa.res.reforged_self != {spent} {{ let fail=1/0; }}",
             remaining = 3 - spent
        ));
        let result = source.run(42).unwrap();
        assert_completed_source(&result);
        let report = &result.report;
        let throws = hits(report, THROW);
        let responses = hits(report, FRACTURED);
        assert_eq!(throws.len(), 2 * contacts);
        assert_eq!(responses.len(), 2 * spent);
        if spent == 1 {
            // Both initial recipients precede the A1 RES reduction.
            assert_eq!(throws[0].non_crit_damage, throws[1].non_crit_damage);
            let event = &report.autonomous_events[responses[0].autonomous_event_index.unwrap()];
            let GameCausalTrigger::Action { command_index } = event.trigger else {
                panic!("expected a throw parent");
            };
            assert_eq!(
                event.time_us,
                result.request.actions[command_index].timestamp_us() + 345_126
            );
            assert!(responses.iter().all(|hit| hit.time_us == throws[0].time_us));
        }
        super::assert_native_replay(&result);
    }
}

#[test]
fn haniel_throw_zero_loss_leaves_the_response_for_the_buffed_impact() {
    let source = "options stop=victory crit=fixed;
        nitsa char lvl=80/80 awakening=1 talent=1;
        haniel char lvl=80/80 awakening=0 talent=1;
        target hp=100000000 def=0 resist%=0;
        active nitsa; nitsa skill:4; wait_until(10); haniel skill; wait(2);";
    let result = super::support::run_source_with(source, |config| {
        let stats = &mut config.actors[1].actor.static_stats;
        super::support::isolate_atk_damage(stats);
        stats.atk = crate::formula::Ratio {
            numerator: 1,
            denominator: 10,
        };
    });
    let throws = hits(&result.report, THROW);
    assert_eq!(throws[0].applied_hp_loss, 0);
    assert!(throws[1].applied_hp_loss > 0);
    let response = hits(&result.report, FRACTURED);
    assert_eq!(response.len(), 1);
    assert_eq!(response[0].time_us, throws[1].time_us);
    super::assert_native_replay(&result);
}

#[test]
fn haniel_throw_replay_arms_a_new_contact_under_the_same_command() {
    let result = run_completed_source(
        "options stop=victory crit=fixed;
         nitsa char lvl=80/80 awakening=1 talent=1;
         hotori char lvl=80/80 awakening=0 talent=8;
         haniel char lvl=80/80 awakening=0 talent=1;
         target hp=1000000000 def=0 resist%=0;
         active nitsa; nitsa skill:4; hotori swap; wait_until(10);
         hotori skill; wait_until(12); haniel skill; wait_until(16); hotori swap;
         wait_until(35); hotori burst; wait(16);",
    );
    let report = &result.report;
    let throws = hits(report, THROW);
    // Hotori's own Redirect also consumes one stack.
    let responses = hits(report, FRACTURED);
    assert_eq!(throws.len(), 4);
    assert_eq!(responses.len(), 3);
    assert!(responses[0].time_us < throws[0].time_us);
    let responses = &responses[1..];
    assert_eq!(responses[0].time_us, throws[0].time_us);
    assert_eq!(responses[1].time_us, throws[2].time_us);
    let events = &report.autonomous_events;
    assert_eq!(
        events[responses[0].autonomous_event_index.unwrap()].trigger,
        events[responses[1].autonomous_event_index.unwrap()].trigger
    );
    super::assert_native_replay(&result);
}
