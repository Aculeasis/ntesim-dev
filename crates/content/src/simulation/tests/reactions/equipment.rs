use crate::simulation::tests::support::{assert_completed_source, run_source};

#[test]
fn cycle_stacks_follow_the_living_damage_owner_and_count_each_recipient() {
    for (outgoing, incoming, set, event, tick, count) in [
        (
            "sakiri",
            "lacrimosa",
            "crimsontwinbutterflies",
            "crimson_atk_stack",
            990_000,
            1,
        ),
        (
            "mint",
            "zero",
            "firefliesandtheforest",
            "fireflies_crit_stack",
            2_000_000,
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
                {damage} active {outgoing}; {incoming} swap; wait(3);"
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
