//! Composition inventories over explicit variant datasets, without inferred builds.
use serde::{Deserialize, Serialize};
use serde_json::Value;

mod csv;
pub use csv::{PublishedVariant, parse_published_variants_csv};
pub mod composition;

pub(crate) fn released_character_ids(
    coverage: &Value,
) -> Result<impl Iterator<Item = Option<&str>>, String> {
    Ok(coverage["entities"]
        .as_array()
        .ok_or("coverage entities missing")?
        .iter()
        .filter(|entity| entity["kind"] == "character" && entity["availability"] == "released")
        .map(|entity| entity["id"].as_str()))
}
