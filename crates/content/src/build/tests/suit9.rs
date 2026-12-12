use crate::build::studio_projection::{BaseOverrides, Request as StudioRequest};
use crate::simulation::ExactFraction;
use serde_json::Value;
use std::collections::BTreeMap;

pub(super) fn scalar(receipt: &Value) -> ExactFraction {
    ExactFraction::new(
        receipt["numerator"]
            .as_str()
            .expect("receipt numerator")
            .parse()
            .expect("numerator parses"),
        receipt["denominator"]
            .as_str()
            .expect("receipt denominator")
            .parse()
            .expect("denominator parses"),
    )
    .expect("valid fraction")
}

pub(super) fn has_set_evidence(report: &Value, row: &str) -> bool {
    report["evidence"]
        .as_array()
        .expect("evidence is an array")
        .iter()
        .any(|entry| {
            entry["source_id"] == ntesim_data::set_modifiers::SOURCE_ID && entry["row"] == row
        })
}

pub(super) fn studio_request() -> StudioRequest {
    StudioRequest {
        slot: 0,
        content_id: "ntesim-current".into(),
        character_id: "character:1003".into(),
        level: 80,
        awakening: ntesim_data::AwakeningSelection::prefix(0),
        max_level: Some(80),
        weapon_id: None,
        weapon_level: None,
        weapon_max_level: None,
        weapon_fons: None,
        refinement: 1,
        set_id: None,
        set_count: 0,
        base_overrides: BaseOverrides::default(),
        additive_stats: BTreeMap::new(),
    }
}
