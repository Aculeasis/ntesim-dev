use super::*;
use crate::simulation::metadata::DamageElement;
use crate::simulation::tests::support::{
    assert_completed_source, run_completed_source, run_source,
};

#[test]
fn adler_replay_runs_blessing_during_time_stop_and_preserves_the_real_cooldown() {
    let result = run_source(
        "options duration=44 crit=fixed;
        hotori char lvl=80/80 awakening=0 talent=1,1,1 qte=1;
        adler char lvl=80/80 awakening=0 talent=1,1,1 qte=1;
        target hp=1000000000 def=0 resist%=0; active hotori;
        hotori skill; wait_until(2); adler swap; adler skill;
        wait_until(7); hotori swap; wait_until(26); hotori burst; wait(16);
        adler swap; adler skill; wait(50);",
    );
    let shields: Vec<_> = result
        .report
        .trace
        .iter()
        .filter(|e| e.event_kind == "adler_blessing_shield")
        .map(|e| (e.time_us, e.to_actor))
        .collect();
    assert_eq!(shields.get(1), Some(&(30_791_134, Some(0))));
    assert_completed_source(&result);
    assert_eq!(shields.len(), 3);
    super::super::assert_native_replay(&result);
}

#[test]
fn adler_replay_captures_fresh_karma_and_preserves_the_old_spread() {
    let targets = "target hp=1000000000 def=0 resist%=0;".repeat(21);
    let result = run_completed_source(&format!(
        "options duration=24 crit=fixed;
        hotori char lvl=80/80 awakening=0 talent=1,1,1 qte=1;
        adler char lvl=80/80 awakening=0 talent=1,1,1 qte=1 start_karma=20;
        zankou char lvl=80/80 awakening=0 talent=1,1,1 qte=1;
        {targets} active hotori; hotori skill; wait_until(2); adler swap; adler skill;
        wait_until(9); zankou swap; zankou skill; zankou attack;
        wait_until(14); hotori swap; wait_until(16); hotori burst; wait(40);"
    ));
    let report = &result.report;
    let first = |target, time| {
        report
            .hit_receipts
            .iter()
            .find(|h| h.actor_index == 1 && h.target_index == target && h.time_us >= time)
            .unwrap()
    };
    // Original Skill has 20 stacks (+40%). The playback consumes zero.
    assert_eq!(first(0, 0).rounded_damage, 1169);
    assert_eq!(first(0, 20_216_431).rounded_damage, 835);
    let hits: Vec<_> = report
        .hit_receipts
        .iter()
        .filter(|h| {
            h.actor_index == 1
                && h.target_index == 0
                && report.hit_metadata(h).unwrap().packet.damage_effect_id
                    == "GE_Player_Adler_Skill2_Damage"
        })
        .collect();
    assert_eq!(hits.len(), 2);
    assert_eq!(
        hits[0].non_crit_damage,
        hits[1]
            .non_crit_damage
            .mul(ExactFraction::new(7, 5).unwrap())
            .unwrap()
    );
    let release = 30_183_333;
    // The first 20 recipients restart at release +0.99 World seconds. The
    // spread outside the cap retains both the old phase and the old multiplier.
    assert_ne!(hits[0].cast_instance, hits[1].cast_instance);
    assert_eq!(first(0, release).cast_instance, hits[1].cast_instance);
    assert_eq!(first(20, release).cast_instance, hits[0].cast_instance);
    assert_eq!(
        (first(0, release).time_us, first(0, release).rounded_damage),
        (31_173_333, 239)
    );
    assert_eq!(
        (
            first(20, release).time_us,
            first(20, release).rounded_damage
        ),
        (30_726_845, 334)
    );
    super::super::assert_native_replay(&result);
}

#[test]
fn replay_keeps_pact_ticks_with_the_cast_that_planted_the_seed() {
    // At 12 s the original Pact continues across playback. At 38 s its
    // natural end has passed and the replay plants a second Pact.
    for (burst, expected) in [(12, [37, 6]), (38, [37, 37])] {
        let run = run_completed_source(&format!(
            "options duration=88 seed=42 crit=fixed;
            hotori char lvl=80/80 awakening=[3] talent=8,8,8 qte=8;
            jiuyuan char lvl=80/80 awakening=0 talent=8,8,8 qte=8;
            target lvl=80 hp=1000000000 def=1080 resist%=0.2 boss=true;
            active hotori; hotori skill; wait_until(2); jiuyuan swap; jiuyuan skill;
            wait_until(7); hotori swap; wait_until({burst}); hotori burst; wait(100);"
        ));
        let mut counts = [0; 2];
        for hit in &run.report.hit_receipts {
            if hit.actor_index == 1 {
                assert_eq!(hit.command_index, Some(3));
                counts[usize::from(hit.cast_instance.is_some())] += 1;
            }
        }
        // Six direct contacts, plus 30 ticks and one end hit for each Pact.
        assert_eq!(counts, expected);
        super::super::assert_native_replay(&run);
    }
}

#[test]
fn linko_replay_strikes_share_the_barrage_clock_without_a_second_selection_pause() {
    for (partner, awakening, offsets) in [
        ("hotori", 0, &[1_600_826][..]),
        ("hotori", 5, &[1_600_826][..]),
        ("nanally", 0, &[1_600_826][..]),
        (
            "xiaozhen",
            0,
            &[1_368_046, 1_521_948, 1_683_418, 2_360_495][..],
        ),
    ] {
        let result = run_completed_source(&format!(
            "options duration=42 crit=fixed;
            hotori char lvl=80/80 awakening=0 talent=1,1,1 qte=1;
            linko char lvl=80/80 awakening={awakening} talent=1,1,1 qte=1;
            nanally char lvl=80/80 awakening=0 talent=1,1,1 qte=1;
            target hp=1000000000 def=0 resist%=0; active hotori;
            hotori skill; wait_until(2); linko swap; linko skill[sync=\"{partner}\"];
            wait_until(7); hotori swap; wait_until(18); hotori burst; wait(16);
            if !.linko.skill.ready || !.nanally.skill.ready || .nanally.authority.active {{
                let fail = 1/0;
            }}
            linko swap; linko attack; wait(50);"
        ));
        let report = &result.report;
        let dispatch = 22_216_431;
        let strikes: Vec<_> = report
            .hit_receipts
            .iter()
            .filter(|h| h.actor_index == 1 && h.time_us >= dispatch)
            .filter_map(|h| {
                let packet = &report.hit_metadata(h).unwrap().packet;
                if packet.damage_effect_id == "GE_Player_Radio072_LTE_Damage" {
                    let element = match partner {
                        "hotori" => DamageElement::Cosmos,
                        "nanally" => DamageElement::Nature,
                        _ => panic!("Xiaozhen cannot trigger an ally strike"),
                    };
                    assert_eq!(packet.element, Some(element));
                } else if !packet.damage_effect_id.contains("ThrowXiaozhen") {
                    return None;
                }
                Some(h.time_us - dispatch)
            })
            .collect();
        assert_eq!(strikes, offsets, "{partner}");
        let blossoms: Vec<_> = report
            .trace
            .iter()
            .filter(|e| e.event_kind == "reaction_blossom_created" && e.time_us >= dispatch)
            .map(|e| (e.time_us - dispatch, e.from_actor))
            .collect();
        if awakening == 5 {
            assert_eq!(blossoms, [(1_600_826, Some(1))]);
        } else {
            assert!(blossoms.is_empty());
        }
        // Sync borrows the partner's element. It does not cast the partner's Skill.
        assert!(report.hit_receipts.iter().all(|hit| hit.actor_index != 2));
        assert_eq!(report.timer_pauses.as_ref().unwrap().len(), 3);
        super::super::assert_native_replay(&result);
    }
}
