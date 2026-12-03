use super::{MAX_JSON_BYTES, MAX_SOURCE_BYTES, read_bounded, read_bounded_utf8};
use crate::commands::definition::{CliCommand, completion};
use crate::reports::*;
use serde_json::Value;

pub(crate) fn dispatch_gameplay(cmd: &CliCommand<'_>) -> Result<Option<(Value, bool)>, String> {
    match cmd {
        CliCommand::BatchScript { source, request } => {
            let request = read_experiment(request)?;
            let report = ntesim_research::trials::source::batch(
                &read_bounded_utf8(source, MAX_SOURCE_BYTES)?,
                &request,
            )?;
            let complete = report.complete;
            Ok(Some((
                serde_json::to_value(report).map_err(|e| e.to_string())?,
                complete,
            )))
        }
        CliCommand::CompareScripts {
            baseline,
            candidate,
            request,
        } => {
            let request = read_experiment(request)?;
            let report = ntesim_research::trials::source::compare(
                &read_bounded_utf8(baseline, MAX_SOURCE_BYTES)?,
                &read_bounded_utf8(candidate, MAX_SOURCE_BYTES)?,
                &request,
            )?;
            let complete = report.complete;
            Ok(Some((
                serde_json::to_value(report).map_err(|e| e.to_string())?,
                complete,
            )))
        }
        CliCommand::RunScript {
            source,
            stop_after_inputs: None,
            resume: None,
            cancel_file: None,
        } => {
            let response = ntesim_content::simulation::run_source(
                &ntesim_content::dsl::compiler::SourceRequest {
                    source: read_bounded_utf8(source, MAX_SOURCE_BYTES)?,
                    limits: Default::default(),
                },
                &Default::default(),
            )?;
            completion(
                serde_json::to_value(response).map_err(|e| e.to_string())?,
                &[
                    "/execution/report/success",
                    "/execution/report/execution_completed",
                    "/execution/report/invariants_passed",
                ],
            )
            .map(Some)
        }
        CliCommand::RunCompiledScript { input } => {
            let artifact = serde_json::from_slice(&read_bounded(input, MAX_JSON_BYTES)?)
                .map_err(|e| format!("invalid source artifact: {e}"))?;
            let response =
                ntesim_content::simulation::run_compiled_source(&artifact, &Default::default())?;
            completion(
                serde_json::to_value(response).map_err(|e| e.to_string())?,
                &[
                    "/execution/report/success",
                    "/execution/report/execution_completed",
                    "/execution/report/invariants_passed",
                ],
            )
            .map(Some)
        }
        CliCommand::InspectScript { source } => {
            let response = ntesim_content::dsl::inspection::inspect_response(
                &ntesim_content::dsl::inspection::InspectionRequest {
                    source: read_bounded_utf8(source, MAX_SOURCE_BYTES)?,
                },
            );
            let valid = response.diagnostics.is_empty();
            Ok(Some((
                serde_json::to_value(response).map_err(|e| e.to_string())?,
                valid,
            )))
        }
        CliCommand::CompileScript {
            source,
            validate_only,
        } => {
            let source = read_bounded_utf8(source, MAX_SOURCE_BYTES)?;
            let response = ntesim_content::dsl::source::compile_response(
                &ntesim_content::dsl::compiler::SourceRequest {
                    source,
                    limits: Default::default(),
                },
            );
            let valid = response.diagnostics.is_empty();
            let value = if *validate_only {
                serde_json::to_value(response.diagnostics)
            } else {
                serde_json::to_value(response)
            }
            .map_err(|e| e.to_string())?;
            Ok(Some((value, valid)))
        }
        CliCommand::RunGameSuite { input } => completion(
            game_suite_report(&read_bounded(input, MAX_JSON_BYTES)?)?,
            &["/execution_completed"],
        )
        .map(Some),
        CliCommand::RunGame { input } => {
            let report = game_runner_report(&read_bounded(input, MAX_JSON_BYTES)?)?;
            let complete = report["success"] == true
                && report["execution_completed"] == true
                && report["invariants_passed"] == true;
            Ok(Some((report, complete)))
        }
        CliCommand::RunGameProgram { input } => {
            let report = game_program_report(&read_bounded(input, MAX_JSON_BYTES)?)?;
            let complete = report["success"] == true
                && report["execution_completed"] == true
                && report["invariants_passed"] == true;
            Ok(Some((report, complete)))
        }
        CliCommand::RunGameBuilt { input } => {
            let report = game_build_report(&read_bounded(input, MAX_JSON_BYTES)?)?;
            let complete = report["execution"]["success"] == true
                && report["execution"]["execution_completed"] == true
                && report["execution"]["invariants_passed"] == true;
            Ok(Some((report, complete)))
        }
        CliCommand::BatchGame { input, batch } => {
            let report = game_batch_report(
                &read_bounded(input, MAX_JSON_BYTES)?,
                &read_bounded(batch, MAX_JSON_BYTES)?,
            )?;
            let complete = report["complete"] == true;
            Ok(Some((report, complete)))
        }
        CliCommand::BatchGameBuilt { input, batch } => {
            let report = game_built_batch_report(
                &read_bounded(input, MAX_JSON_BYTES)?,
                &read_bounded(batch, MAX_JSON_BYTES)?,
            )?;
            let complete = report["complete"] == true;
            Ok(Some((report, complete)))
        }
        _ => Ok(None),
    }
}

fn read_experiment(path: &str) -> Result<ntesim_research::trials::source::Request, String> {
    serde_json::from_slice(&read_bounded(path, 1024 * 1024)?).map_err(|e| e.to_string())
}
