use super::*;
use serde_json::json;

use crate::simulation::tests::support::weapon_projection_tables as projection_tables;

fn projection_actor() -> GameActorConfig {
    super::support::projection_wearer("character:1039", "weapon:fork_tuansanlang")
}

fn tuansanlang_proc(bonus: u64) -> GearProcConfig {
    GearProcConfig::TuansanlangTeam {
        break_intensity_bonus: Ratio {
            numerator: bonus,
            denominator: 1,
        },
    }
}

#[test]
fn tuansanlang_projection_binds_five_refinement_tiers() {
    let tables = projection_tables();
    let expected_bonus = [70, 84, 98, 112, 126];
    let mut actor = projection_actor();
    for (tier, bonus) in (1..=5).zip(expected_bonus) {
        actor.weapon_tier = tier as u32;
        actor.gear_procs.clear();
        let report = crate::weapons::tuansanlang::projection::project(
            &tables,
            1,
            "ntesim-current",
            &mut actor,
            &[],
        )
        .unwrap();
        let proc = &report["compiled_proc"];
        assert_eq!(proc["kind"], "tuansanlang_team");
        assert_eq!(
            proc["break_intensity_bonus"],
            json!(format!("{}/{}", bonus, 1))
        );
        assert_eq!(report["native_parameter_report"]["parameter_count"], 1);
        assert_eq!(actor.gear_procs.len(), 1);
    }
}

#[test]
fn tuansanlang_projection_rejects_group_mismatch_and_changed_units() {
    let tables = projection_tables();
    let mut actor = projection_actor();
    actor.character_id = "character:1052".into();
    assert!(
        crate::weapons::tuansanlang::projection::project(
            &tables,
            1,
            "ntesim-current",
            &mut actor,
            &[],
        )
        .unwrap_err()
        .contains("group is incompatible")
    );
    actor.character_id = "character:1039".into();
    let mut changed = tables.clone();
    changed.get_mut("DT_ForkUpgradeStarDataTable").unwrap()["rows"]
        ["upgradestar_pack_fork_tuansanlang_1"]["DataList"]
        .as_array_mut()
        .unwrap()
        .iter_mut()
        .find(|entry| entry["NameID"] == "buff_tuansanlang_Unbal")
        .unwrap()["bIsPercent"] = json!(true);
    assert!(
        crate::weapons::tuansanlang::projection::project(
            &changed,
            1,
            "ntesim-current",
            &mut actor,
            &[],
        )
        .unwrap_err()
        .contains("unit hint")
    );
}

#[test]
fn tuansanlang_validate_config_rejects_mismatches() {
    let limits = ExecutionLimits::default();
    let mut actor = projection_actor();
    let valid = tuansanlang_proc(70);
    let ctx = crate::gear::validation::ConfigContext {
        actor: &actor,
        actor_index: 0,
        limits: &limits,
    };
    let validation = crate::weapons::tuansanlang::validate_config(&valid, &ctx).unwrap();
    assert_eq!(validation.kind, "tuansanlang");

    actor.weapon_id = "weapon:fork_Crowbar".into();
    let ctx = crate::gear::validation::ConfigContext {
        actor: &actor,
        actor_index: 0,
        limits: &limits,
    };
    let err = crate::weapons::tuansanlang::validate_config(&valid, &ctx)
        .err()
        .expect("expected weapon mismatch rejection");
    assert!(err.contains("weapon:fork_tuansanlang"));

    actor.weapon_id = "weapon:fork_tuansanlang".into();
    let ctx = crate::gear::validation::ConfigContext {
        actor: &actor,
        actor_index: 0,
        limits: &limits,
    };
    let zero_bonus = tuansanlang_proc(0);
    let err = crate::weapons::tuansanlang::validate_config(&zero_bonus, &ctx)
        .err()
        .expect("expected zero bonus rejection");
    assert!(err.contains("positive"));
    let bad_ratio = GearProcConfig::TuansanlangTeam {
        break_intensity_bonus: Ratio {
            numerator: 70,
            denominator: 0,
        },
    };
    assert!(crate::weapons::tuansanlang::validate_config(&bad_ratio, &ctx).is_err());
}
