use super::super::{baicang_actions, support::run_completed as run};

#[test]
fn baicang_resonance_6_boosts_the_active_ally_only_during_the_domain() {
    for awakening in [0, 6] {
        let mut req = baicang_actions::request();
        req.actors[0].awakening = ntesim_data::AwakeningSelection::prefix(awakening);
        req.actors[0].initial_energy = 120;
        req.actors[0].energy_capacity = 120;
        let mut mint = req.actors[0].clone();
        mint.slot = 1;
        mint.character_id = "character:1019".into();
        mint.awakening = Default::default();
        mint.initial_energy = 0;
        req.actors.push(mint);
        let normal = |time| {
            crate::simulation::tests::support::make_action(
                time,
                1,
                "GA_Mint019_Melee",
                "GE_Player_Mint_Melee1_Damage_New",
                0,
                0,
            )
        };
        req.actions = vec![
            crate::simulation::tests::support::make_action(
                0,
                0,
                "GA_Cang_UltraSkill",
                "GE_Player_Cang_UltraSkill2_Damage",
                120,
                0,
            ),
            super::super::support::switch(2_866_837, 1),
            normal(3_000_000),
            normal(20_000_000),
        ];
        req.relative_duration_us = 22_000_000;
        let report = run(&req);
        let hits = report["hit_receipts"].as_array().unwrap();
        let ticks = hits
            .iter()
            .filter(|hit| crate::simulation::tests::support::hit_metadata(&report, hit)["packet"]["damage_effect_id"] == "GE_Player_Cang_UltraSkill_Damage")
            .collect::<Vec<_>>();
        assert_eq!(ticks.len(), if awakening == 6 { 8 } else { 6 });
        assert!(ticks.iter().all(|hit| hit["actor_index"] == 0));
        let normals = hits
            .iter()
            .filter(|hit| crate::simulation::tests::support::hit_metadata(&report, hit)["packet"]["damage_effect_id"] == "GE_Player_Mint_Melee1_Damage_New")
            .collect::<Vec<_>>();
        assert_eq!(normals.len(), 2);
        assert_eq!(
            normals[0]["non_crit_damage"],
            if awakening == 6 { "312/5" } else { "52/1" }
        );
        assert_eq!(normals[1]["non_crit_damage"], "52/1");
        assert_eq!(report["final_actor_states"][0]["spent_energy"], 120);
    }
}
