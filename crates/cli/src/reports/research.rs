use crate::report_context::with_identity;
use ntesim_contracts::sha256;
use ntesim_data::character::released_inventory;
use serde_json::{Value, json};
use std::{fs, path::Path};

pub(crate) fn composition_enumeration_report(csv_path: Option<&Path>) -> Result<Value, String> {
    let coverage = released_inventory();
    let csv_content = crate::report_context::variants(csv_path)?;
    let report = ntesim_research::composition::enumerate_compositions(&coverage, &csv_content)?;
    let mut value = serde_json::to_value(&report).map_err(|e| e.to_string())?;
    value["input_hashes"] = json!({"variants.csv":sha256(csv_content.as_bytes())});
    Ok(value)
}

pub(crate) fn verify_tabular_report(fixture_path: Option<&Path>) -> Result<Value, String> {
    let (fixture_bytes, custom_cases) = match fixture_path {
        Some(p) => {
            let bytes = fs::read(p).map_err(|e| format!("{}: {e}", p.display()))?;
            if bytes.len() > 1024 * 1024 {
                return Err("tabular fixture exceeds 1 MiB".into());
            }
            let cases: Vec<ntesim_research::tabular_verification::TabularTestCase> =
                serde_json::from_slice(&bytes).map_err(|e| e.to_string())?;
            (bytes, Some(cases))
        }
        None => (b"default-tabular-battery".to_vec(), None),
    };
    let report =
        ntesim_research::tabular_verification::run_tabular_verification(custom_cases.as_deref())?;
    with_identity(
        &fixture_bytes,
        serde_json::to_value(&report).map_err(|e| e.to_string())?,
    )
}
