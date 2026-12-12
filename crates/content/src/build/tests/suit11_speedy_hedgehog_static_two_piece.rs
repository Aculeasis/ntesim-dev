use crate::formula::Ratio;
use serde_json::json;

const SET_ID: &str = "set:Suit11";
const TWO_PIECE_PACK: &str = "GetEfficiency_2";
const FOUR_PIECE_BUFF_CLASS: &str = "Buff_Equipment_GetEfficiency2_4";

fn studio_request(set_count: u32) -> crate::build::studio_projection::Request {
    crate::build::studio_projection::Request {
        base_overrides: Default::default(),
        ..super::studio_request(SET_ID, set_count)
    }
}

#[test]
fn two_piece_static_pack_projects_exact_charge_efficiency() {
    let tables = ntesim_data::stat_projection::frozen_tables();
    let compile = |set_count: u32| {
        ntesim_data::stat_projection::compile(tables, &super::native_request(SET_ID, set_count))
            .unwrap()["attributes"]["ChargeGetEfficiencyBase"]
            .clone()
    };
    let below = compile(1);
    assert_eq!(below["numerator"], "1");
    assert_eq!(below["denominator"], "1");
    let at_threshold = compile(2);
    assert_eq!(at_threshold["numerator"], "28");
    assert_eq!(at_threshold["denominator"], "25");
}

#[test]
fn studio_two_piece_binds_charge_efficiency_with_native_evidence() {
    let tables = ntesim_data::stat_projection::frozen_tables();
    for set_count in 0..=4u32 {
        let report =
            crate::build::studio_projection::project(tables, &studio_request(set_count)).unwrap();
        let expected = if set_count >= 2 {
            Ratio {
                numerator: 28,
                denominator: 25,
            }
        } else {
            Ratio::one()
        };
        assert_eq!(
            report.charge_efficiency, expected,
            "charge efficiency at set_count {set_count}"
        );
        assert!(
            !report
                .unmodeled_attributes
                .contains_key("ChargeGetEfficiencyBase")
        );
        let evidence_hit = report.evidence.as_array().unwrap().iter().any(|entry| {
            entry["source_id"] == ntesim_data::set_modifiers::SOURCE_ID
                && entry["row"] == TWO_PIECE_PACK
        });
        assert_eq!(evidence_hit, set_count >= 2);
    }
}

#[test]
fn frozen_suit11_rows_bind_static_two_piece_and_unresolved_four_piece() {
    let row = &ntesim_data::set_definitions::transport()["rows"]["Suit11"];
    assert_eq!(row["SuitTitle"]["LocalizedString"], "Speedy Hedgehog");
    let effects = row["SuitStructList"].as_array().unwrap();
    assert_eq!(effects.len(), 2);
    assert_eq!(effects[0]["SuitCondition"], 2);
    assert_eq!(effects[0]["SuitModifyPackID"], TWO_PIECE_PACK);
    assert!(effects[0]["SuitBuff"].is_null());
    let two_piece_description = effects[0]["SuitBuffDescription"]["LocalizedString"]
        .as_str()
        .unwrap();
    assert!(two_piece_description.contains("Charge Efficiency +12%"));
    assert_eq!(effects[1]["SuitCondition"], 4);
    assert_eq!(effects[1]["SuitModifyPackID"], "None");
    let buff = effects[1]["SuitBuff"]["ObjectPath"].as_str().unwrap();
    assert!(buff.contains(FOUR_PIECE_BUFF_CLASS));
    let description = effects[1]["SuitBuffDescription"]["LocalizedString"]
        .as_str()
        .unwrap();
    assert!(description.contains("Increases all allies' ATK by 15%"));
    let pack = &ntesim_data::set_modifiers::transport()["rows"][TWO_PIECE_PACK];
    assert!(pack["ConditionArray"].as_array().unwrap().is_empty());
    let modifiers = pack["ModifyData"].as_array().unwrap();
    assert_eq!(modifiers.len(), 1);
    assert_eq!(
        modifiers[0]["ModifierOp"],
        "EModifyModOp::MODIFY_MODOP_ADDITIVE"
    );
    assert_eq!(modifiers[0]["PropName"], "ChargeGetEfficiencyBase");
    assert_eq!(modifiers[0]["PropValue"], json!(0.12));
}

#[test]
fn native_build_applies_static_charge_efficiency_two_piece() {
    let tables = ntesim_data::skill_levels::frozen::overlay_tables();
    let report = super::assert_two_piece_pack(
        &tables,
        SET_ID,
        TWO_PIECE_PACK,
        "ChargeGetEfficiencyBase",
        super::make_receipt("3", "25"),
    );
    // The 3/25 contribution adds to a native base of one.
    assert_eq!(
        report["known_attributes"]["ChargeGetEfficiencyBase"]["receipt"],
        super::make_receipt("28", "25")
    );
}

#[test]
fn native_build_marks_four_piece_unresolved_with_threshold() {
    super::assert_dynamic_four_piece(
        SET_ID,
        FOUR_PIECE_BUFF_CLASS,
        "Increases all allies' ATK by 15%",
    );
}

#[test]
fn charge_efficiency_two_piece_stacks_additively_with_studio_addition() {
    let tables = ntesim_data::stat_projection::frozen_tables();
    let mut request = studio_request(2);
    request.additive_stats.insert(
        "charge_efficiency".into(),
        Ratio {
            numerator: 1,
            denominator: 10,
        },
    );
    let report = crate::build::studio_projection::project(tables, &request).unwrap();
    assert_eq!(
        report.charge_efficiency,
        Ratio {
            numerator: 61,
            denominator: 50,
        }
    );
    assert_ne!(
        report.charge_efficiency,
        Ratio {
            numerator: 154,
            denominator: 125,
        }
    );
}

#[test]
fn invalid_studio_configurations_reject() {
    super::assert_invalid_studio_sets(studio_request);
}
