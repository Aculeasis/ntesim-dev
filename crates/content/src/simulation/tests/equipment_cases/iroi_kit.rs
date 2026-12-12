use super::super::support::final_buffs;
use super::*;
use crate::simulation::tests::support::run_completed as run;

#[test]
fn iroi_awakening_team_buff_changes_ally_damage_and_burst_grants_revive() {
    let mut req = research_request();
    let iroi = &mut req.actors[0];
    iroi.character_id = "character:1075".into();
    iroi.awakening = ntesim_data::AwakeningSelection::prefix(6);
    iroi.talent_levels = Some([1; 3]);
    iroi.initial_resources.moon = Some(Ratio {
        numerator: 30,
        denominator: 1,
    });
    iroi.initial_energy = 100;
    iroi.energy_capacity = 100;
    iroi.static_stats.base_atk = 1000;
    iroi.static_stats.atk = Ratio {
        numerator: 1000,
        denominator: 1,
    };
    iroi.static_stats.crit_rate = Ratio::zero();
    iroi.weapon_id.clear();
    iroi.set_id = None;
    let mut mint = iroi.clone();
    mint.slot = 1;
    mint.character_id = "character:1019".into();
    mint.awakening = Default::default();
    mint.initial_resources = Default::default();
    req.actors.push(mint);
    req.targets[0].resistance = Ratio::zero();
    req.relative_duration_us = 10_000_000;

    use super::super::support::make_action;
    req.action_metadata.clear();
    req.actions = vec![
        make_action(
            0,
            0,
            "GA_Oneiroi_Skill",
            "GE_Player_Oneiroi_Skill_Gun_Damage",
            0,
            0,
        ),
        GameActionCommand::SwitchActor {
            timestamp_us: 1_449_905,
            target_actor_index: 1,
            cooldown_us: 0,
        },
        make_action(
            1_500_000,
            1,
            "GA_Mint019_Melee",
            "GE_Player_Mint_Melee1_Damage_New",
            0,
            0,
        ),
        GameActionCommand::SwitchActor {
            timestamp_us: 3_000_000,
            target_actor_index: 0,
            cooldown_us: 0,
        },
        make_action(
            3_100_000,
            0,
            "GA_Oneiroi_UltraSkill",
            "GE_Player_Oneiroi_UltraSkill_Damage",
            100,
            0,
        ),
    ];

    let report = run(&req);
    let ally_hit = report["hit_receipts"]
        .as_array()
        .unwrap()
        .iter()
        .find(|hit| crate::simulation::tests::support::hit_metadata(&report, hit)["packet"]["damage_effect_id"] == "GE_Player_Mint_Melee1_Damage_New")
        .unwrap();
    // (1000 + 200 base Skill ATK + 150 A5 ATK) * .104 * 20/39.
    assert_eq!(ally_hit["non_crit_damage"], "72/1");
    assert!(
        final_buffs(&report)
            .iter()
            .any(|buff| buff["id"] == "Buff_Oneiroi075_Level5")
    );

    let trace = report["trace"].as_array().unwrap();
    let revive = trace
        .iter()
        .find(|event| event["event_kind"] == "iroi_a6_revive_grant")
        .unwrap();
    assert_eq!(revive["time_us"], 3_100_000);
    assert_eq!(revive["from_actor"], 0);
    assert_eq!(report["final_actor_states"][0]["spent_energy"], 100);
}
