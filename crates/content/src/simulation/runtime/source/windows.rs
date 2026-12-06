//! Yield to the author at an existing owner input gate, without admitting it.
use super::Trial;
use crate::dsl::{
    ActionInvocation, ExpressionKind,
    action_parameters::{boolean, stocks},
    evaluate::{Value, number_literal},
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

impl<'a> NextAction<'a> {
    pub(super) fn from_invocation(
        actor: &'a str,
        invocation: &'a ActionInvocation,
    ) -> Option<Self> {
        let literal = |key| {
            invocation
                .params
                .iter()
                .find(|(name, _)| name == key)
                .map_or(Some(None), |(_, expression)| {
                    Some(Some(match &expression.kind {
                        ExpressionKind::Number { decimal, unit } => {
                            Value::Number(number_literal(decimal, unit.as_ref()).ok()?)
                        }
                        ExpressionKind::Boolean(flag) => Value::Boolean(*flag),
                        _ => return None,
                    }))
                })
        };
        let hold = match literal("hold")? {
            Some(duration) => Some(GameHoldInput {
                duration_us: duration.number().ok()?.to_microseconds().ok()?,
                moving: literal("moving")?
                    .map(|value| boolean(&value, "moving"))
                    .transpose()
                    .ok()?
                    .unwrap_or(false),
                reserved_stocks: literal("stocks")?
                    .map(|value| stocks(&value))
                    .transpose()
                    .ok()?,
            }),
            None => None,
        };
        let direction = match literal("back")? {
            Some(value) if boolean(&value, "back").ok()? => Some(GameDashDirection::Back),
            _ => None,
        };
        Some(Self {
            actor,
            name: &invocation.action,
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
        next_action: Option<NextAction<'_>>,
    ) -> Result<(), String> {
        let following = next_action.and_then(|action| {
            if action.actor != self.program.config.actors[actor].name {
                Some(("swap", None, None))
            } else {
                (action.name != "swap").then_some((action.name, action.hold, action.direction))
            }
        });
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
                    let early = match following {
                        Some((action, hold, direction)) => {
                            self.input_recovery(actor, action, hold, direction)?
                        }
                        None => None,
                    };
                    early.unwrap_or_else(|| {
                        crate::characters::source_choices::completion_deadline(runtime, now)
                    })
                }
            };
            let deadline =
                crate::simulation::pause::player_input_deadline(&self.execution.state, deadline)?;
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
        let mut candidate = descriptor.command.clone();
        candidate.set_timestamp_us(self.execution.state.current_time_us);
        let Ok(command) = crate::registry::source_command(
            &self.request,
            &self.request.actors[actor],
            runtime,
            &candidate,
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
        if ability == "dash"
            && direction == Some(GameDashDirection::Back)
            && matches!(
                runtime.character,
                crate::characters::RuntimeState::Daffodil(_)
            )
        {
            return Ok(
                crate::characters::daffodil::clock::cancel::recovery_for_input(
                    &self.request,
                    runtime,
                    ability,
                    now,
                    Some(true),
                )
                .map(|(deadline, _)| deadline),
            );
        }
        // A failed preview leaves diagnostics to actual admission.
        if hold.is_some()
            && let GameActionCommand::InvokeAbility { .. } = &command
            && let Ok(Some((deadline, _))) =
                crate::registry::held_recovery_override(&self.request, runtime, ability, hold, now)
        {
            return Ok(Some(deadline));
        }
        let gate = crate::registry::recovery_lock_override(
            &self.request,
            &self.request.actors[actor],
            runtime,
            ability,
            now,
        )?
        .map(|(deadline, _)| deadline);
        if ability == "switch_actor" {
            Ok(Some(
                gate.unwrap_or_else(|| {
                    crate::characters::source_choices::completion_deadline(runtime, now)
                })
                .max(runtime.switch_action_locked_until_us),
            ))
        } else {
            Ok(gate)
        }
    }
}
