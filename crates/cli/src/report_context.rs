//! Explicit current-content context, independent of external raw packages.
use ntesim_contracts::sha256;
use serde_json::{Value, json};

pub(crate) fn with_identity(input: &[u8], mut report: Value) -> Result<Value, String> {
    if !report.is_object() {
        return Err("compiled content report must be an object".into());
    }
    report["request_sha256"] = json!(sha256(input));
    report["engine_version"] = json!(ntesim_contracts::ENGINE_VERSION);
    report["engine_source_sha256"] = json!(ntesim_contracts::ENGINE_SOURCE_SHA256);
    Ok(report)
}
