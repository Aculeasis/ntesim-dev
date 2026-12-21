use super::*;
use serde_json::Value;

fn difference(left: &Value, right: &Value, path: &str) -> Option<String> {
    if left == right {
        return None;
    }
    match (left, right) {
        (Value::Object(left), Value::Object(right)) => {
            for key in left.keys().chain(right.keys()) {
                if let Some(diff) = difference(
                    left.get(key).unwrap_or(&Value::Null),
                    right.get(key).unwrap_or(&Value::Null),
                    &format!("{path}.{key}"),
                ) {
                    return Some(diff);
                }
            }
        }
        (Value::Array(left), Value::Array(right)) => {
            for (index, (left, right)) in left.iter().zip(right).enumerate() {
                if let Some(diff) = difference(left, right, &format!("{path}[{index}]")) {
                    return Some(diff);
                }
            }
        }
        _ => {}
    }
    Some(path.to_owned())
}

// Wait partitioning is presentation, not a combat input. Keep the exact span
// and reindex every authored-command reference; never drop combat receipts.
fn compact_actions(
    actions: &[GameActionCommand],
) -> Result<(Vec<GameActionCommand>, Vec<usize>), String> {
    let mut compact: Vec<GameActionCommand> = Vec::new();
    let mut indices = Vec::with_capacity(actions.len());
    for command in actions {
        if let GameActionCommand::Wait {
            timestamp_us,
            duration_us,
        } = command
            && let Some(GameActionCommand::Wait {
                timestamp_us: previous_time,
                duration_us: previous_duration,
            }) = compact.last_mut()
            && previous_time.checked_add(*previous_duration) == Some(*timestamp_us)
        {
            *previous_duration = previous_duration
                .checked_add(*duration_us)
                .ok_or("Wait overflow.")?;
        } else {
            compact.push(command.clone());
        }
        indices.push(compact.len() - 1);
    }
    Ok((compact, indices))
}

fn remap_index(value: &mut Value, indices: &[usize]) -> Result<(), String> {
    if value.is_null() {
        return Ok(());
    }
    let index = value
        .as_u64()
        .and_then(|index| usize::try_from(index).ok())
        .and_then(|index| indices.get(index))
        .ok_or("Invalid command reference during flattened script verification.")?;
    *value = Value::from(*index);
    Ok(())
}

fn remap_references(value: &mut Value, indices: &[usize]) -> Result<(), String> {
    match value {
        Value::Object(fields) => {
            // PauseOwner generations identify casts by authored command index.
            // Other generation counters (buffs, Break, modes) are not indices.
            if fields.len() == 2
                && fields.contains_key("owner")
                && fields.contains_key("generation")
            {
                remap_index(
                    fields.get_mut("generation").expect("pause generation"),
                    indices,
                )?;
            }
            for (key, value) in fields {
                match key.as_str() {
                    "command_index"
                    | "cast_command_index"
                    | "interrupted_command_index"
                    | "after_action_index" => remap_index(value, indices)?,
                    "command_indices" => {
                        for index in value.as_array_mut().ok_or("Invalid command references.")? {
                            remap_index(index, indices)?;
                        }
                    }
                    _ => remap_references(value, indices)?,
                }
            }
        }
        Value::Array(values) => {
            for value in values {
                remap_references(value, indices)?;
            }
        }
        _ => {}
    }
    Ok(())
}

fn normalized(
    execution: &SourceScenarioReport,
    actions: &[GameActionCommand],
) -> Result<(Value, Value), String> {
    let (actions, indices) = compact_actions(actions)?;
    let mut request = serde_json::to_value(&execution.request).map_err(|e| e.to_string())?;
    let fields = request.as_object_mut().expect("request object");
    for key in [
        "source_replay_binding",
        "input_time_contexts",
        "source_exhausted",
        "source_halt",
    ] {
        fields.remove(key);
    }
    fields.insert(
        "actions".into(),
        serde_json::to_value(actions).map_err(|e| e.to_string())?,
    );
    for key in [
        "rotation_blocks",
        "action_metadata",
        "plunge_inputs",
        "hold_inputs",
        "branch_inputs",
        "linko_sync_inputs",
        "dash_directions",
        "aim_targets",
    ] {
        if let Some(Value::Object(map)) = fields.get_mut(key) {
            let mut remapped = serde_json::Map::new();
            for (key, value) in std::mem::take(map) {
                let mut index = Value::from(key.parse::<u64>().map_err(|e| e.to_string())?);
                remap_index(&mut index, &indices)?;
                if remapped.insert(index.to_string(), value).is_some() {
                    return Err(
                        "Overlapping command parameters during flattened script verification."
                            .into(),
                    );
                }
            }
            *map = remapped;
        }
    }
    if let Some(Value::Array(approaches)) = fields.get_mut("approach_inputs") {
        for index in approaches {
            remap_index(index, &indices)?;
        }
    }
    remap_references(&mut request, &indices)?;
    let mut report = serde_json::to_value(&execution.report).map_err(|e| e.to_string())?;
    let fields = report.as_object_mut().expect("report object");
    fields.remove("combat_setup_sha256");
    fields.remove("input_time");
    // A concrete script has different source locations.
    for value in [&mut request, &mut report] {
        if let Some(blocks) = value.get_mut("rotation_blocks") {
            match blocks {
                Value::Array(rows) => {
                    for row in rows {
                        row.as_object_mut().unwrap().remove("line");
                    }
                }
                Value::Object(rows) => {
                    for row in rows.values_mut() {
                        row.as_object_mut().unwrap().remove("line");
                    }
                }
                _ => {}
            }
        }
        value.as_object_mut().unwrap().remove("rotation_warnings");
    }
    remap_references(&mut report, &indices)?;
    Ok((request, report))
}

pub(super) fn verify(
    original: &SourceScenarioReport,
    rerun: &SourceScenarioReport,
) -> Result<(), String> {
    let (original_request, original_report) = normalized(original, &original.request.actions)?;
    // A selected press can be cut off during its delay. Its linear equivalent
    // needs a terminal wait, not a fictional action. No later command can refer
    // to this additional trailing Wait.
    let mut rerun_actions = rerun.request.actions.as_slice();
    if rerun
        .occurrences
        .last()
        .is_some_and(|occurrence| occurrence.kind == SourceOccurrenceKind::WaitUntil)
        && matches!(rerun_actions.last(), Some(GameActionCommand::Wait { .. }))
    {
        let without_tail = &rerun_actions[..rerun_actions.len() - 1];
        let (compact, _) = compact_actions(without_tail)?;
        if serde_json::to_value(compact).map_err(|e| e.to_string())? == original_request["actions"]
        {
            rerun_actions = without_tail;
        }
    }
    let (rerun_request, rerun_report) = normalized(rerun, rerun_actions)?;
    if let Some(path) = difference(&original_request, &rerun_request, "request") {
        return Err(format!("Flattened script verification mismatch at {path}."));
    }
    if let Some(path) = difference(&original_report, &rerun_report, "report") {
        return Err(format!("Flattened script verification mismatch at {path}."));
    }
    Ok(())
}
