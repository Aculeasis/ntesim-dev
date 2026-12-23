use super::*;

#[test]
fn registered_native_weapon_projections_satisfy_runtime_validation() {
    let (tables, _, request) = fireflies_fixture();
    let projection = GearProjection {
        policy: GearProjectionPolicy::NativeWeaponCurveV1,
    };
    let mut ids = BTreeSet::new();
    assert!(!gear::WEAPON_ADAPTERS.is_empty());
    for adapter in gear::WEAPON_ADAPTERS {
        assert!(
            ids.insert(adapter.weapon_id),
            "duplicate {}",
            adapter.weapon_id
        );
        for tier in [1, 5] {
            let mut scenario = request.scenario.clone();
            let actor = &mut scenario.actors[0];
            actor.weapon_id = adapter.weapon_id.into();
            actor.character_id = adapter.preview_character_id.into();
            actor.weapon_tier = tier;
            actor.gear_procs.clear();
            let receipts = gear::project_gear(&tables, &mut scenario, &projection)
                .unwrap_or_else(|error| panic!("{} T{tier}: {error}", adapter.weapon_id));
            assert_eq!(receipts.len(), 1);
            assert_eq!(scenario.actors[0].gear_procs.len(), 1);
            crate::gear::validate_config(
                &scenario.actors[0],
                0,
                scenario.relative_duration_us,
                &ExecutionLimits::default(),
            )
            .unwrap_or_else(|error| panic!("{} T{tier}: {error}", adapter.weapon_id));
        }
    }
}

#[test]
fn dotted_horizon_weapon_projects_global_progression_and_all_five_refinements() {
    let (tables, _, request) = fireflies_fixture();
    let projection = GearProjection {
        policy: GearProjectionPolicy::NativeWeaponCurveV1,
    };
    let mut scenario = request.scenario;
    let actor = &mut scenario.actors[0];
    actor.weapon_id = "weapon:fork_exe".into();
    actor.character_id = "character:1020".into();
    actor.gear_procs.clear();
    assert!(
        gear::project_gear(&tables, &mut scenario, &projection)
            .unwrap_err()
            .contains("group is incompatible")
    );
    scenario.actors[0].character_id = "character:1010".into();
    for (index, (crit, atk, summon)) in [
        ("7/25", "7/25", "1/50"),
        ("31/100", "7/20", "1/40"),
        ("17/50", "21/50", "3/100"),
        ("37/100", "49/100", "7/200"),
        ("2/5", "14/25", "1/25"),
    ]
    .into_iter()
    .enumerate()
    {
        let actor = &mut scenario.actors[0];
        actor.weapon_tier = index as u32 + 1;
        actor.gear_procs.clear();
        let receipts = gear::project_gear(&tables, &mut scenario, &projection).unwrap();
        let proc = &receipts[0]["compiled_proc"];
        assert_eq!(proc["crit_damage_bonus"], crit);
        assert_eq!(proc["atk_bonus"], atk);
        assert_eq!(proc["summon_damage_per_stack"], summon);
        assert_eq!(proc["duration_us"], 20_000_000);
    }

    let mut weapon = ntesim_data::weapon::Request {
        schema_version: 1,
        content_id: "ntesim-current".into(),
        weapon_id: "weapon:fork_exe".into(),
        level: 80,
        breakthrough: 6,
        refinement: 1,
    };
    let report = ntesim_data::weapon::compile(&tables, &weapon).unwrap();
    assert_eq!(report["attributes"]["AtkBase"], make_receipt("570", "1"));
    assert_eq!(
        report["attributes"]["CritDamageBase"],
        make_receipt("12", "25")
    );
    weapon.breakthrough = 5;
    assert!(ntesim_data::weapon::compile(&tables, &weapon).is_err());
}

#[test]
fn lone_pawn_projects_solid_progression_and_all_refinements() {
    let (tables, _, request) = fireflies_fixture();
    let projection = GearProjection {
        policy: GearProjectionPolicy::NativeWeaponCurveV1,
    };
    let mut scenario = request.scenario;
    let actor = &mut scenario.actors[0];
    actor.weapon_id = "weapon:fork_nitsa".into();
    actor.character_id = "character:1010".into();
    actor.gear_procs.clear();
    assert!(
        gear::project_gear(&tables, &mut scenario, &projection)
            .unwrap_err()
            .contains("group is incompatible")
    );
    scenario.actors[0].character_id = "character:1020".into();
    for (index, (rate, damage, crit)) in [
        ("1/10", "4/25", "12/25"),
        ("1/8", "1/5", "3/5"),
        ("3/20", "6/25", "18/25"),
        ("7/40", "7/25", "21/25"),
        ("1/5", "8/25", "24/25"),
    ]
    .into_iter()
    .enumerate()
    {
        scenario.actors[0].weapon_tier = index as u32 + 1;
        scenario.actors[0].gear_procs.clear();
        let receipts = gear::project_gear(&tables, &mut scenario, &projection).unwrap();
        assert_eq!(
            receipts[0]["compiled_proc"],
            json!({
                "kind": "lone_pawn", "crit_rate_bonus": rate,
                "mental_bonus": damage, "psyche_bonus": damage,
                "crit_damage_bonus": crit, "duration_us": 25_000_000
            })
        );
    }
    for (level, breakthrough, atk, crit) in
        [(1, 0, "37", ("12", "125")), (80, 6, "570", ("6", "25"))]
    {
        let weapon = ntesim_data::weapon::Request {
            schema_version: 1,
            content_id: "ntesim-current".into(),
            weapon_id: "weapon:fork_nitsa".into(),
            level,
            breakthrough,
            refinement: 1,
        };
        let report = ntesim_data::weapon::compile(&tables, &weapon).unwrap();
        assert_eq!(report["attributes"]["AtkBase"], make_receipt(atk, "1"));
        assert_eq!(
            report["attributes"]["CritBase"],
            make_receipt(crit.0, crit.1)
        );
    }
}
