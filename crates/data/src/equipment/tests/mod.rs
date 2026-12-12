use super::*;
use serde_json::{Value, json};
use std::collections::BTreeMap;

pub(crate) fn sample_build() -> Request {
    serde_json::from_slice(include_bytes!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../examples/build-stats.json"
    )))
    .unwrap()
}

mod validation_cases;

mod authored_stats;

mod support;
pub(crate) use support::group_tables;
mod equipment_cases;
