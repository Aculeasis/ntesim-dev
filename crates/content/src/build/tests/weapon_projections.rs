use super::*;

/// Independent arithmetic oracles: (field, T1 numerator, per-tier step, denominator).
fn check_ordered_projection(
    native_id: &str,
    fractions: &[(&str, u128, u128, u128)],
    times: &[(&str, u64)],
) {
    let (tables, _, request) = fireflies_fixture();
    let mut actor = request.scenario.actors[0].clone();
    actor.weapon_id = format!("weapon:{native_id}");
    actor.gear_procs.clear();
    let adapter = gear::WEAPON_ADAPTERS
        .iter()
        .find(|adapter| adapter.weapon_id.eq_ignore_ascii_case(&actor.weapon_id))
        .unwrap();
    let project = |tables: &BTreeMap<String, Value>,
                   actor: &mut crate::simulation::GameActorConfig| {
        adapter.project(tables, 1, "ntesim-current", 20_000_000, actor)
    };
    let mut previous = Value::Null;
    for tier in 1..=5 {
        actor.weapon_tier = tier;
        let report = project(&tables, &mut actor).unwrap();
        for &(field, first, step, denominator) in fractions {
            let actual: Ratio =
                serde_json::from_value(report["compiled_proc"][field].clone()).unwrap();
            assert_eq!(
                ExactFraction::from_ratio(actual).unwrap(),
                ExactFraction::new(first + u128::from(tier - 1) * step, denominator).unwrap(),
                "{native_id} T{tier} {field}",
            );
        }
        for &(field, expected) in times {
            assert_eq!(
                report["compiled_proc"][field], expected,
                "{native_id} T{tier} {field}"
            );
        }
        assert_eq!(actor.gear_procs.len(), 1);
        assert_eq!(report["replaced_proc"], previous);
        previous = report["compiled_proc"].clone();
        assert_eq!(
            serde_json::to_value(&actor.gear_procs[0]).unwrap(),
            previous
        );
    }

    let row_id = format!("upgradestar_pack_{native_id}_5");
    let row = &tables["DT_ForkUpgradeStarDataTable"]["rows"][&row_id]["DataList"];
    for index in 0..row.as_array().unwrap().len() {
        let mut changed = tables.clone();
        changed.get_mut("DT_ForkUpgradeStarDataTable").unwrap()["rows"][&row_id]["DataList"]
            [index]["bIsPercent"] = json!(!row[index]["bIsPercent"].as_bool().unwrap());
        let before = serde_json::to_value(&actor).unwrap();
        assert!(
            project(&changed, &mut actor)
                .unwrap_err()
                .contains("unit hint")
        );
        assert_eq!(serde_json::to_value(&actor).unwrap(), before);
    }
    let mut changed = tables;
    changed.get_mut("DT_ForkUpgradeStarDataTable").unwrap()["rows"][&row_id]["DataList"]
        .as_array_mut()
        .unwrap()
        .push(json!({"NameID":"buff_BlastCandy_CD","bIsPercent":false}));
    let before = serde_json::to_value(&actor).unwrap();
    assert!(
        project(&changed, &mut actor)
            .unwrap_err()
            .contains("parameters or unit hint")
    );
    assert_eq!(serde_json::to_value(&actor).unwrap(), before);
}

macro_rules! ordered_projection_tests {
    ($($name:ident ($native_id:literal, $fractions:expr, $times:expr);)*) => {
        $(#[test]
        fn $name() {
            check_ordered_projection($native_id, &$fractions, &$times);
        })*
    };
}

ordered_projection_tests! {
    appliance_binds_exact_refinements_and_rejects_unknown_parameters_and_units(
        "fork_appliance", [("damage_bonus", 12, 1, 100)], []);
    prokaryon_binds_exact_refinements_and_rejects_unknown_parameters_and_units(
        "fork_Prokaryon", [("damage_bonus", 12, 1, 100)], []);
    paper_plane_binds_five_exact_refinements_and_rejects_extra_parameters(
        "fork_PaperPlane", [("damage_bonus", 16, 3, 80)], []);
    boxing_candy_binds_both_exact_refinement_curves_and_checks_units(
        "fork_BoxingCandy", [("damage_bonus", 22, 4, 100), ("low_hp_damage_bonus", 28, 6, 100)], []);
    gold_wool_binds_three_curves_and_rejects_changed_units(
        "fork_GoldWool", [("lakshana_bonus", 4, 1, 20), ("crit_damage_bonus", 4, 1, 10)],
        [("duration_us", 20_000_000)]);
    knight_candy_binds_exact_refinements_and_checks_both_units(
        "fork_KnightCandy", [("crit_damage_per_stack", 40, 8, 1000)], [("duration_us", 10_000_000)]);
    motor_candy_binds_both_native_curves_and_rejects_changed_units(
        "fork_MotorCandy", [("atk_per_stack", 5, 1, 100)], [("interval_us", 1_000_000)]);
    noros_binds_atk_duration_and_separate_cooldown_curves(
        "fork_nonos", [("atk_bonus", 12, 1, 100)],
        [("duration_us", 10_000_000), ("cooldown_us", 20_000_000)]);
}
