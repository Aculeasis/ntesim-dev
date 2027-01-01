//! Predict automatic follow-ups. Exact presses go directly to timed admission.
use super::{Trial, observation::Observation};
use crate::dsl::{
    action_parameters::{boolean, stocks},
    live::{ConditionalFollowup, FollowupAction, Rotation},
};
use crate::simulation::{GameActionCommand, GameDashDirection, GameHoldInput, PlayerInput};

#[derive(Clone, Copy)]
pub(super) struct NextAction<'a> {
    pub(super) actor: &'a str,
    pub(super) name: &'a str,
    pub(super) hold: Option<GameHoldInput>,
    pub(super) approach: bool,
    pub(super) direction: Option<GameDashDirection>,
}

pub(super) enum Continuation<'r, 'a> {
    Authored(&'r Rotation<'a>),
    Known(NextAction<'a>),
    HeldOpener(&'r mut Rotation<'a>),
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
                approach: false,
                direction: None,
            });
        }
        let params = followup.parameter_values(rotation, host, |name| {
            matches!(name, "hold" | "moving" | "stocks" | "back" | "approach")
        })?;
        Self::from_parameters(actor, &followup.action.action, &params)
    }

    pub(super) fn from_parameters(
        actor: &'a str,
        name: &'a str,
        params: &[(&str, super::Value)],
    ) -> Option<Self> {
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
        let approach = value("approach")
            .map(|value| boolean(value, "approach"))
            .transpose()
            .ok()?
            .unwrap_or(false);
        Some(Self {
            actor,
            approach,
            name,
            hold,
            direction,
        })
    }
}

impl Trial<'_> {
    pub(super) fn advance_to_followup(
        &mut self,
        actor: usize,
        mut continuation: Continuation<'_, '_>,
    ) -> Result<(), String> {
        let mut held_deadline = None;
        let (following, guarded) = match &continuation {
            Continuation::Authored(rotation) if rotation.has_buffered_input() => return Ok(()),
            Continuation::Authored(rotation) => {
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
            self.unseal_at.set(u64::MAX);
            let mut exact_recheck = u64::MAX;
            let deadline = {
                let full = crate::characters::source_choices::completion_deadline(
                    runtime,
                    now,
                    self.request.uses_source_timing(),
                );
                match &mut continuation {
                    Continuation::Known(action) => {
                        self.next_input_deadline(actor, Some(*action), full)?
                    }
                    Continuation::HeldOpener(rotation) => {
                        // A contact pause can move the held stage past the next press.
                        let Some(mut gate) =
                            crate::registry::held_input_window(&self.request, runtime, now)?
                        else {
                            // A lost prerequisite leaves the opener's own recovery in force.
                            return self
                                .advance_to_followup(actor, Continuation::Authored(rotation));
                        };
                        // Opener hits and timed prerequisites can enable an exact input.
                        // Once selected, keep its arguments through the held stage.
                        if now < gate && !rotation.has_buffered_input() {
                            let choice = self.observation();
                            held_deadline = rotation
                                .buffer_exact_offset(&choice)
                                .and_then(|offset| self.last_press_us?.checked_add(offset));
                            if !rotation.has_buffered_input() {
                                gate = gate.min(choice.recheck_at_us.get());
                            }
                        }
                        if held_deadline.is_some_and(|at| at < gate) {
                            break;
                        }
                        gate
                    }
                    Continuation::Authored(rotation) => {
                        let host = self.observation();
                        let exact = |action: &FollowupAction<'_>| {
                            action
                                .action
                                .params
                                .iter()
                                .any(|field| field.key == "after")
                        };
                        if following.as_ref().is_some_and(exact)
                            || guarded.as_ref().is_some_and(|guard| {
                                (guard.actions.iter().any(exact)
                                    || guard.probes.values().any(exact))
                                    && guard.selected(rotation, &host, exact) == Some(true)
                            })
                        {
                            break;
                        }
                        exact_recheck = host.recheck_at_us.get();
                        match &guarded {
                            Some(guarded) => self.guarded_deadline(
                                actor, guarded, rotation, &host, full, &mut probe,
                            )?,
                            None => {
                                let gate = following.as_ref().map_or(Ok(full), |action| {
                                    self.followup_deadline(actor, action, rotation, &host, full)
                                })?;
                                // The hold expression itself can change which gate applies.
                                gate.min(host.recheck_at_us.get())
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
            // A guard may select an exact interruption during a cinematic.
            // Revisit its condition without opening the automatic input gate.
            let next = event.unwrap_or(u64::MAX).min(released).min(exact_recheck);
            // Black Tome can unseal and Rider can accept a second press
            // between scheduled probes. A seed-specific ATK expiry inside
            // that window may change the next input, even without damage.
            let state = &self.execution.state;
            if let Some(group) = &state.reactions.temperance {
                let from = if crate::characters::lacrimosa::gift::has_rider_window(runtime, now) {
                    now
                } else {
                    self.unseal_at.get()
                };
                if from <= next {
                    let world = state.mode_clock.relative_us();
                    if group.can_wake(
                        world.saturating_add(from - now),
                        world.saturating_add(next - now),
                    ) {
                        self.read_lane_state.set(true);
                    }
                }
            }
            self.advance(next)?;
        }
        Ok(())
    }

    pub(super) fn next_input_deadline(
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
                .input_recovery(actor, "swap", None, None, false)?
                .unwrap_or(full));
        }
        if action.name == "swap" {
            return Ok(full);
        }
        Ok(self
            .input_recovery(
                actor,
                action.name,
                action.hold,
                action.direction,
                action.approach,
            )?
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
        choice: &Observation<'_>,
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
        // Keep these speculative reads separate from the live choice.
        let parameters = self.observation();
        let owner = self.program.config.actors[actor].name.as_str();
        let mut swap = None;
        let mut previous = None;
        let mut gate = |action: &FollowupAction<'a>, host: &Observation<'_>| {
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
            let key = (next.name, next.hold, next.direction, next.approach);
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
            let deadline = gate(action, &parameters);
            if deadline > now {
                pending = pending.min(deadline);
            } else {
                open = true;
            }
        }
        // A selected path can have a different scope from a speculative probe.
        // Even before the first gate, a live parameter can select an earlier
        // opening. Only the chosen path contributes its timer to the wait.
        if open || parameters.recheck_at_us.get() < pending {
            let selected = guarded.selected(rotation, choice, |action| {
                (gate(action, choice), action.action.loc.offset)
            });
            match selected {
                Some((deadline, _)) if deadline > now => pending = pending.min(deadline),
                Some((deadline, site))
                    if open && (probe.is_empty() || (deadline == now && probe.contains(&site))) =>
                {
                    return Ok(deadline);
                }
                None if full <= now => return Ok(full),
                _ => {}
            }
        }
        // Exact presses can be selected before any automatic window opens.
        // Both paths must see readiness changes between queued events.
        pending = pending.min(choice.recheck_at_us.get());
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
            consider(gate(action, &parameters));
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
        for field in &action.action.params {
            let alternative = match field.key.as_str() {
                "hold" => crate::registry::held_input_window(
                    &self.request,
                    &self.execution.state.actors[actor],
                    self.execution.state.current_time_us,
                )
                .ok()
                .flatten(),
                "back" => self
                    .input_recovery(actor, name, None, Some(GameDashDirection::Back), false)
                    .ok()
                    .flatten(),
                "approach" => self
                    .input_recovery(actor, name, None, None, true)
                    .ok()
                    .flatten(),
                _ => continue,
            };
            if let Some(at) = alternative {
                consider(at);
            }
            if let Ok(Some(at)) = self.input_recovery(actor, name, None, None, false) {
                consider(at);
            }
        }
    }

    fn input_recovery(
        &self,
        actor: usize,
        action: &str,
        hold: Option<GameHoldInput>,
        direction: Option<GameDashDirection>,
        approach: bool,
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
                input: PlayerInput::Arc,
                ..
            } => {
                let arc = runtime
                    .equipment
                    .projected_arc(&self.request.actors[actor])?;
                return Ok(arc.recovery_override(runtime, now));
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
                approach,
            },
            now,
            crate::runtime_api::RecoveryPhase::Lookahead,
        )?;
        if ability == "switch_actor" {
            Ok(Some(
                gate.unwrap_or(runtime.locked_until_us)
                    .max(runtime.switch_action_locked_until_us),
            ))
        } else if let Some(gate) = gate
            && matches!(action, "attack" | "skill" | "burst")
            && runtime.interruptible_cast
            && gate < runtime.locked_until_us
            && !runtime
                .character
                .kit()
                .is_some_and(|kit| kit.buffers_followup(&self.request, runtime, ability, now))
            && let Some(domain) = runtime.action_clock
        {
            let last = runtime
                .character
                .kit()
                .and_then(|kit| kit.producer_release(runtime))
                .or_else(|| {
                    self.execution
                        .queue
                        .cast_deadline(domain, runtime.locked_until_us)
                });
            Ok(Some(gate.max(last.unwrap_or(gate))))
        } else {
            Ok(gate)
        }
    }
}
