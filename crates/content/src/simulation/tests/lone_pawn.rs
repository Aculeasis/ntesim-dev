use super::support::{
    append_elemental_hit, isolate_atk_damage, run_completed, run_completed_source,
};
use super::*;
use crate::simulation::metadata::InputActionRole;

#[test]
fn lone_pawn_separates_damage_channels_and_refreshes_after_delivery() {
    let mut req = research_request();
    req.relative_duration_us = 32_000_000;
    req.stochastic_crit = None;
    req.actions.clear();
    req.action_metadata.retain(|i, _| *i == 0);
    req.targets[0].defense = 0;
    req.targets[0].resistance = Ratio::zero();
    let owner = &mut req.actors[0];
    owner.character_id = "character:1020".into();
    owner.weapon_id = "weapon:fork_nitsa".into();
    owner.weapon_tier = 1;
    isolate_atk_damage(&mut owner.static_stats);
    owner.static_stats.crit_damage_bonus = Ratio {
        numerator: 1,
        denominator: 2,
    };
    let damage = Ratio {
        numerator: 4,
        denominator: 25,
    };
    owner.gear_procs = vec![GearProcConfig::LonePawn {
        crit_rate_bonus: Ratio {
            numerator: 1,
            denominator: 10,
        },
        mental_bonus: damage,
        psyche_bonus: damage,
        crit_damage_bonus: Ratio {
            numerator: 12,
            denominator: 25,
        },
        duration_us: 25_000_000,
    }];
    for (time, kind, delay) in [
        (0, "PSYCHE", 0),
        (1, "PSYCHICALLY", 1),
        (2, "NATURE", 0),
        (5, "PSYCHICALLY", 0),
        (29, "NATURE", 0),
        (30, "NATURE", 0),
    ] {
        append_elemental_hit(
            &mut req,
            0,
            time * 1_000_000,
            InputActionRole::Normal,
            kind,
            delay * 1_000_000,
        );
    }
    let report = run_completed(&req);
    assert_eq!(
        report["state_timeline"][0]["inspection"][0]["crit_rate"],
        "1/10"
    );
    let hits = report["hit_receipts"].as_array().unwrap();
    // Both hits at 2s settle before Game Changer. The 5s refresh extends it to 30s.
    assert_eq!(
        hits.iter()
            .map(|hit| hit["crit_damage"].as_str().unwrap())
            .collect::<Vec<_>>(),
        ["1740/1", "1740/1", "1500/1", "11484/5", "1980/1", "1500/1"]
    );
}

#[test]
fn lone_pawn_follows_off_field_nova_ownership_without_scaling_fixed_damage() {
    for (winner, expected) in [("haniel", 1), ("lacrimosa", 0)] {
        let run = run_completed_source(&format!(
            "options duration=7 crit=fixed;
            haniel char lvl=80/80 awakening=0 talent=1 start_cycle=100;
            haniel add weapon=fork_nitsa lvl=80/80 refine=1;
            lacrimosa char lvl=80/80 awakening=0 talent=1;
            {winner} add stats ci=600;
            target hp=100000000 def=0 resist%=0 original_atk=1000;
            active haniel; lacrimosa swap; wait(8);"
        ));
        let report = &run.report;
        let nova = report
            .hit_receipts
            .iter()
            .find(|hit| {
                report.hit_metadata(hit).unwrap().packet.damage_effect_id == "ntesim.reaction.nova"
            })
            .unwrap();
        assert_eq!(nova.non_crit_damage, support::fraction(90_000, 1));
        let grants = report
            .trace
            .iter()
            .filter(|e| e.event_kind == "lone_pawn_game_changer")
            .map(|e| (e.time_us, e.from_actor, e.active_actor))
            .collect::<Vec<_>>();
        assert_eq!(grants, vec![(nova.time_us, Some(0), 1); expected]);
    }
}
