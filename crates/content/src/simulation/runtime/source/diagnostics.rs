//! Preserve structured causes and dynamic occurrence identity without parsing messages.
use super::super::stopping::combat_seconds;
use super::*;
use crate::simulation::{ExactFraction, GameAdmissionReason, SourceFailureContext};

fn amount(value: ExactFraction) -> String {
    if value.denominator == 1 {
        value.numerator.to_string()
    } else {
        format!("{}/{}", value.numerator, value.denominator)
    }
}

impl Trial<'_> {
    pub(super) fn end_rotation(&mut self) {
        self.request.source_exhausted = true;
        if self.request.stop == crate::simulation::GameStopPolicy::Time {
            let elapsed = self.execution.state.mode_clock.relative_us();
            let duration = self.request.relative_duration_us;
            self.fail(Diagnostic {
                code: DiagnosticCode::RotationEnded,
                loc: self.occurrences.last().map_or_else(
                    || self.program.options_location.clone(),
                    |last| last.loc.clone(),
                ),
                message: format!(
                    "Rotation ended at {}s of {}s on the relative clock ({}s remaining). Extend the rotation, add an explicit wait or use stop=victory.",
                    combat_seconds(elapsed),
                    combat_seconds(duration),
                    combat_seconds(duration - elapsed),
                ),
            });
        }
    }

    pub(super) fn combat_time(&self, absolute: u64) -> String {
        let time = combat_seconds(absolute);
        let relative = self.execution.state.mode_clock.relative_us();
        if relative == absolute {
            format!("{time}s")
        } else {
            format!("{time}s absolute ({}s relative)", combat_seconds(relative))
        }
    }

    pub(super) fn describe_rejection(&mut self, actor: usize, action: &str, loc: &SourceLocation) {
        let rejected = self
            .execution
            .rejected_action
            .as_ref()
            .expect("rejected input");
        // A rejected switch names the intended incoming actor in the script.
        let actor = &self.program.config.actors[actor].name;
        let clock = self.combat_time(rejected.time_us);
        let detail = self.rejection_detail();
        self.diagnostic = Some(Diagnostic {
            code: DiagnosticCode::Admission,
            message: format!("{actor} {action} failed at {clock}. {detail}"),
            loc: loc.clone(),
        });
    }

    pub(super) fn rejection_detail(&self) -> String {
        let rejected = self
            .execution
            .rejected_action
            .as_ref()
            .expect("rejected input");
        match rejected.reason {
            GameAdmissionReason::Cooldown { until_us } => format!(
                "On cooldown for another {}s.",
                combat_seconds(until_us.saturating_sub(rejected.time_us))
            ),
            GameAdmissionReason::Recovery { until_us } => format!(
                "Input locked for another {}s.",
                combat_seconds(until_us.saturating_sub(rejected.time_us))
            ),
            GameAdmissionReason::Energy {
                required,
                available,
            } => format!(
                "Insufficient energy. {available} available, {required} required ({} missing).",
                required.saturating_sub(available)
            ),
            GameAdmissionReason::Stamina {
                required,
                available,
            } => {
                let deficit = required
                    .sub(available)
                    .map(|v| format!(" ({} missing)", amount(v)))
                    .unwrap_or_default();
                format!(
                    "Insufficient stamina. {} available, {} required{deficit}.",
                    amount(available),
                    amount(required)
                )
            }
            _ => self
                .execution
                .halt_diagnostic
                .clone()
                .unwrap_or_else(|| "Input rejected.".into()),
        }
    }

    pub(super) fn retain_source_halt(&mut self) {
        // Native execution reproduces both outcomes from the committed prefix.
        if self.execution.rejected_action.is_some() || self.execution.party_defeated {
            return;
        }
        let Some(diagnostic) = self.diagnostic.clone() else {
            return;
        };
        let halt = crate::simulation::GameSourceHalt {
            time_us: self.execution.state.current_time_us,
            kind: if let Some(crate::simulation::GameExecutionLimit::EventCount { limit }) =
                self.execution.limit_reached
            {
                crate::simulation::GameSourceHaltKind::EventLimit { limit }
            } else if let Some(crate::simulation::GameExecutionLimit::AbsoluteTime { limit_us }) =
                self.execution.limit_reached
            {
                crate::simulation::GameSourceHaltKind::AbsoluteLimit { limit_us }
            } else if self.execution.success {
                crate::simulation::GameSourceHaltKind::Pending
            } else {
                crate::simulation::GameSourceHaltKind::Failed
            },
            diagnostic,
            context: self.failure_context().expect("source diagnostic"),
        };
        if self.execution.limit_reached.is_none() {
            self.execution.apply_source_halt(&halt);
        }
        self.request.source_halt = Some(halt);
    }

    pub(super) fn ensure_failure_diagnostic(&mut self) {
        if self.diagnostic.is_some()
            || (self.execution.success && self.execution.execution_completed)
        {
            return;
        }
        let code = if self.execution.rejected_action.is_some() {
            DiagnosticCode::Admission
        } else if self.execution.party_defeated {
            DiagnosticCode::Evaluation
        } else if matches!(
            self.execution.limit_reached,
            Some(crate::simulation::GameExecutionLimit::EventCount { .. })
        ) {
            DiagnosticCode::EventLimit
        } else if matches!(
            self.execution.limit_reached,
            Some(crate::simulation::GameExecutionLimit::AbsoluteTime { .. })
        ) || self.request.stop == crate::simulation::GameStopPolicy::Victory
        {
            DiagnosticCode::Horizon
        } else {
            self.failure_code.clone()
        };
        let loc = self
            .current_occurrence
            .as_ref()
            .or_else(|| self.occurrences.last())
            .filter(|record| record.completed_us.is_none())
            .map_or(&self.program.options_location, |record| &record.loc)
            .clone();
        self.diagnostic = Some(Diagnostic {
            code,
            message: self
                .execution
                .halt_diagnostic
                .clone()
                .unwrap_or_else(|| "Source input did not complete.".into()),
            loc,
        });
    }

    pub(super) fn failure_context(&self) -> Option<SourceFailureContext> {
        self.diagnostic.as_ref()?;
        let command_index = self
            .execution
            .rejected_action
            .as_ref()
            .map(|rejected| rejected.command_index);
        let occurrence_index = command_index
            .and_then(|index| {
                self.occurrences
                    .iter()
                    .find(|record| record.command_indices.contains(&index))
            })
            .or_else(|| {
                self.occurrences
                    .last()
                    .filter(|record| record.completed_us.is_none())
            })
            .map_or(self.occurrences.len(), |record| record.index);
        Some(SourceFailureContext {
            occurrence_index,
            command_index,
        })
    }
}
