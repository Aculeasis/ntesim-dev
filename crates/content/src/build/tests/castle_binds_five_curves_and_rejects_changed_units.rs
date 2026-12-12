use super::*;

#[test]
fn castle_binds_five_curves_and_rejects_changed_units() {
    let (tables, mut scenario, projection) =
        weapon_scenario("character:1021", "weapon:fork_Castle");
    for (tier, numerator, denominator) in
        [(1, 3, 25), (2, 7, 50), (3, 4, 25), (4, 9, 50), (5, 1, 5)]
    {
        scenario.actors[0].weapon_tier = tier;
        let receipts = project_gear(&tables, &mut scenario, &projection).unwrap();
        assert_eq!(
            receipts[0]["compiled_proc"]["healing_bonus"],
            json!(format!("{}/{}", numerator, denominator))
        );
        assert_eq!(receipts[0]["compiled_proc"]["duration_us"], 50_000_000);
    }
    let (tables, mut scenario, projection) =
        weapon_scenario("character:1021", "weapon:fork_Castle");
    let mut wrong_unit = tables.clone();
    *wrong_unit
        .get_mut("DT_ForkUpgradeStarDataTable")
        .unwrap()
        .pointer_mut("/rows/upgradestar_pack_fork_Castle_5/DataList/0/bIsPercent")
        .unwrap() = json!(false);
    assert!(project_gear(&wrong_unit, &mut scenario, &projection).is_err());
    let mut missing_effect_curve = tables.clone();
    missing_effect_curve.get_mut("CT_ForkBuff").unwrap()["rows"]
        .as_object_mut()
        .unwrap()
        .remove("buff_Crowbar_CD");
    assert!(project_gear(&missing_effect_curve, &mut scenario, &projection).is_err());

    let mut missing_curve = tables;
    missing_curve.get_mut("CT_ForkBuff").unwrap()["rows"]
        .as_object_mut()
        .unwrap()
        .remove("buff_Castle_HealUp");
    assert!(project_gear(&missing_curve, &mut scenario, &projection).is_err());

    let tables = weapon_projection_tables();
    let mut incompatible = scenario.actors[0].clone();
    incompatible.character_id = "character:1003".into();
    assert!(
        crate::weapons::castle::projection::compile_native(
            &tables,
            1,
            "ntesim-current",
            &incompatible
        )
        .unwrap_err()
        .contains("group is incompatible")
    );

    let (tables, mut scenario, projection) =
        weapon_scenario("character:1021", "weapon:fork_Castle");
    scenario.actors[0].gear_procs = vec![
        GearProcConfig::CastleHealingBonus {
            healing_bonus: Ratio {
                numerator: 1,
                denominator: 5
            },
            duration_us: 50_000_000,
        };
        2
    ];
    assert!(project_gear(&tables, &mut scenario, &projection).is_err());
}
