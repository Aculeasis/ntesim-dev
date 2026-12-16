use super::*;
use crate::simulation::tests::support::run_completed_source;

#[test]
fn elyms_replays_the_recorded_redirect_with_live_optical_illusion() {
    for (setup, awakening, skill) in [
        ("", 0, "Skill2"),
        ("elyms skill; elyms attack:3;", 0, "Skill3"),
        ("elyms skill;", 6, "Skill3"),
    ] {
        let result = run_completed_source(&format!(
            "options duration=84 crit=fixed;
            hotori char lvl=80/80 awakening=0 talent=8,8,8 qte=8;
            elyms char lvl=80/80 awakening={awakening} talent=8,8,8 qte=8;
            target hp=1000000000 def=0 resist%=0; active elyms;
            elyms skill; {setup}
            hotori swap; hotori skill; elyms swap; elyms skill;
            hotori swap; wait(22); hotori burst; wait(16);
            if .elyms.res.connection != 2 {{ let fail = 1 / 0; }}
            wait(90);"
        ));
        let report = &result.report;
        let dispatch = report
            .trace
            .iter()
            .find(|e| e.event_kind == "hotori_replay_dispatch")
            .unwrap()
            .time_us;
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
