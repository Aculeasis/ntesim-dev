pub(crate) mod gameplay;
pub(crate) mod research;
mod source_control;
mod source_export;
mod source_search;
pub(crate) mod stats;
pub(crate) mod synthetic;

use serde_json::Value;
use std::{fs::File, io::Read};

pub(super) const MAX_SOURCE_BYTES: u64 = 4 * 1024 * 1024;
pub(super) const MAX_JSON_BYTES: u64 = 64 * 1024 * 1024;

pub(super) fn read_bounded(path: &str, limit: u64) -> Result<Vec<u8>, String> {
    let mut bytes = Vec::new();
    File::open(path)
        .map_err(|e| format!("{path}: {e}"))?
        .take(limit + 1)
        .read_to_end(&mut bytes)
        .map_err(|e| e.to_string())?;
    if bytes.len() as u64 > limit {
        return Err(format!("{path} exceeds its input size limit"));
    }
    Ok(bytes)
}

pub(super) fn read_bounded_utf8(path: &str, limit: u64) -> Result<String, String> {
    String::from_utf8(read_bounded(path, limit)?).map_err(|e| e.to_string())
}

pub(crate) fn execute(matches: &clap::ArgMatches) -> Result<(Value, bool), String> {
    let command = crate::commands::parse::parse_command(matches)?;
    if let Some(result) = source_control::dispatch(&command)? {
        return Ok(result);
    }
    if let Some(result) = source_export::dispatch(&command)? {
        return Ok(result);
    }
    if let Some(result) = source_search::dispatch(&command)? {
        return Ok(result);
    }
    if let Some(res) = synthetic::dispatch_synthetic(&command)? {
        return Ok(res);
    }
    if let Some(res) = stats::dispatch_package_and_stats(&command)? {
        return Ok(res);
    }
    if let Some(res) = gameplay::dispatch_gameplay(&command)? {
        return Ok(res);
    }
    if let Some(res) = research::dispatch_research(&command)? {
        return Ok(res);
    }
    Err(format!(
        "no handler for command: {}",
        matches.subcommand_name().unwrap_or_default()
    ))
}
