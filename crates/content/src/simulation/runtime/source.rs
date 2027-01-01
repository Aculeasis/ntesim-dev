//! Per-trial source execution over the existing combat scheduler and admission.

use super::execution::PreparedExecution;
use crate::dsl::{
    SetDestination, SourceLocation,
    compiler::{CompileLimits, scenario_request},
    configuration::{CompiledConfiguration, failure},
    evaluate::Value,
    live::{Input, Occurrence, Rotation},
    number::ExactNumber,
    validation::{Diagnostic, DiagnosticCode},
};
use crate::execution::ExecutionLimits;
use crate::simulation::{
    GameActionCommand, GameScenarioRequest, SourceOccurrence, SourceOccurrenceKind,
    SourceRunResponse, SourceScenarioReport,
};

mod actions;
mod diagnostics;
mod flatten;
pub use flatten::FlattenedScript;
mod lifecycle;
pub use lifecycle::{SourceBoundary, SourceCheckpoint, SourceControlReport};
mod observation;
mod resolution;
mod targets;
mod time;
mod warnings;
mod windows;

#[cfg(test)]
#[path = "../tests/source_scheduler.rs"]
mod scheduler_tests;

pub fn run_source(
    request: &crate::dsl::compiler::SourceRequest,
    limits: &ExecutionLimits,
) -> Result<SourceRunResponse, String> {
    match PreparedSourceScenario::new(&request.source, request.limits, limits) {
        Ok(program) => Ok(SourceRunResponse {
            execution: Some(program.run(program.seed())?),
            diagnostics: Vec::new(),
        }),
        Err(diagnostics) => Ok(SourceRunResponse {
            execution: None,
            diagnostics,
        }),
    }
}

pub fn run_compiled_source(
    artifact: &crate::dsl::source::SourceCompileResponse,
    limits: &ExecutionLimits,
) -> Result<SourceRunResponse, String> {
    if !artifact.diagnostics.is_empty() {
        return Err("Cannot execute a source artifact with compilation diagnostics.".into());
    }
    let compiled = artifact
        .compiled
        .as_ref()
        .ok_or("Source artifact has no compiled program.")?;
    let program = PreparedSourceScenario::from_export(compiled, limits)?;
    let expected_party =
        crate::dsl::inspection::PartyInspection::from_configuration(&program.config);
    if serde_json::to_value(&artifact.party).map_err(|e| e.to_string())?
        != serde_json::to_value(Some(expected_party)).map_err(|e| e.to_string())?
    {
        return Err("Compiled source party inspection differs from its authored input.".into());
    }
    if artifact.options.as_ref() != Some(&program.config.options) {
        return Err("Compiled source options differ from its authored input.".into());
    }
    Ok(SourceRunResponse {
        execution: Some(program.run(program.seed())?),
        diagnostics: Vec::new(),
    })
}

enum Recording {
    Batch,
    Sample,
    Damage,
}

pub struct PreparedSourceScenario {
    source: String,
    options_location: SourceLocation,
    config: CompiledConfiguration,
    request: GameScenarioRequest,
    source_limits: CompileLimits,
    limits: ExecutionLimits,
    party: crate::simulation::state::PreparedParty,
    action_cache: resolution::ActionCache,
    arc_hint: std::sync::OnceLock<crate::gear::arc::SelectionHint>,
}

impl PreparedSourceScenario {
    pub fn new(
        source: &str,
        source_limits: CompileLimits,
        limits: &ExecutionLimits,
    ) -> Result<Self, Vec<Diagnostic>> {
        let (script, config) = crate::dsl::inspection::prepare_with_limits(source, limits)?;
        Self::from_configuration(source, config, source_limits, limits, &script)
    }

    pub(crate) fn from_configuration(
        source: &str,
        config: CompiledConfiguration,
        source_limits: CompileLimits,
        limits: &ExecutionLimits,
        script: &crate::dsl::Script,
    ) -> Result<Self, Vec<Diagnostic>> {
        crate::dsl::compiler::validate_crit_rates(&config)?;
        Self::prepare_rotation(source, config, source_limits, limits, script)
            .map_err(|diagnostic| vec![diagnostic])
    }

    fn prepare_rotation(
        source: &str,
        config: CompiledConfiguration,
        source_limits: CompileLimits,
        limits: &ExecutionLimits,
        script: &crate::dsl::Script,
    ) -> Result<Self, Diagnostic> {
        #[cfg(feature = "performance-diagnostics")]
        let _span = crate::performance::Span::new("source.from_configuration");
        let loc = &script.options[0].loc;
        if !source_limits.supported() {
            return Err(failure("Invalid source compilation limits.".into(), loc));
        }
        {
            #[cfg(feature = "performance-diagnostics")]
            let _span = crate::performance::Span::new("source.rotation_validation");
            crate::dsl::validate_rotation(&config)?;
        }
        let mut request = scenario_request(&config);
        request.absolute_limit_us = limits.max_horizon_us;
        if !config.options.duration_specified {
            request.relative_duration_us = limits.max_horizon_us;
        }
        request.action_admission_order =
            crate::simulation::GameActionAdmissionOrder::AfterSettledEvents;
        request.action_timing = crate::simulation::GameActionTiming::Source;
        let required_actions = actions::validate_actions(&config)?;
        let primary = crate::simulation::talents::PrimaryLevels::new(&request);
        {
            #[cfg(feature = "performance-diagnostics")]
            let _span = crate::performance::Span::new("source.talent_projection");
            if let Some((projected, _)) =
                crate::simulation::talents::project_with_levels(&request, &primary)
                    .map_err(|message| failure(message, loc))?
            {
                request = projected;
            }
        }
        {
            #[cfg(feature = "performance-diagnostics")]
            let _span = crate::performance::Span::new("source.request_validation");
            crate::simulation::validate_game_request(&request, limits)
                .map_err(|message| failure(message, loc))?;
        }
        let action_cache = resolution::ActionCache::prepare(
            &config,
            &request,
            limits,
            &required_actions,
            source_limits.max_actions,
            primary,
        );
        let party = crate::simulation::state::PreparedParty::new(&request);
        let program_sha256 = crate::dsl::editing::report_source_sha256(source, script)
            .map_err(|message| failure(message, loc))?;
        request
            .bind_source(program_sha256, None)
            .map_err(|message| failure(message, loc))?;
        Ok(Self {
            source: source.into(),
            options_location: loc.clone(),
            config,
            request,
            source_limits,
            limits: *limits,
            party,
            action_cache,
            arc_hint: Default::default(),
        })
    }

    pub fn seed(&self) -> u64 {
        self.request.seed
    }

    pub fn trials(&self) -> u64 {
        self.config.options.trials
    }

    pub fn request(&self) -> &GameScenarioRequest {
        &self.request
    }

    pub fn matches_source(&self, request: &crate::dsl::compiler::SourceRequest) -> bool {
        self.source == request.source && self.source_limits == request.limits
    }

    pub fn compile_response(&self) -> crate::dsl::source::SourceCompileResponse {
        crate::dsl::source::SourceCompileResponse {
            compiled: Some(self.export()),
            party: Some(crate::dsl::inspection::PartyInspection::from_configuration(
                &self.config,
            )),
            options: Some(self.config.options.clone()),
            diagnostics: Vec::new(),
        }
    }

    pub fn scenario_assumptions(&self) -> crate::simulation::SourceScenarioAssumptions {
        use crate::simulation::{
            SourceFixedDamageAssumption, SourcePeriodicDamageAssumption, SourceScenarioAssumptions,
        };
        SourceScenarioAssumptions {
            duration_specified: self.config.options.duration_specified,
            periodic_damage: self
                .config
                .hurt_declarations
                .iter()
                .map(|declaration| SourcePeriodicDamageAssumption {
                    interval_min_us: declaration.interval_min_us,
                    interval_max_us: declaration.interval_max_us,
                    amount_min: declaration.amount_min,
                    amount_max: declaration.amount_max,
                    actor_index: (declaration.actor_index != usize::MAX)
                        .then_some(declaration.actor_index),
                })
                .collect(),
            fixed_damage: self
                .config
                .authored_incoming
                .iter()
                .map(|declaration| SourceFixedDamageAssumption {
                    event: declaration.event.clone(),
                    source_target: declaration.source_target,
                    basis: declaration.basis,
                })
                .collect(),
        }
    }

    pub fn export(&self) -> crate::dsl::source::CompiledSourceProgram {
        #[cfg(feature = "performance-diagnostics")]
        let _span = crate::performance::Span::new("source.export");
        crate::dsl::source::CompiledSourceProgram {
            schema_version: 1,
            engine_version: ntesim_contracts::ENGINE_VERSION.into(),
            engine_source_sha256: ntesim_contracts::ENGINE_SOURCE_SHA256.into(),
            input: crate::dsl::compiler::SourceRequest {
                source: self.source.clone(),
                limits: self.source_limits,
            },
            request: self.request.clone(),
            trials: self.config.options.trials,
        }
    }

    pub fn from_export(
        artifact: &crate::dsl::source::CompiledSourceProgram,
        limits: &ExecutionLimits,
    ) -> Result<Self, String> {
        #[cfg(feature = "performance-diagnostics")]
        let _span = crate::performance::Span::new("source.from_export");
        if artifact.schema_version != 1
            || artifact.engine_version != ntesim_contracts::ENGINE_VERSION
            || artifact.engine_source_sha256 != ntesim_contracts::ENGINE_SOURCE_SHA256
        {
            return Err("Compiled source engine/schema identity mismatch.".into());
        }
        let program = Self::new(&artifact.input.source, artifact.input.limits, limits).map_err(
            |diagnostics| {
                serde_json::to_string(&diagnostics)
                    .unwrap_or_else(|_| "Invalid compiled source.".into())
            },
        )?;
        if serde_json::to_vec(&program.request).map_err(|e| e.to_string())?
            != serde_json::to_vec(&artifact.request).map_err(|e| e.to_string())?
            || program.config.options.trials != artifact.trials
        {
            return Err("Compiled source configuration differs from its authored input.".into());
        }
        Ok(program)
    }

    /// Fresh lexical state, event queue, combat resources and RNG for each seed.
    pub fn run(&self, seed: u64) -> Result<SourceScenarioReport, String> {
        self.run_sample(seed)
    }

    pub fn run_sample(&self, seed: u64) -> Result<SourceScenarioReport, String> {
        Ok(self.run_controlled(seed, None, |_| Ok(false))?.execution)
    }

    /// Summarize a successful trial and rerun failed seeds for inspection.
    pub fn run_batch(&self, seed: u64) -> Result<super::SourceTrialOutcome, String> {
        if let Some(mut rows) = self.compact_group(seed, &[])? {
            return Ok(super::SourceTrialOutcome::Completed(
                rows.next().expect("single trial")?,
            ));
        }
        Ok(super::SourceTrialOutcome::Failed(Box::new(
            self.run_sample(seed)?,
        )))
    }

    /// Keep a bounded group of compact trials in flight. Failed or divergent
    /// groups fall back to ordinary execution in seed order, so only a real
    /// single-seed error or detailed failure can reach the caller.
    pub fn run_batches(
        &self,
        first_seed: u64,
        count: u64,
    ) -> impl Iterator<Item = Result<super::SourceTrialOutcome, String>> + '_ {
        const GROUP_SIZE: usize = 200;
        (0..count).step_by(GROUP_SIZE).flat_map(move |start| {
            let len = (count - start).min(GROUP_SIZE as u64);
            let seeds = (start..start + len)
                .map(|offset| first_seed.checked_add(offset))
                .collect::<Option<Vec<_>>>()
                .unwrap_or_default();
            let mut groups = self.grouped_rows(seeds);
            (start..start + len).map(move |offset| {
                let seed = first_seed.checked_add(offset).ok_or("seed overflow")?;
                if let Some(group) = groups
                    .iter_mut()
                    .find(|group| group.next_seed() == Some(seed))
                    && let Some(Ok(row)) = group.next()
                {
                    return Ok(super::SourceTrialOutcome::Completed(row));
                }
                self.run_batch(seed)
            })
        })
    }

    // Arc selections and Nova ownership can split a group. Retry unmatched
    // seeds together while sharing pays off, then leave any gaps to run_batch.
    fn grouped_rows(&self, seeds: Vec<u64>) -> Vec<super::batch::TrialRows> {
        let mut groups = Vec::new();
        let mut pending = match self.arc_hint.get() {
            Some(hint) => hint.partition(seeds),
            None => vec![seeds],
        };
        while let Some(seeds) = pending.pop() {
            if let [seed, companions @ ..] = seeds.as_slice()
                && !companions.is_empty()
                && let Ok(Some(mut group)) = self.compact_group(*seed, companions)
            {
                pending.append(&mut group.retry);
                groups.push(group);
            }
        }
        groups
    }

    #[cfg(test)]
    fn compact_trials(
        &self,
        seed: u64,
        companions: &[u64],
    ) -> Result<Option<Vec<super::CompletedSourceTrial>>, String> {
        self.compact_group(seed, companions)?
            .map(Iterator::collect)
            .transpose()
    }

    fn compact_group(
        &self,
        seed: u64,
        companions: &[u64],
    ) -> Result<Option<super::batch::TrialRows>, String> {
        let (mut trial, _) =
            self.execute_trial(seed, None, Recording::Batch, companions, |_| Ok(false))?;
        if trial.diagnostic.is_some() {
            return Ok(None);
        }
        if trial.read_lane_state.get() {
            trial.execution.hit_receipts.group = None;
        }
        let hint = if trial.execution.hit_receipts.group.is_some() && self.arc_hint.get().is_none()
        {
            crate::gear::arc::SelectionHint::observed(&trial.execution.state.actors)
        } else {
            None
        };
        let rows = trial.execution.into_batch(&trial.request, seed)?;
        // Only learn from a successful group with enough divergence to retry.
        if let Some(hint) = hint
            && rows.as_ref().is_some_and(|group| !group.retry.is_empty())
        {
            let _ = self.arc_hint.set(hint);
        }
        Ok(rows)
    }

    /// Cooperatively stop between complete authored inputs. Resume reconstructs
    /// the scheduler by deterministic replay, then continues the same trial.
    pub fn run_controlled(
        &self,
        seed: u64,
        resume: Option<&SourceCheckpoint>,
        cancel: impl FnMut(SourceBoundary) -> Result<bool, String>,
    ) -> Result<SourceControlReport, String> {
        let (trial, checkpoint) =
            self.execute_trial(seed, resume, Recording::Sample, &[], cancel)?;
        self.finish_sample(seed, trial, checkpoint)
    }

    /// Regenerate only the selected replay seed. Ordinary samples never collect factors.
    pub fn inspect_damage(&self, seed: u64) -> Result<crate::simulation::DamageInspection, String> {
        let (mut trial, _) =
            self.execute_trial(seed, None, Recording::Damage, &[], |_| Ok(false))?;
        let calculations = trial
            .execution
            .hit_receipts
            .calculations
            .take()
            .expect("damage recording");
        let sample = self.finish_sample(seed, trial, None)?.execution;
        crate::simulation::DamageInspection::from_sample(sample, calculations)
    }

    fn finish_sample(
        &self,
        seed: u64,
        mut trial: Trial<'_>,
        checkpoint: Option<SourceCheckpoint>,
    ) -> Result<SourceControlReport, String> {
        let failure_context = trial.failure_context();
        let program_sha256 = self
            .request
            .source_program_sha256()
            .expect("prepared source binding");
        let mut report = trial.execution.into_report_with_identity(
            &trial.request,
            seed,
            program_sha256.into(),
        )?;
        report.talent_projection_receipts = trial.talents;
        trial.request.actions = trial.replay_actions;
        trial
            .request
            .bind_source(program_sha256.into(), Some(seed))?;
        Ok(SourceControlReport {
            execution: SourceScenarioReport {
                source: self.source.clone(),
                request: trial.request,
                report,
                action_locations: trial.locations,
                incoming_damage_locations: trial.incoming_locations,
                occurrences: trial.occurrences,
                diagnostic: trial.diagnostic,
                failure_context,
            },
            checkpoint,
        })
    }

    fn execute_trial(
        &self,
        seed: u64,
        resume: Option<&SourceCheckpoint>,
        recording: Recording,
        companions: &[u64],
        mut cancel: impl FnMut(SourceBoundary) -> Result<bool, String>,
    ) -> Result<(Trial<'_>, Option<SourceCheckpoint>), String> {
        self.execute_trial_with_hook(seed, resume, recording, companions, &mut cancel, |_, _| {
            Ok(())
        })
    }

    fn execute_trial_with_hook(
        &self,
        seed: u64,
        resume: Option<&SourceCheckpoint>,
        recording: Recording,
        companions: &[u64],
        mut cancel: impl FnMut(SourceBoundary) -> Result<bool, String>,
        mut before_input: impl FnMut(&mut Trial<'_>, &Occurrence<'_>) -> Result<(), String>,
    ) -> Result<(Trial<'_>, Option<SourceCheckpoint>), String> {
        let record_timeline = !matches!(recording, Recording::Batch);
        if let Some(checkpoint) = resume {
            checkpoint.validate(self, seed)?;
        }
        let mut request = self.request.clone();
        request.seed = seed;
        let incoming_locations = if seed != self.request.seed && self.config.has_stochastic_hurt() {
            let (events, locations, sources, bases) = self
                .config
                .sample_incoming_for_seed(seed, &self.limits)
                .map_err(|diagnostic| {
                    format!(
                        "{} (line {}, column {})",
                        diagnostic.message, diagnostic.loc.line, diagnostic.loc.column
                    )
                })?;
            request.incoming_damage_events = events;
            request.incoming_dummy_sources = sources;
            request.incoming_damage_basis = bases;
            // The new sample must still fit alongside interrupts and combat transitions.
            crate::simulation::validation::validate_event_budget(&request, &self.limits)?;
            locations
        } else {
            self.config
                .incoming_damage
                .iter()
                .filter(|_| record_timeline)
                .map(|(_, loc)| loc.clone())
                .collect()
        };
        let mut execution = PreparedExecution::new_with_timeline_option(
            &request,
            seed,
            &[],
            &[],
            record_timeline,
            Some(&self.party),
        )?;
        if matches!(recording, Recording::Damage) {
            execution.hit_receipts.calculations = Some(Vec::new());
        }
        execution.live_source = true;
        if !companions.is_empty() && !self.config.has_stochastic_hurt() {
            execution.hit_receipts.group = super::TrialGroup::start(
                &request,
                &mut execution.state,
                companions,
                self.limits.max_events,
            )?;
        }
        let mut trial = Trial {
            program: self,
            read_lane_state: Default::default(),
            unseal_at: std::cell::Cell::new(u64::MAX),
            request,
            execution,
            packets: Vec::new(),
            talents: Vec::new(),
            locations: Vec::new(),
            incoming_locations,
            replay_actions: Vec::new(),
            occurrences: Vec::new(),
            current_occurrence: None,
            pending_delay_us: 0,
            last_press_us: None,
            diagnostic: None,
            failure_code: DiagnosticCode::Evaluation,
        };
        trial.advance(0)?;
        let mut verified = resume.is_none();
        let mut checkpoint = None;
        if trial.execution.success && trial.execution.execution_completed {
            trial.execute(
                &mut |trial| {
                    if let Some(saved) = resume.filter(|_| !verified) {
                        if trial.occurrences.len() < saved.completed_inputs {
                            return Ok(false);
                        }
                        if trial.boundary_digest()? != saved.prefix_sha256 {
                            return Err("Source checkpoint prefix mismatch.".into());
                        }
                        verified = true;
                    }
                    if !cancel(trial.boundary())? {
                        return Ok(false);
                    }
                    checkpoint = Some(SourceCheckpoint::capture(trial, seed)?);
                    Ok(true)
                },
                &mut before_input,
            )?;
        }
        if !verified {
            return Err("Source checkpoint boundary was not reached.".into());
        }
        if checkpoint.is_some() {
            trial.execution.record_pending_events();
            trial.execution.halt_diagnostic =
                Some("SOURCE_CANCELLED: retained completed input boundary.".into());
        } else {
            trial.retain_source_halt();
        }
        if trial.execution.success && trial.execution.execution_completed {
            trial.execution.process_events(
                &trial.request,
                &self.limits,
                &trial.packets,
                &[],
                &[],
            )?;
        }
        if checkpoint.is_none() {
            trial.ensure_failure_diagnostic();
        }
        if trial.execution.limit_reached.is_some() {
            trial.retain_source_halt();
        }
        Ok((trial, checkpoint))
    }
}

struct Trial<'a> {
    program: &'a PreparedSourceScenario,
    read_lane_state: std::cell::Cell<bool>,
    unseal_at: std::cell::Cell<u64>,
    request: GameScenarioRequest,
    execution: PreparedExecution,
    packets: Vec<Option<crate::simulation::metadata::SharedPacketMetadata>>,
    // Preserve the actual input before native talent projection for exact replay.
    replay_actions: Vec<GameActionCommand>,
    talents: Vec<serde_json::Value>,
    locations: Vec<SourceLocation>,
    incoming_locations: Vec<SourceLocation>,
    occurrences: Vec<SourceOccurrence>,
    current_occurrence: Option<SourceOccurrence>,
    pending_delay_us: u64,
    last_press_us: Option<u64>,
    diagnostic: Option<Diagnostic>,
    failure_code: DiagnosticCode,
}

impl Trial<'_> {
    fn observation(&self) -> observation::Observation<'_> {
        observation::Observation {
            read_lane_state: &self.read_lane_state,
            unseal_at: &self.unseal_at,
            recheck_at_us: std::cell::Cell::new(u64::MAX),
            state: &self.execution.state,
            request: &self.request,
            actors: &self.program.config.actors,
            options: &self.program.config.options,
        }
    }

    fn execute(
        &mut self,
        boundary: &mut impl FnMut(&Self) -> Result<bool, String>,
        before_input: &mut impl FnMut(&mut Self, &Occurrence<'_>) -> Result<(), String>,
    ) -> Result<(), String> {
        let mut rotation = Rotation::new(
            &self.program.config.rotation,
            &self.program.config.constants,
            self.program.source_limits.max_steps,
            self.program.source_limits.max_actions,
        );
        loop {
            if self.victory() || self.time_completed() {
                self.request.source_exhausted = true;
                break;
            }
            if self.execution.state.record_detail && boundary(self)? {
                break;
            }
            let occurrence = match rotation.next(&self.observation()) {
                Ok(Some(occurrence)) => occurrence,
                Ok(None) => {
                    self.end_rotation();
                    break;
                }
                Err(error) => {
                    self.fail(error.into());
                    break;
                }
            };
            let record = SourceOccurrence {
                index: occurrence.index,
                loc: occurrence.loc.clone(),
                kind: match occurrence.input {
                    Input::Set { destination, .. } => match destination {
                        SetDestination::MenacingGaze => SourceOccurrenceKind::SetMenacingGaze,
                        SetDestination::CycleEnergy(_) => SourceOccurrenceKind::SetCycleEnergy,
                        SetDestination::TargetGauge(_) => SourceOccurrenceKind::TargetGauge,
                        SetDestination::LacrimosaTechnique => {
                            return Err("Lacrimosa's technique must be set before rotation.".into());
                        }
                    },
                    Input::Action { .. } => SourceOccurrenceKind::Action,
                    Input::Wait(_) => SourceOccurrenceKind::Wait,
                    Input::WaitUntil(_) => SourceOccurrenceKind::WaitUntil,
                    Input::WaitForEnergy(_) => SourceOccurrenceKind::WaitForEnergy,
                    Input::Delay(_) => SourceOccurrenceKind::Delay,
                },
                started_us: self.execution.state.current_time_us,
                completed_us: None,
                after_us: None,
                command_indices: Vec::new(),
            };
            self.current_occurrence = Some(record);
            before_input(self, &occurrence)?;
            let first_command = self.request.actions.len();
            self.failure_code = DiagnosticCode::Evaluation;
            if let Err(message) = self.input(&occurrence, &mut rotation) {
                self.fail(Diagnostic {
                    code: self.failure_code.clone(),
                    message,
                    loc: occurrence.error_loc().clone(),
                });
            }
            let completed = self.execution.success && self.execution.execution_completed;
            if !completed {
                self.ensure_failure_diagnostic();
            }
            let mut record = self.current_occurrence.take().expect("current occurrence");
            if self.execution.state.record_detail {
                record.command_indices = (first_command..self.request.actions.len()).collect();
                record.completed_us = completed.then_some(self.execution.state.current_time_us);
                self.occurrences.push(record);
            }
            if !completed {
                break;
            }
        }
        Ok(())
    }

    fn fail(&mut self, diagnostic: Diagnostic) {
        self.execution.success = false;
        self.execution.execution_completed = false;
        self.execution.halt_diagnostic = Some(diagnostic.message.clone());
        self.diagnostic = Some(diagnostic);
    }

    fn input(
        &mut self,
        occurrence: &Occurrence<'_>,
        rotation: &mut Rotation<'_>,
    ) -> Result<(), String> {
        match &occurrence.input {
            Input::Set { destination, value } => self.set(destination, value, occurrence.loc),
            Input::Action {
                actor,
                action,
                params,
            } => self.action(actor, action, params, occurrence.loc, rotation),
            Input::Delay(duration_us) => {
                self.pending_delay_us = self
                    .pending_delay_us
                    .checked_add(*duration_us)
                    .ok_or("Input delay exceeds the supported time range.")?;
                Ok(())
            }
            Input::Wait(value) | Input::WaitUntil(value) => {
                let time = value.number()?.to_microseconds()?;
                let now = self.execution.state.current_time_us;
                let deadline = if matches!(occurrence.input, Input::WaitUntil(_)) {
                    time.max(now)
                } else {
                    now.checked_add(time).ok_or("Source timestamp overflow.")?
                };
                self.append_wait(deadline - now, occurrence.loc)?;
                let command_index = self.request.actions.len() - 1;
                let context = self.begin_time_context(
                    if matches!(occurrence.input, Input::WaitUntil(_)) {
                        crate::simulation::GameTimeContextKind::WaitUntil { command_index }
                    } else {
                        crate::simulation::GameTimeContextKind::Wait { command_index }
                    },
                    occurrence.loc,
                );
                let result = self.advance(deadline);
                self.end_time_context(context);
                result
            }
            Input::WaitForEnergy(value) => {
                let required = value.number()?.to_safe_integer()?;
                let context = self.begin_time_context(
                    crate::simulation::GameTimeContextKind::Energy { required },
                    occurrence.loc,
                );
                let result = self.energy_wait(value);
                self.end_time_context(context);
                result
            }
        }
    }

    fn set(
        &mut self,
        destination: &SetDestination,
        value: &Value,
        loc: &SourceLocation,
    ) -> Result<(), String> {
        let timestamp_us = self.execution.state.current_time_us;
        let command = match destination {
            SetDestination::MenacingGaze => {
                let actor_index = self
                    .request
                    .actors
                    .iter()
                    .position(|actor| {
                        crate::registry::lookup_kit(&actor.character_id)
                            .and_then(|kit| kit.menacing_gaze())
                            .is_some()
                    })
                    .ok_or("set shinku.res.menacing_gaze requires Shinku in the party.")?;
                GameActionCommand::SetMenacingGaze {
                    timestamp_us,
                    actor_index,
                    stacks: value.number()?.to_safe_integer()?,
                }
            }
            SetDestination::CycleEnergy(actor) => {
                let actor_index = self
                    .program
                    .config
                    .actors
                    .iter()
                    .position(|config| config.name == *actor)
                    .ok_or_else(|| {
                        format!("set {actor}.res.cycle requires '{actor}' in the party.")
                    })?;
                GameActionCommand::SetCycleEnergy {
                    timestamp_us,
                    actor_index,
                    energy: value.number()?.to_safe_integer()?,
                }
            }
            SetDestination::TargetGauge(target) => return self.target_gauge(target, value, loc),
            SetDestination::LacrimosaTechnique => {
                return Err("Lacrimosa's technique must be set before rotation.".into());
            }
        };
        self.immediate_command(command, loc)
    }

    fn immediate_command(
        &mut self,
        command: GameActionCommand,
        loc: &SourceLocation,
    ) -> Result<(), String> {
        use crate::simulation::events::{GameEventData, ScheduledGameEvent};

        self.command_budget()?;
        let now = command.timestamp_us();
        let index = self.request.actions.len();
        self.execution.seq = self
            .execution
            .seq
            .checked_add(1)
            .ok_or("event sequence overflow")?;
        if self.execution.state.record_detail {
            self.replay_actions.push(command.clone());
            self.locations.push(loc.clone());
        }
        self.request.actions.push(command);
        self.packets.push(None);
        self.execution.queue.push(ScheduledGameEvent {
            time_us: now,
            priority: crate::execution::CausalPriority::Observation,
            seq: self.execution.seq,
            data: GameEventData::ActionAdmission {
                command_index: index,
            },
        });
        self.advance(now)
    }

    fn append_wait(&mut self, duration_us: u64, loc: &SourceLocation) -> Result<(), String> {
        self.command_budget()?;
        let command = GameActionCommand::Wait {
            timestamp_us: self.execution.state.current_time_us,
            duration_us,
        };
        if self.execution.state.record_detail {
            self.replay_actions.push(command.clone());
            self.locations.push(loc.clone());
        }
        self.request.actions.push(command);
        self.packets.push(None);
        Ok(())
    }

    fn command_budget(&mut self) -> Result<(), String> {
        if self.request.actions.len() >= self.program.source_limits.max_actions {
            self.failure_code = DiagnosticCode::ActionLimit;
            Err(format!(
                "Script action budget exhausted: limit {} native commands (including implicit switches and waits).",
                self.program.source_limits.max_actions
            ))
        } else {
            Ok(())
        }
    }

    fn advance(&mut self, deadline: u64) -> Result<(), String> {
        self.execution.advance_to(
            &self.request,
            &self.program.limits,
            &self.packets,
            deadline.min(self.request.absolute_limit_us),
        )?;
        let now = self.execution.state.current_time_us;
        let absolute_limit = self.request.stop == crate::simulation::GameStopPolicy::Time
            && now >= self.request.absolute_limit_us;
        if (deadline > now || absolute_limit)
            && self.execution.success
            && !self.victory()
            && !self.time_completed()
        {
            self.failure_code = DiagnosticCode::Horizon;
            self.execution.execution_completed = false;
            if absolute_limit {
                self.execution.limit_reached =
                    Some(crate::simulation::GameExecutionLimit::AbsoluteTime {
                        limit_us: self.request.absolute_limit_us,
                    });
            }
            self.execution.halt_diagnostic = Some(if absolute_limit {
                format!(
                    "ABSOLUTE_TIME_LIMIT: absolute ceiling {} microseconds reached at {} relative microseconds of {} requested.",
                    self.request.absolute_limit_us,
                    self.execution.state.mode_clock.relative_us(),
                    self.request.relative_duration_us
                )
            } else if self.request.stop == crate::simulation::GameStopPolicy::Victory {
                super::stopping::victory_time_limit(self.request.absolute_limit_us)
            } else {
                "SOURCE_HORIZON_PENDING: authored input exceeds the horizon".into()
            });
            self.record_pending_continuation();
        }
        Ok(())
    }

    fn victory(&self) -> bool {
        self.execution.all_targets_defeated()
    }

    fn time_completed(&self) -> bool {
        self.request.stop == crate::simulation::GameStopPolicy::Time
            && self.execution.state.mode_clock.relative_us() >= self.request.relative_duration_us
    }

    fn energy_wait(&mut self, value: &Value) -> Result<(), String> {
        let threshold = value.number()?.to_safe_integer()?;
        let actor = self.execution.state.active_actor_index;
        if threshold > self.execution.state.actors[actor].combat_energy_capacity() {
            return Err("Energy threshold exceeds the active actor capacity.".into());
        }
        while self.execution.state.actors[actor]
            .combat_energy_whole(self.execution.state.current_time_us)?
            < threshold
        {
            let threshold_time = self.execution.state.energy_threshold_us(actor, threshold)?;
            let next = self
                .execution
                .queue
                .peek()
                .map(|event| event.time_us)
                .into_iter()
                .chain(threshold_time)
                .min();
            let deadline = next
                .unwrap_or(self.request.absolute_limit_us)
                .min(self.execution.stop_deadline(&self.request)?);
            self.advance(deadline)?;
            if !self.execution.success || !self.execution.execution_completed || self.victory() {
                break;
            }
            let available = self.execution.state.actors[actor]
                .combat_energy_whole(self.execution.state.current_time_us)?;
            if available >= threshold {
                break;
            }
            if deadline == self.execution.stop_deadline(&self.request)? {
                self.failure_code = DiagnosticCode::EnergyGate;
                self.execution.execution_completed = false;
                self.execution.halt_diagnostic = Some(format!(
                    "LIVE_ENERGY_WAIT_PENDING: {} reached the time limit at {} with {available} energy, {threshold} required ({} missing).",
                    self.program.config.actors[actor].name,
                    self.combat_time(self.execution.state.current_time_us),
                    threshold - available
                ));
                self.record_pending_continuation();
                break;
            }
        }
        Ok(())
    }

    fn record_pending_continuation(&mut self) {
        self.execution.pending_events = self.execution.queue.len() + 1;
    }
}
