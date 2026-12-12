use crate::report_context::with_identity;
use ntesim_contracts::sha256;
use ntesim_data::character::released_inventory;
use ntesim_data::stat_projection::frozen_tables;
use serde_json::{Value, json};
use std::path::Path;

pub(crate) fn published_variants_report(csv_content: &str) -> Result<Value, String> {
    let limits = ntesim_core::execution::ExecutionLimits::default();
    let batch_report = ntesim_research::published_teams::run_published_batch(csv_content, &limits)?;
    with_identity(
        csv_content.as_bytes(),
        serde_json::to_value(batch_report).map_err(|e| e.to_string())?,
    )
}

pub(crate) fn published_built_variants_report(
    csv_path: Option<&Path>,
    input: &[u8],
) -> Result<Value, String> {
    if input.len() > 4 * 1024 * 1024 {
        return Err("built variants request exceeds 4 MiB".into());
    }
    let request: ntesim_research::built_variants::Request =
        serde_json::from_slice(input).map_err(|e| e.to_string())?;
    let default_csv = crate::report_context::variants(csv_path)?;

    let limits = ntesim_core::execution::ExecutionLimits::default();
    with_identity(
        input,
        ntesim_research::built_variants::run(
            frozen_tables(),
            &released_inventory(),
            &default_csv,
            &request,
            &limits,
        )?,
    )
}

pub(crate) fn published_profile_audit_report(input: &[u8]) -> Result<Value, String> {
    let csv = std::str::from_utf8(input).map_err(|e| e.to_string())?;
    with_identity(
        input,
        ntesim_research::profile_audit::audit(frozen_tables(), &released_inventory(), csv)?,
    )
}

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

pub(crate) fn published_search_report(csv_content: &str) -> Result<Value, String> {
    let limits = ntesim_core::execution::ExecutionLimits::default();
    let search_report = ntesim_research::build_search::run_published_search(csv_content, &limits)?;
    with_identity(
        csv_content.as_bytes(),
        serde_json::to_value(search_report).map_err(|e| e.to_string())?,
    )
}
