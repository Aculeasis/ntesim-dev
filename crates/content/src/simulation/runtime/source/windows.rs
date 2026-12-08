//! Yield to the author at an existing owner input gate, without admitting it.
use super::{Trial, observation::Observation};
use crate::dsl::{
    action_parameters::{boolean, stocks},
    live::{ConditionalFollowup, FollowupAction, Rotation},
    options::RotationTiming,
};
use crate::simulation::{
    GameActionCommand, GameDashDirection, GameHoldInput, PlayerInput, SourceActionWindow,
};

#[derive(Clone, Copy)]
pub(super) struct NextAction<'a> {
    pub(super) actor: &'a str,
    pub(super) name: &'a str,
    pub(super) hold: Option<GameHoldInput>,
    pub(super) direction: Option<GameDashDirection>,
}

pub(super) enum Continuation<'r, 'a> {
    Authored(&'r Rotation<'a>),
    Known(NextAction<'a>),
    Recovery,
}

impl<'a> NextAction<'a> {
    fn from_followup(
        current_owner: &str,
        followup: FollowupAction<'a>,
        rotation: &Rotation<'a>,
        host: &Observation<'_>,
    ) -> Option<Self> {
        let actor = followup.actor;
        if current_owner != actor {
            return Some(Self {
                actor,
                name: "swap",
                hold: None,
                direction: None,
            });
        }
        let params = followup.parameter_values(rotation, host, |name| {
            matches!(name, "hold" | "moving" | "stocks" | "back")
        })?;
        let value = |key| {
            params
                .iter()
                .find_map(|(name, value)| (*name == key).then_some(value))
        };
        let hold = match value("hold") {
            Some(duration) => Some(GameHoldInput {
                duration_us: duration.number().ok()?.to_microseconds().ok()?,
                moving: value("moving")
                    .map(|value| boolean(value, "moving"))
                    .transpose()
                    .ok()?
                    .unwrap_or(false),
                reserved_stocks: value("stocks").map(stocks).transpose().ok()?,
            }),
            None => None,
        };
        let direction = match value("back") {
            Some(value) if boolean(value, "back").ok()? => Some(GameDashDirection::Back),
            _ => None,
        };
        Some(Self {
            actor,
            name: &followup.action.action,
            hold,
            direction,
        })
    }
}

impl Trial<'_> {
    pub(super) fn advance_action_window(
        &mut self,
        actor: usize,
        window: Option<SourceActionWindow>,
        continuation: Continuation<'_, '_>,
    ) -> Result<(), String> {
        let continuation = match self.program.config.options.rotation_timing {
            RotationTiming::Normal => continuation,
            RotationTiming::FullRecovery => Continuation::Recovery,
        };
        let current_owner = self.program.config.actors[actor].name.as_str();
        let (following, guarded) = match &continuation {
            Continuation::Authored(rotation) if window.is_none() => {
                if let Some(action) = rotation.following_action() {
                    (Some(action), None)
                } else {
                    (None, rotation.conditional_followup())
                }
            }
            _ => (None, None),
        };
        while self.execution.success && self.execution.execution_completed {
            if self.execution.all_targets_defeated() || self.time_completed() {
                break;
            }
            let now = self.execution.state.current_time_us;
            let runtime = &self.execution.state.actors[actor];
            if runtime.hp == 0 {
                break;
            }
            let deadline = match window {
                Some(window) => self.input_window(actor, window)?,
                None => {
                    let full = crate::characters::source_choices::completion_deadline(
                        runtime,
                        now,
                        self.request.uses_source_timing(),
                    );
                    match &continuation {
                        Continuation::Recovery => full,
                        Continuation::Known(action) => {
                            self.next_input_deadline(actor, Some(*action), full)?
                        }
                        Continuation::Authored(rotation) => {
                            let host = Observation {
                                state: &self.execution.state,
                                request: &self.request,
                                actors: &self.program.config.actors,
                                options: &self.program.config.options,
                            };
                            let deadline = |action| {
                                self.next_input_deadline(
                                    actor,
                                    NextAction::from_followup(
                                        current_owner,
                                        action,
                                        rotation,
                                        &host,
                                    ),
                                    full,
                                )
                            };
                            match &guarded {
                                Some(guarded) => {
                                    self.guarded_deadline(guarded, rotation, &host, full, deadline)?
                                }
                                None => following.map_or(Ok(full), deadline)?,
                            }
                        }
                    }
                }
            };
            let startup_deadline =
                crate::gear::arc::Arc::startup_recovery_deadline(runtime, now).unwrap_or(now);
            let deadline = crate::simulation::pause::player_input_deadline(
                &self.execution.state,
                deadline.max(startup_deadline),
            )?;
            if deadline <= now {
                break;
            }
            // A contact can add hitlag or an interruption can end recovery.
            // Recompute only after actual queued events or the native gate.
            let next = self
                .execution
                .queue
                .peek()
                .map_or(deadline, |event| event.time_us.max(now).min(deadline));
            self.advance(next)?;
        }
        Ok(())
    }

    fn next_input_deadline(
        &self,
        actor: usize,
        action: Option<NextAction<'_>>,
        full: u64,
    ) -> Result<u64, String> {
        let Some(action) = action else {
            return Ok(full);
        };
        let current_owner = &self.program.config.actors[actor].name;
        if action.actor != current_owner {
            return Ok(self
                .input_recovery(actor, "swap", None, None)?
                .unwrap_or(full));
        }
        if action.name == "swap" {
            return Ok(full);
        }
        Ok(self
            .input_recovery(actor, action.name, action.hold, action.direction)?
            .unwrap_or(full))
    }

    fn guarded_deadline<'a>(
        &self,
        guarded: &ConditionalFollowup<'a>,
        rotation: &Rotation<'a>,
        host: &Observation<'_>,
        full: u64,
        input_deadline: impl Fn(FollowupAction<'a>) -> Result<u64, String>,
    ) -> Result<u64, String> {
        let now = self.execution.state.current_time_us;
        let release = crate::simulation::pause::player_input_deadline(&self.execution.state, 0)?;
        if release > now {
            return Ok(release);
        }
        let mut pending = if full <= now { u64::MAX } else { full };
        let mut selected = None;
        let mut selection =
            || *selected.get_or_insert_with(|| guarded.selected_index(rotation, host));
        for (index, &action) in guarded.actions.iter().enumerate() {
            let deadline = input_deadline(action).unwrap_or(full);
            if deadline > now {
                pending = pending.min(deadline);
            } else if selection() == Some(index) {
                return Ok(deadline);
            }
        }
        // A selected future gate is already included in pending. Completion is
        // the only open choice that has no candidate in the loop.
        Ok(if full <= now && selection().is_none() {
            full
        } else {
            pending
        })
    }

    fn input_window(&self, actor: usize, window: SourceActionWindow) -> Result<u64, String> {
        let runtime = &self.execution.state.actors[actor];
        let now = self.execution.state.current_time_us;
        if window == SourceActionWindow::Hold {
            return match crate::registry::held_input_window(&self.request, runtime, now) {
                // A forced release can remove the producer before its gate.
                Err(_) if runtime.locked_until_us <= now => Ok(now),
                result => result,
            };
        }
        let owner = &self.program.config.actors[actor];
        if !owner.projection.public_actions.contains_key(window.label()) {
            return Err(format!(
                "Unsupported {} input window for {}.",
                window.label(),
                owner.name
            ));
        }
        Ok(self
            .input_recovery(actor, window.label(), None, None)?
            .unwrap_or(runtime.locked_until_us))
    }

    fn input_recovery(
        &self,
        actor: usize,
        action: &str,
        hold: Option<GameHoldInput>,
        direction: Option<GameDashDirection>,
    ) -> Result<Option<u64>, String> {
        let runtime = &self.execution.state.actors[actor];
        let now = self.execution.state.current_time_us;
        let owner = &self.program.config.actors[actor];
        let Some(descriptor) = owner.projection.public_actions.get(action) else {
            return Ok(None);
        };
        // A plunge can share the Melee ability ID with a grounded combo.
        // Its landing input has no bound transition to the next ground section.
        if action == "plunge" {
            return Ok(Some(runtime.locked_until_us));
        }
        let mut candidate = descriptor.command.clone();
        candidate.set_timestamp_us(self.execution.state.current_time_us);
        let Ok(command) = crate::registry::source_command(
            &self.request,
            &self.request.actors[actor],
            runtime,
            candidate,
        ) else {
            return Ok(None);
        };
        let ability = match &command {
            GameActionCommand::InvokeAbility { ability_id, .. } => ability_id.as_str(),
            GameActionCommand::PlayerInput {
                input: PlayerInput::Jump,
                ..
            } => "jump",
            GameActionCommand::PlayerInput {
                input: PlayerInput::Dash,
                ..
            } => "dash",
            GameActionCommand::PlayerInput {
                input: PlayerInput::Special,
                ..
            } => "special",
            GameActionCommand::SwitchActor { .. } => "switch_actor",
            _ => return Ok(None),
        };
        let hold = match command {
            GameActionCommand::InvokeAbility { .. } => hold,
            _ => None,
        };
        let gate = crate::registry::input_recovery(
            &self.request,
            &self.request.actors[actor],
            runtime,
            &crate::runtime_api::RecoveryInput {
                ability,
                hold,
                direction,
            },
            now,
            crate::runtime_api::RecoveryPhase::Lookahead,
        )?
        .map(|(deadline, _)| deadline);
        if ability == "switch_actor" {
            Ok(Some(
                gate.unwrap_or(runtime.locked_until_us)
                    .max(runtime.switch_action_locked_until_us),
            ))
        } else {
            Ok(gate)
        }
    }
}
