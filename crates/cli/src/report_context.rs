//! Explicit current-content context, independent of external raw packages.
use ntesim_contracts::sha256;
use serde_json::{Value, json};
use std::{fs, path::Path};

pub(crate) fn with_identity(input: &[u8], mut report: Value) -> Result<Value, String> {
    if !report.is_object() {
        return Err("compiled content report must be an object".into());
    }
    report["request_sha256"] = json!(sha256(input));
    report["engine_version"] = json!(ntesim_contracts::ENGINE_VERSION);
    report["engine_source_sha256"] = json!(ntesim_contracts::ENGINE_SOURCE_SHA256);
    Ok(report)
}

pub(crate) fn variants(path: Option<&Path>) -> Result<String, String> {
    match path {
        Some(path) => fs::read_to_string(path).map_err(|e| format!("{}: {e}", path.display())),
        None => Ok(ntesim_data::research_inputs::VARIANTS_CSV.to_owned()),
    }
}

pub(crate) fn conditions(path: Option<&Path>) -> Result<String, String> {
    match path {
        Some(path) => fs::read_to_string(path).map_err(|e| format!("{}: {e}", path.display())),
        None => Ok(ntesim_data::research_inputs::CONDITIONS_JSON.to_owned()),
    }
}
