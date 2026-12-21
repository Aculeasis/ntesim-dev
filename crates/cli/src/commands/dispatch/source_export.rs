use super::{MAX_JSON_BYTES, MAX_SOURCE_BYTES, read_bounded, read_bounded_utf8};
use crate::commands::definition::CliCommand;
use ntesim_content::simulation::export::SourceReportExport;
use ntesim_contracts::sha256;
use serde_json::{Value, json};
use std::{
    collections::BTreeMap,
    fs::{self, OpenOptions},
    io::Write,
    path::Path,
};

fn write_bundle(output: &str, export: &SourceReportExport) -> Result<Value, String> {
    let report = export.report_json()?.into_bytes();
    let mut files = export
        .csv_tables()?
        .into_iter()
        .map(|(name, text)| (name, text.into_bytes()))
        .collect::<BTreeMap<_, _>>();
    files.insert("report.json", report);
    let hashes = files
        .iter()
        .map(|(name, bytes)| (*name, sha256(bytes)))
        .collect::<BTreeMap<_, _>>();
    let manifest = json!({"schema_version":1,"source_sha256":export.source_sha256,
        "input_sha256":export.input_sha256,
        "request_sha256":export.request_sha256,"engine_source_sha256":export.engine_source_sha256,
        "success":export.execution.report.success,"execution_completed":export.execution.report.execution_completed,
        "quality":export.execution.report.quality,
        "damage":export.damage.total,"files":hashes});
    let manifest_bytes = serde_json::to_vec_pretty(&manifest).map_err(|e| e.to_string())?;
    // Refuse existing directories/files. Generate and bound the full artifact
    // before touching the destination; writing a report never overwrites work.
    let output = Path::new(output);
    fs::create_dir(output).map_err(|e| format!("{}: {e}", output.display()))?;
    for (name, data) in files
        .into_iter()
        .chain(std::iter::once(("manifest.json", manifest_bytes)))
    {
        let path = output.join(name);
        OpenOptions::new()
            .write(true)
            .create_new(true)
            .open(&path)
            .and_then(|mut file| file.write_all(&data))
            .map_err(|e| format!("{}: {e}", path.display()))?;
    }
    Ok(manifest)
}

pub(super) fn dispatch(command: &CliCommand) -> Result<Option<(Value, bool)>, String> {
    match command {
        CliCommand::FlattenScript {
            source,
            output,
            compact,
            round_start,
            seed,
            no_timing_comments,
        } => {
            if let Some(output) = output
                && Path::new(output)
                    .try_exists()
                    .map_err(|e| format!("{output}: {e}"))?
            {
                return Err(format!("{output}: destination already exists"));
            }
            let source = read_bounded_utf8(source, MAX_SOURCE_BYTES)?;
            let program = ntesim_content::simulation::PreparedSourceScenario::new(
                &source,
                Default::default(),
                &Default::default(),
            )
            .map_err(|diagnostics| format!("Invalid source: {diagnostics:?}"))?;
            let seed = seed
                .as_ref()
                .map(|seed| {
                    seed.parse::<u64>()
                        .ok()
                        .filter(|seed| *seed <= ntesim_contracts::MAX_SAFE_INTEGER)
                        .ok_or_else(|| "Seed must be a nonnegative safe integer.".to_string())
                })
                .transpose()?
                .unwrap_or_else(|| program.seed());
            let flattened = program.flatten(seed, !no_timing_comments)?;
            let complete =
                flattened.verification.success && flattened.verification.execution_completed;
            let report = if *compact {
                Value::String(flattened.compact(round_start.as_deref())?)
            } else {
                serde_json::to_value(flattened.verification).map_err(|e| e.to_string())?
            };
            if let Some(output) = output {
                OpenOptions::new()
                    .write(true)
                    .create_new(true)
                    .open(output)
                    .and_then(|mut file| file.write_all(flattened.source.as_bytes()))
                    .map_err(|e| format!("{output}: {e}"))?;
            }
            Ok(Some((report, complete)))
        }
        CliCommand::ExportScript { source, output } => {
            let source = read_bounded_utf8(source, MAX_SOURCE_BYTES)?;
            let response = ntesim_content::simulation::run_source(
                &ntesim_content::dsl::compiler::SourceRequest {
                    source,
                    limits: Default::default(),
                },
                &Default::default(),
            )?;
            let Some(execution) = response.execution else {
                return Ok(Some((json!({"diagnostics":response.diagnostics}), false)));
            };
            let complete = execution.report.success
                && execution.report.execution_completed
                && execution.report.invariants_passed;
            let export =
                SourceReportExport::new(execution, Default::default(), Default::default())?;
            Ok(Some((write_bundle(output, &export)?, complete)))
        }
        CliCommand::ReplayScript { input } => {
            let export: SourceReportExport =
                serde_json::from_slice(&read_bounded(input, MAX_JSON_BYTES)?)
                    .map_err(|e| format!("invalid source report export: {e}"))?;
            Ok(Some((
                serde_json::to_value(export.replay_verification()?).map_err(|e| e.to_string())?,
                true,
            )))
        }
        _ => Ok(None),
    }
}
