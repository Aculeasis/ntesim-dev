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
        followup: &FollowupAction<'a>,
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
        let mut probe = Vec::new();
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
                                read_target_hp: &self.read_target_hp,
                                state: &self.execution.state,
                                request: &self.request,
                                actors: &self.program.config.actors,
                                options: &self.program.config.options,
                            };
                            match &guarded {
                                Some(guarded) => self.guarded_deadline(
                                    actor, guarded, rotation, &host, full, &mut probe,
                                )?,
                                None => following.as_ref().map_or(Ok(full), |action| {
                                    self.followup_deadline(actor, action, rotation, &host, full)
                                })?,
                            }
                        }
                    }
                }
            };
            let startup_deadline =
                crate::gear::arc::Arc::startup_recovery_deadline(runtime, now).unwrap_or(now);
            let released = crate::simulation::pause::player_input_deadline(
                &self.execution.state,
                deadline.max(startup_deadline),
            )?;
            if released <= now {
                break;
            }
            // An actual event or a release permits a new choice at an open
            // gate even if it coincides with a speculative probe.
            let event = self
                .execution
                .queue
                .peek()
                .map(|event| event.time_us.max(now));
            if released != deadline || event.is_some_and(|at| at <= released) {
                probe.clear();
            }
            let next = event.map_or(released, |at| at.min(released));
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

    fn followup_deadline<'a>(
        &self,
        actor: usize,
        action: &FollowupAction<'a>,
        rotation: &Rotation<'a>,
        host: &Observation<'_>,
        full: u64,
    ) -> Result<u64, String> {
        let owner = self.program.config.actors[actor].name.as_str();
        self.next_input_deadline(
            actor,
            NextAction::from_followup(owner, action, rotation, host),
            full,
        )
    }

    fn guarded_deadline<'a>(
        &self,
        actor: usize,
        guarded: &ConditionalFollowup<'a>,
        rotation: &Rotation<'a>,
        host: &Observation<'_>,
        full: u64,
        probe: &mut Vec<usize>,
    ) -> Result<u64, String> {
        let now = self.execution.state.current_time_us;
        let release = crate::simulation::pause::player_input_deadline(&self.execution.state, 0)?;
        if release > now {
            probe.clear();
            return Ok(release);
        }
        let mut pending = if full <= now { u64::MAX } else { full };
        let mut open = full <= now || !guarded.probes.is_empty();
        // Branches can reach the same button through different sites or scopes.
        // Re-evaluate the parameters, but share identical recovery queries only
        // within this observation. The next event may change any opening.
        let owner = self.program.config.actors[actor].name.as_str();
        let mut swap = None;
        let mut previous = None;
        let mut gate = |action: &FollowupAction<'a>| {
            let Some(next) = NextAction::from_followup(owner, action, rotation, host) else {
                return full;
            };
            let resolve = || {
                self.next_input_deadline(actor, Some(next), full)
                    .unwrap_or(full)
            };
            if next.actor != owner {
                return *swap.get_or_insert_with(resolve);
            }
            let key = (next.name, next.hold, next.direction);
            if let Some((last, at)) = previous
                && last == key
            {
                return at;
            }
            let at = resolve();
            previous = Some((key, at));
            at
        };
        for action in &guarded.actions {
            let deadline = gate(action);
            if deadline > now {
                pending = pending.min(deadline);
            } else {
                open = true;
            }
        }
        // A selected path cut off during speculation gets a fresh pass.
        // Its actual scoped deadline can be absent from the precomputed set.
        if open {
            let selected = guarded.selected(rotation, host, |action| {
                (gate(action), action.action.loc.offset)
            });
            match selected {
                Some((deadline, _)) if deadline > now => pending = pending.min(deadline),
                Some((deadline, site))
                    if probe.is_empty() || (deadline == now && probe.contains(&site)) =>
                {
                    return Ok(deadline);
                }
                None if full <= now => return Ok(full),
                _ => {}
            }
        }
        probe.clear();
        let proven = pending;
        for (&site, action) in &guarded.probes {
            let mut consider = |at: u64| {
                if now < at && at < proven && at <= pending {
                    if at < pending {
                        probe.clear();
                        pending = at;
                    }
                    probe.push(site);
                }
            };
            consider(gate(action));
            // An unvisited counter can change which form of a button is
            // selected. Check the owner's other openings, without admitting
            // any input or assuming a value for its parameters.
            if action.actor == self.program.config.actors[actor].name {
                self.probe_variants(actor, action, consider);
            }
        }
        Ok(pending)
    }

    fn probe_variants(
        &self,
        actor: usize,
        action: &FollowupAction<'_>,
        mut consider: impl FnMut(u64),
    ) {
        let name = &action.action.action;
        for (parameter, _) in &action.action.params {
            let alternative = match parameter.as_str() {
                "hold" => self.input_window(actor, SourceActionWindow::Hold).ok(),
                "back" => self
                    .input_recovery(actor, name, None, Some(GameDashDirection::Back))
                    .ok()
                    .flatten(),
                _ => continue,
            };
            if let Some(at) = alternative {
                consider(at);
            }
            if let Ok(Some(at)) = self.input_recovery(actor, name, None, None) {
                consider(at);
            }
        }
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
        let (ability, hold) = match &descriptor.command {
            GameActionCommand::InvokeAbility { .. } => {
                let Ok(Some(selected)) = crate::registry::source_ability(
                    &self.request,
                    &self.request.actors[actor],
                    runtime,
                    &descriptor.command,
                    now,
                ) else {
                    return Ok(None);
                };
                (selected.ability_id, hold)
            }
            GameActionCommand::PlayerInput {
                input: PlayerInput::Jump,
                ..
            } => ("jump", None),
            GameActionCommand::PlayerInput {
                input: PlayerInput::Dash,
                ..
            } => ("dash", None),
            GameActionCommand::PlayerInput {
                input: PlayerInput::Special,
                ..
            } => ("special", None),
            GameActionCommand::SwitchActor { .. } => ("switch_actor", None),
            _ => return Ok(None),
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
        )?;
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
