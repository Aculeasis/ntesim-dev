use crate::report_context::with_identity;
use ntesim_contracts::sha256;
use ntesim_data::character::released_inventory;
use ntesim_data::stat_projection::frozen_tables;
use serde_json::{Value, json};

pub(crate) fn published_gear_report(input: &[u8]) -> Result<Value, String> {
    if input.len() > 1024 * 1024 {
        return Err("recommended gear CSV exceeds 1 MiB".into());
    }
    let csv = std::str::from_utf8(input).map_err(|e| e.to_string())?;
    let mut report = with_identity(
        input,
        ntesim_data::recommended_gear::bind(frozen_tables(), &released_inventory(), csv)?,
    )?;
    report["recommendation_source"] =
        json!({"path":"presets/research/recommended-gear.csv", "sha256":sha256(input)});
    Ok(report)
}
