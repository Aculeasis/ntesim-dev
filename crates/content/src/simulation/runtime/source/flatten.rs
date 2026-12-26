//! Opt-in concrete DSL export. No exporter state is kept by ordinary trials.
use super::*;
use crate::dsl::{ActionInvocation, Statement, StatementKind};
use crate::simulation::{GameActorParryEvent, GameDashDirection, GameHoldInput};
use serde::Serialize;
use std::{
    collections::{BTreeMap, BTreeSet},
    fmt::Write,
};

mod compact;
mod setup;
mod verification;
use verification::verify;

/// A script is returned only after an ordinary, unmodified source run verifies it.
pub struct FlattenedScript {
    pub source: String,
    pub verification: FlattenVerification,
    initial_actor: String,
    steps: Vec<Step>,
}

#[derive(Debug, Serialize)]
pub struct FlattenVerification {
    pub verified: bool,
    pub source_sha256: String,
    pub flattened_sha256: String,
    pub engine_source_sha256: &'static str,
    pub seed: u64,
    pub success: bool,
    pub execution_completed: bool,
    pub absolute_elapsed_us: u64,
    pub relative_elapsed_us: u64,
    pub commands: usize,
}

const MAX_SOURCE_BYTES: usize = 4 * 1024 * 1024;

struct Step {
    input: ConcreteInput,
    observe_completion: bool,
    at_us: u64,
    press_us: Option<u64>,
    delay_us: u64,
    loc: SourceLocation,
}

// Export-only information that cannot be recovered from admitted commands.
#[derive(Default)]
struct CapturedInputs {
    energy_thresholds: BTreeMap<usize, u64>,
    wait_deadlines_us: BTreeMap<usize, u64>,
    holds: BTreeMap<usize, GameHoldInput>,
    after_completion: BTreeSet<usize>,
}

impl CapturedInputs {
    fn record(&mut self, trial: &Trial<'_>, occurrence: &Occurrence<'_>) -> Result<(), String> {
        let index = occurrence.index;
        if let Input::WaitForEnergy(value) = &occurrence.input {
            self.energy_thresholds
                .insert(index, value.number()?.to_safe_integer()?);
        }
        // A past deadline becomes a zero-duration wait at the current time.
        if let Input::WaitUntil(value) = &occurrence.input {
            self.wait_deadlines_us
                .insert(index, value.number()?.to_microseconds()?);
        }
        let Input::Action {
            actor,
            action,
            params,
        } = &occurrence.input
        else {
            return Ok(());
        };
        let Some(next) = windows::NextAction::from_parameters(actor, action, params) else {
            return Ok(());
        };
        // An early exact press can cancel the second stage of a held Normal.
        // The first stage carries no hold, but the original button still does.
        if *action == "attack"
            && let Some(hold) = next.hold
        {
            self.holds.insert(index, hold);
        }
        if params.iter().any(|(key, _)| *key == "after") {
            return Ok(());
        }
        // Removing a variable or observation can expose an automatic follow-up
        // *later* than ordinary completion. A positive delay cannot undo that.
        let state = &trial.execution.state;
        let owner = state.active_actor_index;
        let now = state.current_time_us;
        let full = crate::characters::source_choices::completion_deadline(
            &state.actors[owner],
            now,
            trial.request.uses_source_timing(),
        );
        if full <= now && trial.next_input_deadline(owner, Some(next), full)? > now {
            self.after_completion.insert(index);
        }
        Ok(())
    }
}

enum ConcreteInput {
    Action {
        actor: String,
        button: String,
        params: Vec<Parameter>,
    },
    Text(String),
    Wait(u64),
    WaitUntil(u64),
}

enum Parameter {
    Text(String),
    Time(&'static str, u64),
}

fn parameters(params: &[Parameter], time: impl Fn(u64) -> String) -> String {
    let mut text = String::new();
    for (index, param) in params.iter().enumerate() {
        text.push(if index == 0 { '[' } else { ',' });
        match param {
            Parameter::Text(value) => text.push_str(value),
            Parameter::Time(key, us) => write!(text, "{key}={}", time(*us)).unwrap(),
        }
    }
    if !text.is_empty() {
        text.push(']');
    }
    text
}

fn duration(value_us: u64) -> String {
    for (unit, divisor) in [("s", 1_000_000), ("ms", 1_000), ("us", 1)] {
        if value_us.is_multiple_of(divisor) {
            return format!("{}{unit}", value_us / divisor);
        }
    }
    unreachable!("microseconds are integral")
}

fn coalesce_waits(steps: Vec<Step>) -> Result<Vec<Step>, String> {
    let mut compact: Vec<Step> = Vec::new();
    for step in steps {
        if let ConcreteInput::Wait(next) = &step.input
            && let Some(Step {
                input: ConcreteInput::Wait(previous),
                ..
            }) = compact.last_mut()
        {
            *previous = previous.checked_add(*next).ok_or("Wait overflow.")?;
            continue;
        }
        compact.push(step);
    }
    Ok(compact)
}

fn actions<'a>(
    statements: &'a [Statement],
    found: &mut BTreeMap<usize, (&'a str, &'a ActionInvocation)>,
) {
    for statement in statements {
        match &statement.kind {
            StatementKind::ActionList { actor, actions } => {
                for action in actions {
                    found.insert(action.loc.offset, (actor, action));
                }
            }
            StatementKind::If {
                then_branch,
                else_branch,
                ..
            } => {
                actions(then_branch, found);
                if let Some(branch) = else_branch {
                    actions(branch, found);
                }
            }
            StatementKind::While { body, .. } | StatementKind::Repeat { body, .. } => {
                actions(body, found)
            }
            StatementKind::For(loop_) => actions(&loop_.body, found),
            StatementKind::RangeFor(loop_) => actions(&loop_.body, found),
            _ => {}
        }
    }
}

fn ratio(value: crate::formula::Ratio) -> String {
    if value.denominator == 1 {
        value.numerator.to_string()
    } else {
        format!("{}/{}", value.numerator, value.denominator)
    }
}

fn concrete_action(
    program: &PreparedSourceScenario,
    execution: &SourceScenarioReport,
    actor: &str,
    action: &str,
    index: usize,
    after_us: Option<u64>,
    held_opener: Option<&GameHoldInput>,
) -> Result<ConcreteInput, String> {
    use Parameter::{Text, Time};
    let request = &execution.request;
    let mut params = Vec::new();
    if let Some(target) = request.aim_targets.get(&index) {
        params.push(Text(format!("target=t{target}")));
    }
    if let Some(offset) = after_us {
        params.push(Time("after", offset));
    }
    if let Some(hold) = request.hold_inputs.get(&index).or(held_opener) {
        params.push(Time("hold", hold.duration_us));
        if hold.moving {
            params.push(Text("moving=true".into()));
        }
        if let Some(stocks) = hold.reserved_stocks {
            params.push(Text(format!("stocks={stocks}")));
        }
    }
    if request.approach_inputs.contains(&index) {
        params.push(Text("approach=true".into()));
    }
    if let Some(direction) = request.dash_directions.get(&index) {
        params.push(Text(format!(
            "back={}",
            *direction == GameDashDirection::Back
        )));
    }
    if matches!(
        request.actions[index],
        GameActionCommand::PlayerInput {
            critical_success: true,
            ..
        }
    ) {
        params.push(Text("critical=true".into()));
    }
    if request.parry_events.iter().any(|event| {
        matches!(
            event, GameActorParryEvent::AfterAction { command_index } if *command_index == index
        )
    }) {
        params.push(Text("parry=true".into()));
    }
    if let Some(plunge) = request.plunge_inputs.get(&index) {
        params.push(Time("airtime", plunge.landing_delay_us));
        params.push(Text(format!(
            "height_bonus%={}",
            ratio(plunge.height_bonus)
        )));
    }
    if let Some(branch) = request.branch_inputs.get(&index) {
        params.push(Text(format!("launchable={}", branch.can_be_launched)));
        params.push(Time("landing", branch.landing_delay_us));
        params.push(Text(format!(
            "height_bonus%={}",
            ratio(branch.height_bonus)
        )));
    }
    if let Some(sync) = request.linko_sync_inputs.get(&index) {
        let names = sync
            .iter()
            .map(|actor| {
                actor.map_or("xiaozhen", |actor| {
                    program.config.actors[actor].name.as_str()
                })
            })
            .collect::<Vec<_>>()
            .join(",");
        params.push(Text(format!(
            "sync={}",
            serde_json::to_string(&names).map_err(|e| e.to_string())?
        )));
    }
    Ok(ConcreteInput::Action {
        actor: actor.into(),
        button: action.into(),
        params,
    })
}

fn plan(
    program: &PreparedSourceScenario,
    execution: &SourceScenarioReport,
    captured: &CapturedInputs,
) -> Result<Vec<Step>, String> {
    let mut authored = BTreeMap::new();
    actions(&program.config.rotation, &mut authored);
    let mut steps = Vec::new();
    let mut pending_tail = false;
    for occurrence in &execution.occurrences {
        let loc = occurrence.loc.clone();
        let mut observe_completion = captured.after_completion.contains(&occurrence.index)
            && matches!(
                steps.last(),
                Some(Step {
                    input: ConcreteInput::Action { .. },
                    ..
                })
            );
        let mut push = |input, at_us, press_us| {
            steps.push(Step {
                input,
                observe_completion: std::mem::take(&mut observe_completion),
                at_us,
                press_us,
                delay_us: 0,
                loc: loc.clone(),
            })
        };
        match occurrence.kind {
            SourceOccurrenceKind::Delay => {}
            SourceOccurrenceKind::Action => {
                let &(actor, action) = authored
                    .get(&loc.offset)
                    .ok_or("Flattening lost a source action identity.")?;
                let commands = &occurrence.command_indices;
                let Some(&first) = commands.first() else {
                    // The time/defeat boundary can truncate the delay before a
                    // selected input. Do not invent a press which never happened.
                    pending_tail = true;
                    continue;
                };
                let last = *commands.last().expect("nonempty commands");
                let first_press = if action.action != "swap"
                    && matches!(
                        execution.request.actions[first],
                        GameActionCommand::SwitchActor { .. }
                    ) {
                    let time = execution.request.actions[first].timestamp_us();
                    push(
                        concrete_action(
                            program,
                            execution,
                            actor,
                            "swap",
                            first,
                            occurrence.after_us,
                            None,
                        )?,
                        time,
                        Some(time),
                    );
                    // A relaxed implicit switch can require several attempts.
                    // Its retries still belong to the same switch press.
                    let Some(&press) = commands.iter().find(|&&index| {
                        !matches!(
                            execution.request.actions[index],
                            GameActionCommand::SwitchActor { .. }
                        )
                    }) else {
                        pending_tail = !execution
                            .request
                            .rotation_blocks
                            .get(&last)
                            .is_some_and(|b| b.skipped);
                        continue;
                    };
                    press
                } else {
                    first
                };
                let time = execution.request.actions[first_press].timestamp_us();
                // Several native stages of a held opener belong to one public press.
                push(
                    concrete_action(
                        program,
                        execution,
                        actor,
                        &action.action,
                        last,
                        if first_press == first {
                            occurrence.after_us
                        } else {
                            None
                        },
                        captured.holds.get(&occurrence.index),
                    )?,
                    time,
                    Some(time),
                );
            }
            SourceOccurrenceKind::Wait | SourceOccurrenceKind::WaitUntil => {
                let &index = occurrence
                    .command_indices
                    .first()
                    .ok_or("Missing authored wait command.")?;
                let GameActionCommand::Wait {
                    timestamp_us,
                    duration_us,
                } = execution.request.actions[index]
                else {
                    return Err("Invalid authored wait command.".into());
                };
                let input = if occurrence.kind == SourceOccurrenceKind::WaitUntil {
                    ConcreteInput::WaitUntil(
                        *captured
                            .wait_deadlines_us
                            .get(&occurrence.index)
                            .ok_or("Missing concrete wait deadline.")?,
                    )
                } else {
                    ConcreteInput::Wait(duration_us)
                };
                push(input, timestamp_us, None);
            }
            SourceOccurrenceKind::WaitForEnergy => {
                let threshold = captured
                    .energy_thresholds
                    .get(&occurrence.index)
                    .copied()
                    .ok_or("Missing concrete energy threshold.")?;
                push(
                    ConcreteInput::Text(format!("wait_for_energy({threshold});")),
                    occurrence.started_us,
                    None,
                );
            }
            _ => {
                let &index = occurrence
                    .command_indices
                    .first()
                    .ok_or("Missing state-write command.")?;
                let command = &execution.request.actions[index];
                let text = match command {
                    GameActionCommand::SetCycleEnergy {
                        actor_index,
                        energy,
                        ..
                    } => format!(
                        "set {}.res.cycle = {energy};",
                        program.config.actors[*actor_index].name
                    ),
                    GameActionCommand::SetMenacingGaze { stacks, .. } => {
                        format!("set shinku.res.menacing_gaze = {stacks};")
                    }
                    GameActionCommand::TargetGauge {
                        target_index,
                        gauge,
                        ..
                    } => format!(
                        "set target.t{target_index}.break_gauge = {};",
                        ratio(*gauge)
                    ),
                    _ => return Err("Invalid state-write command.".into()),
                };
                push(ConcreteInput::Text(text), command.timestamp_us(), None);
            }
        }
    }
    if pending_tail {
        let last = execution
            .occurrences
            .last()
            .ok_or("Missing pending input.")?;
        steps.push(Step {
            input: ConcreteInput::WaitUntil(execution.report.absolute_elapsed_us),
            observe_completion: false,
            at_us: execution.report.absolute_elapsed_us,
            press_us: None,
            delay_us: 0,
            loc: last.loc.clone(),
        });
    }
    coalesce_waits(steps)
}

fn render(setup: &str, steps: &[Step], timing_comments: bool) -> Result<String, String> {
    let mut text = setup.to_owned();
    if text.len() > MAX_SOURCE_BYTES {
        return Err("Flattened script exceeds the 4 MiB source limit.".into());
    }
    for step in steps {
        if timing_comments {
            writeln!(
                text,
                "# at={}us; source {}:{}",
                step.at_us, step.loc.line, step.loc.column
            )
            .unwrap();
        }
        if step.observe_completion {
            // Observe ordinary completion without adding a wait command.
            text.push_str(".time;\n");
        }
        if step.delay_us != 0 {
            writeln!(text, "delay({});", duration(step.delay_us)).unwrap();
        }
        match &step.input {
            ConcreteInput::Action {
                actor,
                button,
                params,
            } => writeln!(
                text,
                "{actor} {button}{};",
                parameters(params, |us| format!("{us}us"))
            ),
            ConcreteInput::Text(input) => writeln!(text, "{input}"),
            ConcreteInput::Wait(value) => writeln!(text, "wait({});", duration(*value)),
            ConcreteInput::WaitUntil(value) => writeln!(text, "wait_until({});", duration(*value)),
        }
        .unwrap();
        if text.len() > MAX_SOURCE_BYTES {
            return Err("Flattened script exceeds the 4 MiB source limit.".into());
        }
    }
    Ok(text)
}

fn prepared(
    source: &str,
    program: &PreparedSourceScenario,
) -> Result<PreparedSourceScenario, String> {
    PreparedSourceScenario::new(source, program.source_limits, &program.limits)
        .map_err(|diagnostics| format!("Flattened script does not compile: {diagnostics:?}"))
}

impl PreparedSourceScenario {
    /// Export a verified rotation, optionally annotating inputs with time/source comments.
    pub fn flatten(&self, seed: u64, timing_comments: bool) -> Result<FlattenedScript, String> {
        if seed > crate::MAX_SAFE_INTEGER {
            return Err("Seed must be a nonnegative safe integer.".into());
        }
        let mut captured = CapturedInputs::default();
        let (trial, checkpoint) = self.execute_trial_with_hook(
            seed,
            None,
            Recording::Sample,
            &[],
            |_| Ok(false),
            |trial, occurrence| captured.record(trial, occurrence),
        )?;
        let original = self.finish_sample(seed, trial, checkpoint)?.execution;
        if !original.report.invariants_passed {
            return Err("Cannot flatten a run with failed combat invariants.".into());
        }
        if (!original.report.success || !original.report.execution_completed)
            && original.report.rejected_action.is_none()
        {
            return Err(format!(
                "Cannot flatten a source-only or incomplete failure without changing its behavior: {}",
                original
                    .diagnostic
                    .as_ref()
                    .map_or("unknown failure", |d| d.message.as_str())
            ));
        }
        let script = crate::dsl::parse_nte(&self.source).map_err(|e| e.to_string())?;
        let header = format!(
            "# Concrete seeded rotation; verified against the original on this engine.\n\
             # engine={} source={} seed={seed}\n",
            ntesim_contracts::ENGINE_SOURCE_SHA256,
            ntesim_contracts::sha256(self.source.as_bytes())
        );
        let setup = header
            + &setup::render(
                &script,
                &self.config.constants,
                self.config
                    .rotation
                    .first()
                    .map(|statement| statement.loc.offset),
                seed,
            )?;
        let mut steps = plan(self, &original, &captured)?;
        let candidate = prepared(&render(&setup, &steps, timing_comments)?, self)?;
        let mut cursor = 0;
        candidate.execute_trial_with_hook(seed, None, Recording::Sample, &[], |_| Ok(false),
            |trial, occurrence| {
                let step = steps.get_mut(cursor).ok_or("Flatten alignment produced an extra input.")?;
                cursor += 1;
                if let Some(expected) = step.press_us {
                    let Input::Action { actor, action, params } = &occurrence.input else {
                        return Err("Flatten alignment expected a player input.".into());
                    };
                    if params.iter().any(|(key, _)| *key == "after") {
                        return Ok(());
                    }
                    let options = &trial.program.config.options;
                    let active = &trial.program.config.actors[trial.execution.state.active_actor_index].name;
                    let global = if trial.last_press_us.is_none() { 0 }
                        else if *action == "swap" || *actor != active { options.swap_delay_us }
                        else { options.input_delay_us };
                    let base = trial.execution.state.current_time_us.checked_add(global).ok_or("Input time overflow.")?;
                    let delay = expected.checked_sub(base).ok_or_else(|| format!(
                        "Cannot represent input at {expected}us: its linear boundary is {base}us (source {}).", step.loc
                    ))?;
                    trial.pending_delay_us = delay;
                    step.delay_us = delay;
                }
                Ok(())
            }
        )?;
        let source = render(&setup, &steps, timing_comments)?;
        // This final execution has no timing hook or privileged admission path.
        let rerun = prepared(&source, self)?.run(seed)?;
        verify(&original, &rerun)?;
        Ok(FlattenedScript {
            verification: FlattenVerification {
                verified: true,
                source_sha256: ntesim_contracts::sha256(self.source.as_bytes()),
                flattened_sha256: ntesim_contracts::sha256(source.as_bytes()),
                engine_source_sha256: ntesim_contracts::ENGINE_SOURCE_SHA256,
                seed,
                success: original.report.success,
                execution_completed: original.report.execution_completed,
                absolute_elapsed_us: original.report.absolute_elapsed_us,
                relative_elapsed_us: original.report.relative_elapsed_us,
                commands: original.request.actions.len(),
            },
            source,
            initial_actor: self.config.actors[self.config.active_actor_index]
                .name
                .clone(),
            steps,
        })
    }
}

#[cfg(test)]
mod tests;
