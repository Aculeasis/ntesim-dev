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
