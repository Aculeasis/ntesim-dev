use super::*;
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
fn linko_replay_strikes_share_the_barrage_clock_without_a_second_selection_pause() {
    for (partner, offsets) in [
        ("hotori", &[1_600_826][..]),
        (
            "xiaozhen",
            &[1_368_046, 1_521_948, 1_683_418, 2_360_495][..],
        ),
    ] {
        let result = run_completed_source(&format!(
            "options duration=42 crit=fixed;
            hotori char lvl=80/80 awakening=0 talent=1,1,1 qte=1;
            linko char lvl=80/80 awakening=0 talent=1,1,1 qte=1;
            target hp=1000000000 def=0 resist%=0; active hotori;
            hotori skill; wait_until(2); linko swap; linko skill[sync=\"{partner}\"];
            wait_until(7); hotori swap; wait_until(18); hotori burst; wait(16);
            linko swap; linko attack; wait(50);"
        ));
        let report = &result.report;
        let dispatch = 22_216_431;
        let strikes: Vec<_> = report
            .hit_receipts
            .iter()
            .filter(|h| h.actor_index == 1 && h.time_us >= dispatch)
            .filter(|h| {
                let packet = &report.hit_metadata(h).unwrap().packet;
                packet.damage_effect_id == "GE_Player_Radio072_LTE_Damage"
                    || packet.damage_effect_id.contains("ThrowXiaozhen")
            })
            .map(|h| h.time_us - dispatch)
            .collect();
        assert_eq!(strikes, offsets, "{partner}");
        assert_eq!(report.timer_pauses.as_ref().unwrap().len(), 3);
        super::super::assert_native_replay(&result);
    }
}
