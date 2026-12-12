//! Only publish a replacement session once preparation and any prefix replay succeed.
use super::*;

struct Session {
    program: std::rc::Rc<PreparedSourceScenario>,
    collector: Collector,
    total: u64,
    failed: bool,
}

thread_local! {
    static SESSION: RefCell<Option<Session>> = const { RefCell::new(None) };
}

fn prepare(artifact: CompiledSourceProgram) -> Result<Session, String> {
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
    Ok(Session {
        program,
        collector,
        total,
        failed: false,
    })
}

pub(super) fn start(artifact: CompiledSourceProgram) -> Result<u64, String> {
    SESSION.with(|cell| {
        cell.take();
        let session = prepare(artifact)?;
        let total = session.total;
        cell.replace(Some(session));
        Ok(total)
    })
}

pub(super) fn resume(payload: &[u8]) -> Result<Update, String> {
    SESSION.with(|cell| {
        cell.take();
        let input: Resume = serde_json::from_slice(payload).map_err(|e| e.to_string())?;
        if input.samples.is_empty() || input.samples.len() as u64 >= input.compiled.trials {
            return Err("resume requires an incomplete prefix".into());
        }
        let mut session = prepare(input.compiled)?;
        let mut update = Update::default();
        for offset in 0..input.samples.len() {
            session.collect(offset as u64, &mut update)?;
            if update.failure.is_some() {
                return Err("retained trial is no longer eligible".into());
            }
        }
        if session.collector.samples_from(0).ne(&input.samples) {
            return Err("retained sample mismatch".into());
        }
        cell.replace(Some(session));
        Ok(update)
    })
}

impl Session {
    fn collect(&mut self, offset: u64, update: &mut Update) -> Result<(), String> {
        match execute_trial(&self.program, offset)? {
            ObservedTrial::Sample(execution) => {
                self.collector.add(&execution.report)?;
                update.first_execution = Some(execution);
            }
            ObservedTrial::Batch(row) => self.collector.add_observation(row)?,
            ObservedTrial::Failed(execution) => update.failure = Some(execution),
        }
        Ok(())
    }
}

pub(super) fn snapshot(elapsed_ms: f64) -> Result<Aggregate, String> {
    SESSION.with(|session| {
        let session = session.borrow();
        let session = session.as_ref().ok_or("no prepared source trials")?;
        session.collector.snapshot(elapsed_ms)
    })
}
pub(super) fn step(payload: &[u8]) -> Result<Update, String> {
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
        {
            return Err("invalid source trial offset/count/state".into());
        }

        let mut update = Update::default();
        for i in 0..step.count {
            if let Err(error) = session.collect(offset + u64::from(i), &mut update) {
                session.failed = true;
                return Err(error);
            }
            if update.failure.is_some() {
                session.failed = true;
                break;
            }
        }
        update.samples_delta = session
            .collector
            .samples_from(offset as usize)
            .cloned()
            .collect();
        Ok(update)
    })
}

pub(super) fn apply_observations(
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
