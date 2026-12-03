//! A Worker owns one prepared live source run; Rust owns trial admission/summary.
use ntesim_content::{
    dsl::{compiler::SourceRequest, source::CompiledSourceProgram},
    simulation::{
        GameScenarioReport, GameScenarioRequest, PreparedSourceScenario, SourceScenarioReport,
        SourceTrialOutcome,
    },
};
use ntesim_research::trials::studio::{
    Aggregate, Collector, Observation, Sample, observe, observe_batch,
};
use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::cell::RefCell;

struct Session {
    program: std::rc::Rc<PreparedSourceScenario>,
    collector: Collector,
    total: u64,
    failed: bool,
}

// Compact observations move directly into the collector or a chunk response.
#[allow(clippy::large_enum_variant)]
enum ObservedTrial {
    Sample(Box<SourceScenarioReport>),
    Batch(Observation),
    Failed(Box<SourceScenarioReport>),
}

fn execute_trial(program: &PreparedSourceScenario, offset: u64) -> Result<ObservedTrial, String> {
    let seed = program.seed().checked_add(offset).ok_or("seed overflow")?;
    if offset == 0 {
        let execution = Box::new(program.run_sample(seed)?);
        return Ok(if ntesim_research::trials::source::completed(&execution) {
            ObservedTrial::Sample(execution)
        } else {
            ObservedTrial::Failed(execution)
        });
    }
    match program.run_batch(seed)? {
        SourceTrialOutcome::Completed(trial) => Ok(ObservedTrial::Batch(observe_batch(trial))),
        SourceTrialOutcome::Failed(execution) => Ok(ObservedTrial::Failed(execution)),
    }
}

thread_local! {
    static SESSION: RefCell<Option<Session>> = const { RefCell::new(None) };
    static CACHED_SOURCE_SCENARIO: RefCell<Option<PreparedSourceCache>> = const { RefCell::new(None) };
}

struct PreparedSourceCache {
    key: Option<String>,
    identity: Vec<u8>,
    program: std::rc::Rc<PreparedSourceScenario>,
}

pub(super) fn compile_source(request: &SourceRequest) -> Result<Value, String> {
    let warm = CACHED_SOURCE_SCENARIO.with(|cell| {
        cell.borrow()
            .as_ref()
            .filter(|entry| entry.program.matches_source(request))
            .map(|entry| std::rc::Rc::clone(&entry.program))
    });
    if let Some(program) = warm {
        return serde_json::to_value(program.compile_response()).map_err(|error| error.to_string());
    }
    let (response, program) = ntesim_content::dsl::source::prepare_response(request);
    if let (Some(artifact), Some(program)) = (&response.compiled, program) {
        let identity = serde_json::to_vec(artifact).map_err(|error| error.to_string())?;
        CACHED_SOURCE_SCENARIO.with(|cell| {
            *cell.borrow_mut() = Some(PreparedSourceCache {
                key: None,
                identity,
                program: std::rc::Rc::new(program),
            });
        });
    }
    serde_json::to_value(response).map_err(|error| error.to_string())
}

fn get_or_prepare_source_scenario(
    compiled: Option<&CompiledSourceProgram>,
    program_key: Option<&str>,
) -> Result<std::rc::Rc<PreparedSourceScenario>, String> {
    if let Some(artifact) = compiled {
        if artifact.schema_version != 1
            || artifact.engine_version != ntesim_contracts::ENGINE_VERSION
            || artifact.engine_source_sha256 != ntesim_contracts::ENGINE_SOURCE_SHA256
        {
            return Err("Compiled source engine/schema identity mismatch.".into());
        }
        // Canonical typed encoding includes source limits, request, engine and
        // trial range. An edited/tampered artifact must pass the import path.
        let identity = serde_json::to_vec(artifact).map_err(|error| error.to_string())?;
        return CACHED_SOURCE_SCENARIO.with(|cell| {
            let mut cache = cell.borrow_mut();
            if let Some(entry) = cache.as_mut()
                && entry.identity == identity
            {
                if let Some(key) = program_key.filter(|k| !k.is_empty()) {
                    entry.key = Some(key.to_string());
                }
                return Ok(std::rc::Rc::clone(&entry.program));
            }
            let program = std::rc::Rc::new(PreparedSourceScenario::from_export(
                artifact,
                &Default::default(),
            )?);
            *cache = Some(PreparedSourceCache {
                key: program_key.filter(|k| !k.is_empty()).map(str::to_string),
                identity,
                program: std::rc::Rc::clone(&program),
            });
            Ok(program)
        });
    }

    let key = program_key
        .filter(|k| !k.is_empty())
        .ok_or("missing compiled source program or program_key")?;
    CACHED_SOURCE_SCENARIO.with(|cell| {
        let cache = cell.borrow();
        if let Some(entry) = cache.as_ref()
            && entry.key.as_deref() == Some(key)
        {
            return Ok(std::rc::Rc::clone(&entry.program));
        }
        Err("source program cache miss for program_key".into())
    })
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct ChunkRequest {
    #[serde(default)]
    compiled: Option<CompiledSourceProgram>,
    #[serde(default)]
    program_key: Option<String>,
    start_offset: u64,
    count: u32,
}

#[derive(Serialize)]
struct ChunkResponse {
    first_execution: Option<Box<SourceScenarioReport>>,
    failure: Option<Box<SourceScenarioReport>>,
    samples: Vec<Sample>,
    observations: Vec<Observation>,
}

#[derive(Serialize)]
struct ChunkMetaResponse {
    first_execution: Option<Box<SourceScenarioReport>>,
    failure: Option<Box<SourceScenarioReport>>,
    samples: Vec<Sample>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct AddObservationsRequest {
    observations: Vec<Observation>,
    elapsed_ms: f64,
    #[serde(default)]
    snapshot: bool,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Step {
    offset: u64,
    count: u32,
    elapsed_ms: f64,
}

#[derive(Serialize)]
struct Update {
    first_execution: Option<Box<SourceScenarioReport>>,
    samples_delta: Vec<Sample>,
    aggregate: Option<Aggregate>,
    failure: Option<Box<SourceScenarioReport>>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Reports {
    request: GameScenarioRequest,
    total: u64,
    reports: Vec<GameScenarioReport>,
    elapsed_ms: f64,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct SampleRequest {
    compiled: CompiledSourceProgram,
    seed: u64,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Resume {
    compiled: CompiledSourceProgram,
    samples: Vec<Sample>,
    elapsed_ms: f64,
}

#[derive(Serialize)]
struct StartResponse {
    trials: u64,
}

#[derive(Serialize)]
struct AggregateResponse {
    aggregate: Aggregate,
    samples: Vec<Sample>,
}

fn start_source_trials_artifact(artifact: CompiledSourceProgram) -> Result<u64, String> {
    // A rejected replacement cannot leave the old run available.
    SESSION.with(|session| *session.borrow_mut() = None);
    const MAX_SAFE_INTEGER: u64 = 9_007_199_254_740_991;
    let last = artifact
        .request
        .seed
        .checked_add(artifact.trials.saturating_sub(1))
        .ok_or("seed overflow")?;
    if artifact.trials == 0 || artifact.trials > MAX_SAFE_INTEGER || last > MAX_SAFE_INTEGER {
        return Err("trial count and seed range must be JavaScript safe integers".into());
    }
    let program = get_or_prepare_source_scenario(Some(&artifact), None)?;
    let collector = Collector::new(artifact.request.clone(), artifact.trials)?;
    let total = artifact.trials;
    SESSION.with(|session| {
        *session.borrow_mut() = Some(Session {
            program,
            collector,
            total,
            failed: false,
        })
    });
    Ok(total)
}

#[cfg(test)]
pub(super) fn dispatch(action: &str, payload: &[u8]) -> Result<Value, String> {
    struct JsonValueSink;
    impl super::dispatch::InvokeSink<Value> for JsonValueSink {
        fn emit<T: Serialize + ?Sized>(&mut self, action: &str, data: &T) -> Result<Value, String> {
            serde_json::to_value(data).map_err(|e| format!("failed to serialize {action}: {e}"))
        }
    }
    dispatch_with(action, payload, &mut JsonValueSink)
}

pub(super) fn dispatch_with<R>(
    action: &str,
    payload: &[u8],
    sink: &mut impl super::dispatch::InvokeSink<R>,
) -> Result<R, String> {
    match action {
        "resume_source_trials" => {
            SESSION.with(|session| *session.borrow_mut() = None);
            let input: Resume = serde_json::from_slice(payload).map_err(|e| e.to_string())?;
            if input.samples.is_empty()
                || input.samples.len() as u64 >= input.compiled.trials
                || !input.elapsed_ms.is_finite()
                || input.elapsed_ms < 0.
            {
                return Err("resume requires an incomplete prefix and finite elapsed time".into());
            }
            start_source_trials_artifact(input.compiled)?;
            let update = SESSION.with(|cell| {
                // Publish only after every retained sample has been independently reproduced.
                let mut session = cell
                    .borrow_mut()
                    .take()
                    .ok_or("no prepared source trials")?;
                let mut first_execution = None;
                for offset in 0..input.samples.len() {
                    match execute_trial(&session.program, offset as u64)? {
                        ObservedTrial::Sample(execution) => {
                            session.collector.add(&execution.report)?;
                            first_execution = Some(execution);
                        }
                        ObservedTrial::Batch(row) => session.collector.add_observation(row)?,
                        ObservedTrial::Failed(_) => {
                            return Err("retained trial is no longer eligible".into());
                        }
                    }
                }
                // Aggregate data always comes from reproduced reports, never the caller.
                if session.collector.samples() != input.samples {
                    return Err("retained sample mismatch".into());
                }
                let update = Update {
                    first_execution,
                    samples_delta: session.collector.samples(),
                    aggregate: Some(session.collector.snapshot(input.elapsed_ms)?),
                    failure: None,
                };
                *cell.borrow_mut() = Some(session);
                Ok::<_, String>(update)
            })?;
            sink.emit(action, &update)
        }
        "snapshot_source_trials" => {
            let elapsed_ms: f64 = serde_json::from_slice(payload).map_err(|e| e.to_string())?;
            let aggregate = SESSION.with(|session| {
                let session = session.borrow();
                let session = session.as_ref().ok_or("no prepared source trials")?;
                session.collector.snapshot(elapsed_ms)
            })?;
            sink.emit(action, &aggregate)
        }
        "run_source_sample" => {
            let input: SampleRequest =
                serde_json::from_slice(payload).map_err(|e| e.to_string())?;
            if input.seed > 9_007_199_254_740_991 {
                return Err("sample seed must be a JavaScript safe integer".into());
            }
            let program = get_or_prepare_source_scenario(Some(&input.compiled), None)?;
            let report = program.run(input.seed)?;
            sink.emit(action, &report)
        }
        "start_source_trials" => {
            let artifact: CompiledSourceProgram =
                serde_json::from_slice(payload).map_err(|e| e.to_string())?;
            let trials = start_source_trials_artifact(artifact)?;
            sink.emit(action, &StartResponse { trials })
        }
        "step_source_trials" => {
            let update = step_source_trials(payload)?;
            sink.emit(action, &update)
        }
        "aggregate_trials" => {
            let input: Reports = serde_json::from_slice(payload).map_err(|e| e.to_string())?;
            let mut collector = Collector::new(input.request, input.total)?;
            for report in &input.reports {
                collector.add(report)?;
            }
            let response = AggregateResponse {
                aggregate: collector.snapshot(input.elapsed_ms)?,
                samples: collector.samples(),
            };
            sink.emit(action, &response)
        }
        "run_source_chunk" => {
            let chunk = execute_chunk_from_json(payload)?;
            sink.emit(action, &chunk)
        }
        "add_source_observations" => {
            let input: AddObservationsRequest =
                serde_json::from_slice(payload).map_err(|e| e.to_string())?;
            let aggregate =
                apply_observations(input.observations, input.elapsed_ms, input.snapshot)?;
            sink.emit(action, &aggregate)
        }
        _ => Err(format!("unsupported source trial action: {action}")),
    }
}

fn step_source_trials(payload: &[u8]) -> Result<Update, String> {
    let step: Step = serde_json::from_slice(payload).map_err(|e| e.to_string())?;
    SESSION.with(|session| {
        let mut session = session.borrow_mut();
        let session = session.as_mut().ok_or("no prepared source trials")?;
        let offset = session.collector.completed() as u64;
        if session.failed
            || step.offset != offset
            || step.count == 0
            || step.count > 25
            || offset
                .checked_add(u64::from(step.count))
                .is_none_or(|end| end > session.total)
            || !step.elapsed_ms.is_finite()
            || step.elapsed_ms < 0.
        {
            return Err("invalid source trial offset/count/state/time".into());
        }
        let mut first_execution = None;
        let mut failure = None;
        for i in 0..step.count {
            let result = execute_trial(&session.program, offset + u64::from(i)).and_then(|trial| {
                match trial {
                    ObservedTrial::Sample(execution) => {
                        session.collector.add(&execution.report)?;
                        first_execution = Some(execution);
                    }
                    ObservedTrial::Batch(row) => session.collector.add_observation(row)?,
                    ObservedTrial::Failed(execution) => failure = Some(execution),
                }
                Ok(())
            });
            if let Err(error) = result {
                session.failed = true;
                return Err(error);
            }
            if failure.is_some() {
                session.failed = true;
                break;
            }
        }
        Ok(Update {
            first_execution,
            failure,
            samples_delta: session
                .collector
                .samples()
                .into_iter()
                .skip(offset as usize)
                .collect(),
            aggregate: if session.collector.completed() > 0 {
                Some(session.collector.snapshot(step.elapsed_ms)?)
            } else {
                None
            },
        })
    })
}

fn execute_chunk_from_json(payload: &[u8]) -> Result<ChunkResponse, String> {
    let input: ChunkRequest = serde_json::from_slice(payload).map_err(|e| e.to_string())?;
    let program =
        get_or_prepare_source_scenario(input.compiled.as_ref(), input.program_key.as_deref())?;
    let total = program.export().trials;
    if input.count == 0
        || input.count > 50
        || input
            .start_offset
            .checked_add(u64::from(input.count))
            .is_none_or(|end| end > total)
    {
        return Err("invalid source chunk offset or count".into());
    }
    let mut first_execution = None;
    let mut failure = None;
    let mut samples = Vec::with_capacity(input.count as usize);
    let mut observations = Vec::with_capacity(input.count as usize);

    for i in 0..input.count {
        let offset = input.start_offset + u64::from(i);
        let row = match execute_trial(&program, offset)? {
            ObservedTrial::Sample(execution) => {
                let row = observe(program.request(), &execution.report, true)?;
                first_execution = Some(execution);
                row
            }
            ObservedTrial::Batch(row) => row,
            ObservedTrial::Failed(execution) => {
                failure = Some(execution);
                break;
            }
        };
        samples.push(row.sample.clone());
        observations.push(row);
    }
    Ok(ChunkResponse {
        first_execution,
        failure,
        samples,
        observations,
    })
}

pub(super) fn run_source_chunk_bin(input: &[u8], json: bool) -> Result<Vec<u8>, String> {
    let chunk = execute_chunk_from_json(input)?;
    let meta = ChunkMetaResponse {
        first_execution: chunk.first_execution,
        failure: chunk.failure,
        samples: chunk.samples,
    };
    let meta_bytes = super::dispatch::encode_invoke_ok("run_source_chunk", &meta, json)?;
    let obs_bytes = super::obs_bin::encode(&chunk.observations)?;
    let meta_len =
        u32::try_from(meta_bytes.len()).map_err(|_| "chunk metadata exceeds u32 frame")?;
    let mut framed = Vec::with_capacity(1 + 4 + meta_bytes.len() + obs_bytes.len());
    framed.push(1u8);
    framed.extend_from_slice(&meta_len.to_le_bytes());
    framed.extend_from_slice(&meta_bytes);
    framed.extend_from_slice(&obs_bytes);
    Ok(framed)
}

fn apply_observations(
    observations: Vec<Observation>,
    elapsed_ms: f64,
    snapshot: bool,
) -> Result<Option<Aggregate>, String> {
    SESSION.with(|session| {
        let mut session = session.borrow_mut();
        let session = session.as_mut().ok_or("no prepared source trials")?;
        if snapshot && (!elapsed_ms.is_finite() || elapsed_ms < 0.) {
            return Err("snapshot requires completed observations and finite elapsed time".into());
        }
        session.collector.add_observations(observations)?;
        if snapshot {
            Ok(Some(session.collector.snapshot(elapsed_ms)?))
        } else {
            Ok(None)
        }
    })
}

pub(super) fn add_source_observations_bin(input: &[u8], json: bool) -> Result<Vec<u8>, String> {
    if input.len() < 9 {
        return Err("binary observations request header too short".into());
    }
    let elapsed_ms = f64::from_le_bytes(
        input[0..8]
            .try_into()
            .map_err(|_| "invalid elapsed_ms bytes".to_string())?,
    );
    let snapshot = input[8] != 0;
    let observations = super::obs_bin::decode(&input[9..])?;
    let aggregate = apply_observations(observations, elapsed_ms, snapshot)?;
    super::dispatch::encode_invoke_ok("add_source_observations", &aggregate, json)
}
