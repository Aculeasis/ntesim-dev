use super::*;

pub(crate) fn blossom_pistils(report: &GameScenarioReport) -> Vec<&GameHitReceipt> {
    report
        .hit_receipts
        .iter()
        .filter(|hit| {
            report.hit_metadata(hit).unwrap().packet.damage_effect_id == "ntesim.reaction.blossom"
        })
        .collect()
}

pub(crate) fn json_hit_at(report: &serde_json::Value, index: usize) -> &serde_json::Value {
    hit_metadata(report, &report["hit_receipts"][index])
}

#[derive(Debug)]
pub(crate) struct JsonHit<'a> {
    receipt: &'a serde_json::Value,
    metadata: &'a serde_json::Value,
}

impl std::ops::Index<&str> for JsonHit<'_> {
    type Output = serde_json::Value;

    fn index(&self, key: &str) -> &Self::Output {
        match key {
            "ability_id" => &self.metadata["action"][key],
            "damage_effect_id" => &self.metadata["packet"][key],
            _ => &self.receipt[key],
        }
    }
}

impl std::ops::Deref for JsonHit<'_> {
    type Target = serde_json::Value;

    fn deref(&self) -> &Self::Target {
        self.receipt
    }
}

pub(crate) fn json_hits(report: &serde_json::Value) -> Vec<JsonHit<'_>> {
    report["hit_receipts"]
        .as_array()
        .unwrap()
        .iter()
        .map(|receipt| JsonHit {
            receipt,
            metadata: hit_metadata(report, receipt),
        })
        .collect()
}

/// Preserve independently authored fractional formula oracles after changing
/// primary statistics. The extra raw sum exists only in tests; also reconcile
/// the public integer total against the settled receipt ledger.
pub(crate) fn formula_damage_total<T: serde::Serialize>(report: &T) -> ExactFraction {
    let report = serde_json::to_value(report).unwrap();
    let mut raw = ExactFraction::new(0, 1).unwrap();
    let mut settled = 0_u128;
    for hit in report["hit_receipts"].as_array().unwrap() {
        raw = raw
            .add(serde_json::from_value(hit["damage"].clone()).unwrap())
            .unwrap();
        settled = settled
            .checked_add(u128::from(hit["rounded_damage"].as_u64().unwrap()))
            .unwrap();
    }
    assert_eq!(
        report["total_damage_exact"],
        serde_json::json!(ExactFraction::new(settled, 1).unwrap())
    );
    assert_eq!(
        report["total_damage_dealt"].as_f64().unwrap(),
        settled as f64
    );
    raw
}

pub(crate) fn hit_metadata<'a>(
    report: &'a serde_json::Value,
    hit: &serde_json::Value,
) -> &'a serde_json::Value {
    let id = hit["metadata_id"]
        .as_u64()
        .expect("hit_receipt metadata_id") as usize;
    &report["metadata_catalog"][id]
}

pub(crate) fn action_metadata<'a>(
    report: &'a serde_json::Value,
    entry: &'a serde_json::Value,
) -> &'a serde_json::Value {
    let id = entry["metadata_id"]
        .as_u64()
        .expect("action_metadata_ledger metadata_id") as usize;
    &report["metadata_catalog"][id]
}

pub(crate) fn final_buffs(report: &serde_json::Value) -> Vec<serde_json::Value> {
    let catalog = report["buff_catalog"].as_array();
    report["final_buff_state"]["instances"]
        .as_array()
        .expect("report final_buff_state.instances")
        .iter()
        .map(|entry| {
            let def_id = entry["buff_def_id"].as_u64().expect("buff_def_id") as usize;
            let mut merged = catalog
                .and_then(|entries| entries.get(def_id))
                .and_then(|value| value.as_object())
                .expect("buff_catalog entry")
                .clone();
            if let Some(obj) = entry.as_object() {
                for (key, value) in obj {
                    merged.insert(key.clone(), value.clone());
                }
            }
            serde_json::Value::Object(merged)
        })
        .collect()
}
/// Independent interval union for World-time gear-window arithmetic. Receipts
/// stay on A; this deliberately does not call the production clock converter.
pub(in crate::simulation::tests) fn world_time_at(report: &serde_json::Value, time_us: u64) -> u64 {
    let mut spans: Vec<_> = report["timer_pauses"]
        .as_array()
        .unwrap()
        .iter()
        .map(|p| {
            (
                p["start_absolute_us"].as_u64().unwrap().min(time_us),
                p["end_absolute_us"].as_u64().unwrap().min(time_us),
            )
        })
        .collect();
    spans.sort_unstable();
    let (mut end, mut paused) = (0, 0);
    for (start, stop) in spans {
        paused += stop.saturating_sub(start.max(end));
        end = end.max(stop);
    }
    time_us - paused
}
