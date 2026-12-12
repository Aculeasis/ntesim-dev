use crate::report_context::constant_report;
use serde_json::Value;

pub(crate) fn combat_report(input: &[u8]) -> Result<Value, String> {
    let request: ntesim_core::combat::Request =
        serde_json::from_slice(input).map_err(|e| e.to_string())?;
    constant_report(input, &ntesim_data::team::TABLES, |_tables, _coverage| {
        ntesim_core::combat::evaluate_request(&request)
    })
}

pub(crate) fn lifecycle_report(input: &[u8]) -> Result<Value, String> {
    let request: ntesim_core::lifecycle::LifecycleScenarioRequest =
        serde_json::from_slice(input).map_err(|e| e.to_string())?;
    constant_report(input, &ntesim_data::team::TABLES, |_tables, _coverage| {
        ntesim_core::lifecycle::evaluate_lifecycle_scenario(&request)
    })
}

pub(crate) fn dispatch_report(input: &[u8]) -> Result<Value, String> {
    let request: ntesim_core::dispatch::DispatchScenarioRequest =
        serde_json::from_slice(input).map_err(|e| e.to_string())?;
    constant_report(input, &ntesim_data::team::TABLES, |_tables, _coverage| {
        ntesim_core::dispatch::evaluate_dispatch_scenario(&request)
    })
}

pub(crate) fn timing_report(input: &[u8]) -> Result<Value, String> {
    let request: ntesim_research::timing_verification::TimingScenarioRequest =
        serde_json::from_slice(input).map_err(|e| e.to_string())?;
    constant_report(input, &ntesim_data::team::TABLES, |_tables, _coverage| {
        ntesim_research::timing_verification::evaluate_timing_scenario(&request)
    })
}

pub(crate) fn reaction_report(input: &[u8]) -> Result<Value, String> {
    let request: ntesim_core::reaction::ReactionScenarioRequest =
        serde_json::from_slice(input).map_err(|e| e.to_string())?;
    constant_report(input, &ntesim_data::team::TABLES, |_tables, _coverage| {
        ntesim_core::reaction::evaluate_reaction_scenario(&request)
    })
}

pub(crate) fn execution_report(input: &[u8]) -> Result<Value, String> {
    let request: ntesim_core::execution::ExecutionScenarioRequest =
        serde_json::from_slice(input).map_err(|e| e.to_string())?;
    constant_report(input, &ntesim_data::team::TABLES, |_tables, _coverage| {
        ntesim_core::execution::evaluate_execution_scenario(&request)
    })
}

pub(crate) fn game_runner_report(input: &[u8]) -> Result<Value, String> {
    let request: ntesim_content::simulation::GameScenarioRequest =
        serde_json::from_slice(input).map_err(|e| e.to_string())?;
    constant_report(input, &ntesim_data::team::TABLES, |_tables, _coverage| {
        let limits = ntesim_core::execution::ExecutionLimits::default();
        ntesim_content::simulation::run_game_scenario(&request, &limits)
    })
}

pub(crate) fn game_program_report(input: &[u8]) -> Result<Value, String> {
    let program: ntesim_content::simulation::GameScenarioProgramRequest =
        serde_json::from_slice(input).map_err(|e| e.to_string())?;
    constant_report(input, &ntesim_data::team::TABLES, |_tables, _coverage| {
        let limits = ntesim_core::execution::ExecutionLimits::default();
        let report = ntesim_content::simulation::run_game_program_report(&program, &limits)?;
        serde_json::to_value(report).map_err(|e| e.to_string())
    })
}

fn parse_game_build_request(input: &[u8]) -> Result<ntesim_content::build::Request, String> {
    if input.len() > 4 * 1024 * 1024 {
        return Err("built scenario input exceeds 4 MiB".into());
    }
    serde_json::from_slice(input).map_err(|e| e.to_string())
}

pub(crate) fn game_build_report(input: &[u8]) -> Result<Value, String> {
    let request = parse_game_build_request(input)?;
    constant_report(input, &[], |tables, coverage| {
        ntesim_content::build::run(
            tables,
            coverage,
            &request,
            &ntesim_core::execution::ExecutionLimits::default(),
        )
    })
}

pub(crate) fn game_built_batch_report(input: &[u8], batch: &[u8]) -> Result<Value, String> {
    let request = parse_game_build_request(input)?;
    if batch.len() > 1024 * 1024 {
        return Err("built batch request exceeds 1 MiB".into());
    }
    constant_report(input, &[], |tables, coverage| {
        let compiled = ntesim_content::build::compile(
            tables,
            coverage,
            &request,
            &ntesim_core::execution::ExecutionLimits::default(),
        )?;
        ntesim_research::game_batch::run_built(compiled, input, batch)
    })
}

pub(crate) fn game_batch_report(scenario: &[u8], request: &[u8]) -> Result<Value, String> {
    constant_report(
        scenario,
        &ntesim_data::team::TABLES,
        |_tables, _coverage| {
            serde_json::to_value(ntesim_research::game_batch::run(scenario, request)?)
                .map_err(|e| e.to_string())
        },
    )
}
