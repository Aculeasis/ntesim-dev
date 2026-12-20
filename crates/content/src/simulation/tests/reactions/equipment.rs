use crate::simulation::ExactFraction;
use crate::simulation::tests::support::{
    assert_completed_source, run_completed_source, run_source,
};

#[test]
fn cycle_stacks_follow_the_living_damage_owner_and_count_each_recipient() {
    for (outgoing, incoming, set, event, tick, count) in [
        (
            "sakiri",
            "lacrimosa",
            "crimsontwinbutterflies",
            "crimson_atk_stack",
            1_920_483,
            1,
        ),
        (
            "mint",
            "zero",
            "firefliesandtheforest",
            "fireflies_crit_stack",
            3_133_333,
            2,
        ),
    ] {
        for (winner, defeated, expected) in [
            (outgoing, false, count),
            (incoming, false, 0),
            (outgoing, true, 0),
        ] {
            let damage = if defeated {
                format!("incoming {outgoing} at={}us damage=10000000;", tick - 1)
            } else {
                String::new()
            };
            let result = run_source(&format!(
                "options duration={tick}us crit=fixed;
                {outgoing} char lvl=80/80 awakening=0 talent=1,1,1 qte=1 start_cycle=100;
                {incoming} char lvl=80/80 awakening=0 talent=1,1,1 qte=1;
                skia char lvl=80/80 awakening=0 talent=1,1,1 qte=1;
                {winner} add stats ci=600; skia add cartridge={set} count=4;
                target hp=100000000 def=0 resist%=0; target hp=100000000 def=0 resist%=0;
                {damage} active {outgoing}; {incoming} swap; wait(4);"
            ));
            assert_completed_source(&result);
            let report = &result.report;
            // Scorch locks t0. A single Blossom emission can settle on both.
            assert_eq!(
                report
                    .hit_receipts
                    .iter()
                    .filter(|hit| hit.time_us == tick)
                    .count(),
                count
            );
            let grants: Vec<_> = report
                .trace
                .iter()
                .filter(|e| e.event_kind == event)
                .map(|e| (e.time_us, e.to_actor))
                .collect();
            assert_eq!(
                grants,
                vec![(tick, Some(2)); expected],
                "{winner}, defeated={defeated}"
            );
        }
    }
}

#[test]
fn hexed_copy_grants_a_stack_for_its_inherited_element() {
    let result = run_source(
        "options duration=2 crit=fixed;
        mint char lvl=80/80 awakening=0 talent=1,1,1 qte=1 start_cycle=100;
        sakiri char lvl=80/80 awakening=0 talent=1,1,1 qte=1;
        mint add cartridge=crimsontwinbutterflies count=4;
        target hp=100000000 def=1080 resist%=0.2; active mint; sakiri swap; wait(3);",
    );
    assert_completed_source(&result);
    let report = &result.report;
    assert_eq!(report.hit_receipts.len(), 2);
    assert_eq!(report.hit_receipts[1].parent_hit_index, Some(0));
    assert_eq!(
        report
            .trace
            .iter()
            .filter(|e| e.event_kind == "crimson_atk_stack")
            .count(),
        report.hit_receipts.len()
    );
}

#[test]
fn scorch_freezes_general_crit_damage_until_the_next_application() {
    let result = run_completed_source(
        "options duration=3.3 crit=fixed;
        exe char lvl=80/80 awakening=0 talent=1,1,1 qte=1 start_cycle=100;
        sakiri char lvl=80/80 awakening=0 talent=1,1,1 qte=1 start_cycle=100;
        elyms char lvl=80/80 awakening=[4] talent=1,1,1 qte=1;
        exe add weapon=fork_exe lvl=80/80 refine=1; exe add stats ci=600;
        target hp=100000000 def=0 resist%=0; incoming elyms at=0.5 damage=10000000;
        active exe; sakiri swap; wait_until(2.2); exe swap; wait(2);",
    );
    let report = &result.report;
    let ticks: Vec<_> = report
        .hit_receipts
        .iter()
        .filter(|hit| {
            report.hit_metadata(hit).unwrap().packet.damage_effect_id == "ntesim.reaction.scorch"
        })
        .collect();
    assert_eq!(ticks.len(), 2);
    // Exe has 50% base, 48% from the Arc and 28% from its T1 passive.
    // Only the first application captures Elyms's 20% team bonus.
    for (hit, percent) in ticks.into_iter().zip([246, 226]) {
        assert_eq!(hit.actor_index, 0);
        assert_eq!(
            hit.crit_damage,
            hit.non_crit_damage
                .mul(ExactFraction::new(percent, 100).unwrap())
                .unwrap()
        );
    }
}

#[test]
fn replacement_scorch_captures_the_new_owners_team_bonus() {
    let result = run_completed_source(
        "options duration=3 crit=fixed;
        adler char lvl=80/80 awakening=0 talent=1,1,1 qte=1 start_cycle=100;
        lacrimosa char lvl=80/80 awakening=0 talent=1,1,1 qte=1;
        zankou char lvl=80/80 awakening=0 talent=1,1,1 qte=1;
        blackbird char lvl=80/80 awakening=6 talent=1,1,1 qte=1;
        target hp=100000000 def=1080 resist%=0;
        active adler; adler skill; lacrimosa swap; wait(4);",
    );
    let report = &result.report;
    let tick = report
        .hit_receipts
        .iter()
        .find(|hit| {
            hit.actor_index == 2
                && report.hit_metadata(hit).unwrap().packet.damage_effect_id
                    == "ntesim.reaction.scorch"
        })
        .unwrap();
    let base = result.request.actors[2].static_stats.crit_damage_bonus;
    let with_blackbird = ExactFraction::from_ratio(base)
        .unwrap()
        .add(ExactFraction::new(13, 10).unwrap())
        .unwrap();
    assert_eq!(
        tick.crit_damage,
        tick.non_crit_damage.mul(with_blackbird).unwrap()
    );
}

#[test]
fn off_field_reactions_use_the_damage_owners_weapon_and_shared_world_cooldown() {
    use ntesim_core::kernel::timing::ClockDomain;
    for (owner, partner, arc, event, timer, tick, icd) in [
        (
            "adler",
            "lacrimosa",
            "knightcandy",
            "knight_candy_crit_stack",
            "knight_candy",
            3_900_483,
            300_000,
        ),
        (
            "sakiri",
            "lacrimosa",
            "demonblade",
            "demon_blade_crit_stack",
            "demon_blade",
            1_920_483,
            300_000,
        ),
        (
            "zero",
            "mint",
            "bitgame",
            "bit_game_off_field_stack",
            "bit_game.off_field",
            3_239_424,
            2_000_000,
        ),
        (
            "haniel",
            "lacrimosa",
            "bitgame",
            "bit_game_off_field_stack",
            "bit_game.off_field",
            5_930_483,
            2_000_000,
        ),
    ] {
        // With seed 42 the third Scorch tick is Adler's first critical hit.
        let result = run_completed_source(&format!(
            "options duration={tick}us crit=random seed=42;
            {owner} char lvl=80/80 awakening=0 talent=1,1,1 qte=1 start_cycle=100;
            {partner} char lvl=80/80 awakening=0 talent=1,1,1 qte=1;
            {owner} add stats ci=600; {owner} add weapon=fork_{arc} refine=1;
            target hp=100000000 def=0 resist%=0 original_atk=1000;
            active {owner}; {partner} swap; wait(6);"
        ));
        let report = &result.report;
        let grants: Vec<_> = report
            .trace
            .iter()
            .filter(|e| e.event_kind == event)
            .map(|e| e.time_us)
            .collect();
        assert_eq!(grants, [tick], "{owner}");
        let catalog = report.timer_catalog.as_ref().unwrap();
        let timers = report
            .state_timeline
            .iter()
            .rev()
            .find_map(|frame| frame.timers.as_ref())
            .unwrap();
        assert!(
            timers.iter().any(|entry| {
                let def = &catalog[entry.timer_def_id];
                def.owner == Some(0)
                    && def.key == format!("proc:{timer}")
                    && def.clock_basis == ClockDomain::World
                    && entry.expires_at_us == tick + icd
            }),
            "{owner}"
        );
    }
}

#[test]
fn off_field_reactions_extend_only_a_live_broken_generation_once() {
    for (partner, duration, defense, repeat, expected) in [
        (
            "sakiri",
            "2.5",
            1_000_000_000,
            "wait_until(5.5); set target.t0.break_gauge=0;",
            vec![(2_239_921, 5_500_000), (6_199_921, 11_000_000)],
        ),
        ("blackbird", "6.000222", 0, "", vec![]),
        ("blackbird", "6.000223", 0, "", vec![(6_000_222, 9_000_223)]),
    ] {
        let result = run_completed_source(&format!(
            "options duration=11 crit=fixed;
            lacrimosa char lvl=80/80 awakening=0 talent=1,1,1 qte=1 start_cycle=100;
            {partner} char lvl=80/80 awakening=0 talent=1,1,1 qte=1;
            lacrimosa add weapon=fork_rose refine=1; lacrimosa add stats ci=600;
            target hp=100000000 def={defense} resist%=0 break_gauge=30 max_break_gauge=30 broken_duration={duration};
            active lacrimosa; set target.t0.break_gauge=0; {partner} swap; {repeat} wait(12);"
        ));
        let report = &result.report;
        let extensions: Vec<_> = report
            .trace
            .iter()
            .filter(|e| e.event_kind == "target_broken_duration_extended")
            .map(|e| (e.time_us, e.data.as_ref().unwrap().expires_at_us.unwrap()))
            .collect();
        assert_eq!(extensions, expected);
        if defense > 0 {
            assert!(
                report
                    .hit_receipts
                    .iter()
                    .any(|hit| hit.time_us == 2_239_921
                        && hit.actor_index == 0
                        && hit.applied_hp_loss == 0)
            );
        }
        crate::simulation::tests::assert_native_replay(&result);
    }
}
