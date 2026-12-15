use super::*;
use crate::simulation::GameActorConfig;

#[test]
fn far_side_of_the_moon_binds_all_five_refinement_curves_and_ignores_cosmetic_exclusives() {
    let tables: BTreeMap<String, Value> = weapon_projection_tables();
    let item = ntesim_data::weapon_definitions::lookup(&tables, "fork_prism")
        .unwrap()
        .1;
    assert_eq!(item["ItemName"]["LocalizedString"], "Far Side of the Moon");
    assert_eq!(
        item["ElementData"]["ApplyGroupType"],
        "ECharacterGroupType::CHARACTER_GROUP_TYPE_TWO"
    );
    assert_eq!(
        item["ElementData"]["ExclusiveCharacterIDArray"],
        json!(["1057"])
    );
    let mut actor: GameActorConfig = projection_wearer("character:1054", "weapon:fork_prism");
    let mut incompatible = actor.clone();
    incompatible.character_id = "character:1003".into();
    assert!(
        crate::weapons::far_side_moon::projection::project(
            &tables,
            1,
            "ntesim-current",
            &mut incompatible,
            &[]
        )
        .unwrap_err()
        .contains("group is incompatible")
    );
    actor.character_id = "character:1054".into();

    let expected = [
        [(3, 20), (7, 25), (7, 25), (1, 5)],
        [(9, 50), (7, 20), (7, 20), (1, 4)],
        [(21, 100), (21, 50), (21, 50), (3, 10)],
        [(6, 25), (49, 100), (49, 100), (7, 20)],
        [(27, 100), (14, 25), (14, 25), (2, 5)],
    ];
    for (tier, values) in (1..=5).zip(expected) {
        actor.weapon_tier = tier;
        actor.gear_procs.clear();
        let report = crate::weapons::far_side_moon::projection::project(
            &tables,
            1,
            "ntesim-current",
            &mut actor,
            &[],
        )
        .unwrap();
        let proc = &report["compiled_proc"];
        for (name, value) in [
            ("crit_rate_bonus", values[0]),
            ("skill_damage_bonus", values[1]),
            ("basic_attack_damage_bonus", values[2]),
            ("lakshana_damage_bonus", values[3]),
        ] {
            assert_eq!(proc[name], json!(format!("{}/{}", value.0, value.1)));
        }
        assert_eq!(proc["duration_us"], 15_000_000);
        assert_eq!(report["native_parameter_report"]["parameter_count"], 5);
        assert_eq!(report["runtime_execution_validated"], true);
        assert_eq!(actor.gear_procs.len(), 1);
    }

    for (name, wrong_unit) in [
        ("buff_Prism_DamageUp2_CD", true),
        ("buff_Prism_DamageUp1", false),
    ] {
        let mut changed = tables.clone();
        actor.weapon_tier = 1;
        let row = changed.get_mut("DT_ForkUpgradeStarDataTable").unwrap()["rows"]["upgradestar_pack_fork_prism_1"]["DataList"]
        .as_array_mut().unwrap();
        row.iter_mut()
            .find(|entry| entry["NameID"] == name)
            .unwrap()["bIsPercent"] = json!(wrong_unit);
        assert!(
            crate::weapons::far_side_moon::projection::project(
                &changed,
                1,
                "ntesim-current",
                &mut actor,
                &[]
            )
            .unwrap_err()
            .contains("unit hint")
        );
    }
    let coverage = ntesim_data::character::released_inventory();
    let catalog = crate::build::studio::catalog(&tables, &coverage).unwrap();
    let procs = catalog["weapon_procs"]["weapon:fork_prism"]
        .as_array()
        .unwrap();
    assert_eq!(procs.len(), 5);
    assert!(procs.iter().all(|proc| proc["kind"] == "far_side_moon"));
}
