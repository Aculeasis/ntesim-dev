use super::*;
use serde_json::json;

#[test]
fn chiz_grain_acquisition_and_missing_market_have_explicit_contracts() {
    let limits = ExecutionLimits::default();
    for (awakening, expected_grain, capacity) in [
        (&[][..], 450, 15000),
        (&[1][..], 450, 16500),
        (&[1, 4][..], 540, 16500),
        (&[1, 3, 4][..], 765, 16500),
        (&[1, 4, 5][..], 16500, 16500),
        (&[1, 2, 3, 4, 5, 6][..], 16500, 16500),
    ] {
        let mut req = research_request();
        req.stochastic_crit = None;
        req.actors[0].character_id = "character:1073".into();
        req.actors[0].awakening =
            ntesim_data::AwakeningSelection::selected(awakening.iter().copied()).unwrap();
        req.action_metadata.clear();
        req.actions.truncate(1);
        req.action_metadata
            .retain(|index, _| *index < req.actions.len());
        if let GameActionCommand::InvokeAbility {
            ability_id,
            damage_effect_id,
            ..
        } = &mut req.actions[0]
        {
            *ability_id = "GA_Chiichan073_Melee".into();
            *damage_effect_id = "GE_Player_Chiichan073_Melee1_Damage".into();
        }
        let report = run_game_scenario(&req, &limits).unwrap();
        // A4 and R3 together boost the first grant from 450 to 765 in Debt.
        assert_eq!(
            report["final_actor_states"][0]["fractional_resources"]["chiz.grain"]["current"],
            json!(format!("{}/{}", expected_grain, 1))
        );
        assert_eq!(
            report["final_actor_states"][0]["fractional_resources"]["chiz.grain"]["capacity"],
            json!(format!("{}/{}", capacity, 1))
        );
        // Only R6 affects this Normal, reducing target Cosmos resistance before it hits.
        assert_eq!(
            serde_json::from_value::<crate::simulation::ExactFraction>(
                report["hit_receipts"][0]["non_crit_damage"].clone(),
            )
            .unwrap()
            .numerator,
            if awakening.len() == 6 { 450 } else { 400 }
        );
        if let GameActionCommand::InvokeAbility {
            ability_id,
            damage_effect_id,
            ..
        } = &mut req.actions[0]
        {
            *ability_id = "GA_Chiichan073_UltraSkill".into();
            *damage_effect_id = "GE_Player_Chiichan073_UltraSkill1_Damage".into();
        }
        assert!(
            run_game_scenario(&req, &limits)
                .unwrap_err()
                .contains("UNSUPPORTED_CHIZ_GRAIN_MARKET")
        );
    }
}
