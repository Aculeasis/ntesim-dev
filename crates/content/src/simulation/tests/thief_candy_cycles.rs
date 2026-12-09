use super::*;

const SOURCE: &str = include_str!("../../../../../examples/thief-candy-dodge-cycles.nte");

#[test]
fn thief_candy_continuing_cycles_pin_critical_dodge_windows_around_chain_visits() {
    // At three stacks, each rank adds three times its per-stack damage bonus.
    for (tier, bonus) in [(1, 240), (2, 288), (3, 336), (4, 384), (5, 432)] {
        let source = SOURCE.replace("refine=1", &format!("refine={tier}"));
        let req = super::support::live_source_request(&source);
        assert!(req.combat_stamina.is_none());
        let report = run_game_scenario_report(&req, &ExecutionLimits::default()).unwrap();
        assert!(report.execution_completed, "{:?}", report.halt_diagnostic);
        let mut bare_req = req.clone();
        bare_req.actors[0].gear_procs.clear();
        let bare = run_game_scenario_report(&bare_req, &ExecutionLimits::default()).unwrap();
        assert_eq!(report.hit_receipts.len(), bare.hit_receipts.len());

        let dodges: Vec<_> = report
            .player_input_receipts
            .iter()
            .map(|receipt| (receipt.time_us, receipt.critical_success))
            .collect();
        assert_eq!(
            dodges,
            [
                (0, true),
                (500_000, true),
                (1_000_000, true),
                (6_348_340, false),
                (6_848_340, true),
                (18_771_914, true),
                (19_271_914, true),
                (19_771_914, true),
            ]
        );

        let mut boosted = [0; 2];
        let mut between_windows = 0;
        let mut peer_packets = 0;
        let mut boosted_support = false;
        let first_window_end = 16_848_340;
        let second_window_end = 29_771_914;
        for (hit, control) in report.hit_receipts.iter().zip(&bare.hit_receipts) {
            assert_eq!(hit.time_us, control.time_us);
            assert_eq!(
                report.hit_metadata(hit).unwrap().packet.damage_effect_id,
                bare.hit_metadata(control).unwrap().packet.damage_effect_id
            );
            assert_ne!(
                report.hit_metadata(hit).unwrap().packet.damage_effect_id,
                "GE_Player_Sagiri_PerfectEvadeAttack_Damage"
            );
            assert_eq!(hit.actor_index, control.actor_index);
            if report.hit_metadata(hit).unwrap().packet.damage_effect_id
                == "ntesim.reaction.hexed_followup"
            {
                continue;
            }
            let wearer = hit.actor_index == 0
                && report
                    .hit_metadata(hit)
                    .unwrap()
                    .packet
                    .damage_effect_id
                    .starts_with("GE_Player_Sagiri_");
            let first_window = (1_000_000..first_window_end).contains(&hit.time_us);
            let second_window = (19_771_914..second_window_end).contains(&hit.time_us);
            let bonus_active = wearer && (first_window || second_window);
            if bonus_active {
                boosted[usize::from(second_window)] += 1;
                boosted_support |= report.hit_metadata(hit).unwrap().packet.damage_effect_id
                    == "GE_Player_Sagiri_QTE1_Damage";
            } else if wearer && (first_window_end..19_771_914).contains(&hit.time_us) {
                between_windows += 1;
            } else if hit.actor_index == 1 {
                peer_packets += 1;
            }
            let factor =
                ExactFraction::new(if bonus_active { 1000 + bonus } else { 1000 }, 1000).unwrap();
            assert_eq!(
                hit.non_crit_damage,
                control.non_crit_damage.mul(factor).unwrap(),
                "T{tier} {} at {}",
                report.hit_metadata(hit).unwrap().packet.damage_effect_id,
                hit.time_us
            );
        }

        assert!(boosted.into_iter().all(|count| count > 0));
        assert!(between_windows > 0);
        assert!(boosted_support);
        assert!(peer_packets > 0);
        let replay = serde_json::from_value(serde_json::to_value(&req).unwrap()).unwrap();
        let report = serde_json::to_value(report).unwrap();
        assert!(
            super::support::final_buffs(&report)
                .iter()
                .all(|buff| buff["id"] != "thief_candy.critical_dodge_damage_up")
        );
        assert_eq!(
            report,
            run_game_scenario(&replay, &ExecutionLimits::default()).unwrap()
        );
    }
}
