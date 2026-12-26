use super::nitsa::hits;
use super::support::{fraction, isolate_atk_damage, run_completed_source, run_source_with};
use super::*;
use crate::characters::nitsa::reactions::{BACK, FRONT, PASSIVE};
use crate::simulation::reactions::enhancement::PACKET;

const NOVA: &str = "ntesim.reaction.nova";

#[test]
fn ally_nova_grants_two_skill_pairs_and_only_the_highest_capped_extension() {
    // At SS, Remote Control grants 300 Rating. The child grants another 200
    // without retriggering Support, and Exe's two Mental hits grant no Frames.
    let script = "options stop=victory crit=fixed;
        blackbird char lvl=80/80 awakening=0 talent=1 start_cycle=100;
        exe char lvl=80/80 awakening=3 talent=1;
        nitsa char lvl=80/80 awakening=0 talent=1;
        target hp=100000000 def=0 resist%=0; active blackbird;
        exe swap; wait_until(7);
        if .exe.res.rating != 1000 || .exe.res.frames != 19.8 { let failure=1/0; }
        wait_until(13);";
    for (blackbird_base, winner) in [(1000, 0), (1, 2)] {
        let run = run_source_with(script, |config| {
            for member in &mut config.actors {
                let stats = &mut member.actor.static_stats;
                isolate_atk_damage(stats);
                stats.mental_damage_bonus = Ratio::zero();
                stats.cycle_intensity = Ratio::zero();
            }
            config.actors[0].actor.static_stats.base_atk = blackbird_base;
            config.actors[2].actor.static_stats.cycle_intensity = Ratio {
                numerator: 60,
                denominator: 1,
            };
        });
        let report = &run.report;
        let support = hits(report, crate::characters::exe::QTE)[0];
        let mut eligible = 0u128;
        for (actor, packet) in [(1, FRONT), (2, BACK)] {
            let pair = hits(report, packet);
            assert_eq!(pair.len(), 2);
            for (hit, offset) in pair.into_iter().zip([0, 100_000]) {
                let metadata = report.hit_metadata(hit).unwrap();
                assert_eq!(hit.actor_index, actor);
                assert_eq!(hit.time_us, support.time_us + offset);
                assert_eq!(
                    hit.scaling_rate,
                    Ratio {
                        numerator: 6,
                        denominator: 1
                    }
                );
                // Both receive +10% Mental before damage. Only Exe has +20% ATK at SS.
                assert_eq!(
                    hit.non_crit_damage,
                    fraction(if actor == 1 { 7920 } else { 6600 }, 1)
                );
                assert_eq!(metadata.action.ability_id, PASSIVE);
                assert!(metadata.packet.semantic_tags.contains("State.Damage.Skill"));
                assert_eq!(
                    metadata
                        .packet
                        .semantic_tags
                        .contains(crate::characters::packet_semantics::SUMMON_DAMAGE_TAG),
                    actor == 1
                );
                assert!(hit.autonomous_event_index.is_some());
                eligible += u128::from(hit.applied_hp_loss);
            }
        }
        let fixed = hits(report, PACKET);
        assert_eq!(fixed.len(), 1);
        assert_eq!(fixed[0].actor_index, winner);
        assert_eq!(fixed[0].time_us, support.time_us + 5_100_000);
        assert!(!fixed[0].critical);
        let expected = if winner == 0 {
            fraction(eligible, 5)
        } else {
            fraction(eligible * 3, 25)
        };
        assert_eq!(fixed[0].damage, expected);
        let novas = hits(report, NOVA);
        assert_eq!(novas.len(), 2);
        assert_eq!(novas[0].time_us, support.time_us + 5_000_000);
        assert_eq!(novas[1].time_us, support.time_us + 10_100_000);
        assert_eq!(novas[1].actor_index, winner);
        // Level 80 Nova uses 45000 × (1 + CI / 600) from the winning owner.
        assert_eq!(
            novas[1].rounded_damage,
            if winner == 0 { 45_000 } else { 49_500 }
        );
    }
}

#[test]
fn stain_and_nova_share_the_support_cooldown_but_still_create_their_own_reactions() {
    for (second_swap, expected_pairs) in [(10, 1), (19, 2)] {
        let run = run_completed_source(&format!(
            "options stop=victory crit=fixed;
            hathor char lvl=80/80 awakening=0 talent=1 start_cycle=100;
            nitsa char lvl=80/80 awakening=0 talent=1 start_cycle=100;
            exe char lvl=80/80 awakening=0 talent=1;
            target hp=100000000 def=0 resist%=0; active hathor;
            nitsa swap; wait_until({second_swap}); exe swap; wait(12);"
        ));
        let report = &run.report;
        assert_eq!(report.reaction_counts.get("Stain"), Some(&1));
        assert_eq!(report.reaction_counts.get("Nova"), Some(&2));
        let front = hits(report, FRONT);
        let back = hits(report, BACK);
        assert_eq!(front.len(), 2 * expected_pairs);
        assert_eq!(back.len(), 2 * expected_pairs);
        // Nitsa can occupy both roles on her own Support.
        assert!(front[..2].iter().all(|hit| hit.actor_index == 1));
        assert!(back.iter().all(|hit| hit.actor_index == 1));
        assert!(front[2..].iter().all(|hit| hit.actor_index == 2));
        assert_native_replay(&run);
    }
}

#[test]
fn hyperempathy_only_applies_nova_on_final_contact_to_each_target_with_b4_and_chaos() {
    let last = "GE_Player_Nitsa_Sup_Skill_3_Damage";
    for (level, teammate, enabled) in [
        ("80/80", "exe", true),
        ("40/40", "exe", false),
        ("80/80", "hathor", false),
    ] {
        let run = run_completed_source(&format!(
            "options stop=victory crit=fixed;
            nitsa char lvl={level} awakening=1 talent=1;
            {teammate} char lvl=80/80 awakening=0 talent=1;
            target hp=100000000 def=0 resist%=0;
            target hp=100000000 def=0 resist%=0;
            active nitsa; nitsa skill; wait(13);"
        ));
        let report = &run.report;
        let entry = hits(report, last);
        assert_eq!(entry.len(), 2);
        assert!(hits(report, FRONT).is_empty() && hits(report, BACK).is_empty());
        // The triggering hit precedes the ledger. A zero-damage window still
        // reapplies once and has no fixed settlement hit.
        assert!(hits(report, PACKET).is_empty());
        let novas = hits(report, NOVA);
        assert_eq!(novas.len(), if enabled { 4 } else { 0 });
        if enabled {
            for hit in entry {
                let per_target: Vec<_> = novas
                    .iter()
                    .filter(|nova| nova.target_index == hit.target_index)
                    .collect();
                assert_eq!(per_target.len(), 2);
                for (nova, delay) in per_target.into_iter().zip([5_000_000, 10_100_000]) {
                    assert_eq!(nova.time_us, hit.time_us + delay);
                    assert_eq!(nova.actor_index, 0);
                    assert!(nova.switch_origin.is_none());
                    assert!(nova.autonomous_event_index.is_some());
                }
            }
        }
        assert_native_replay(&run);
    }
}

#[test]
fn nitsa_b2_uses_the_wearers_skill_bonus_and_caps_the_settlement_by_nitsa_base_atk() {
    for (level, unlocked) in [("1/20", false), ("80/80", true)] {
        let run = run_source_with(
            &format!(
                "options stop=victory crit=fixed;
                nitsa char lvl={level} awakening=0 talent=1 start_cycle=100;
                daffodil char lvl=80/80 awakening=0 talent=1;
                daffodil add weapon=fork_appliance refine=1;
                target hp=100000000 def=0 resist%=0; active nitsa;
                daffodil swap; wait(12);"
            ),
            |config| {
                for member in &mut config.actors {
                    isolate_atk_damage(&mut member.actor.static_stats);
                    member.actor.static_stats.mental_damage_bonus = Ratio::zero();
                }
                config.actors[0].actor.static_stats.base_atk = 1;
            },
        );
        let report = &run.report;
        if unlocked {
            // Appliance adds 12% to Daffodil's two 600% Skill hits only.
            for (packet, damage) in [(FRONT, 7320), (BACK, 6600)] {
                let pair = hits(report, packet);
                assert_eq!(pair.len(), 2);
                assert!(
                    pair.iter()
                        .all(|hit| hit.non_crit_damage == fraction(damage, 1))
                );
            }
            let fixed = hits(report, PACKET);
            assert_eq!(fixed.len(), 1);
            assert_eq!(fixed[0].damage, fraction(800, 1));
            assert_eq!(hits(report, NOVA).len(), 2);
        } else {
            assert!(hits(report, FRONT).is_empty() && hits(report, BACK).is_empty());
            assert!(hits(report, PACKET).is_empty());
            assert_eq!(hits(report, NOVA).len(), 1);
        }
    }
}
