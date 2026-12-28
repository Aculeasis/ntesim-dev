use super::windows::{Continuation, NextAction};
use super::*;
use crate::execution::CausalPriority;
use crate::simulation::GamePlungeInput;
use crate::simulation::events::{GameEventData, ScheduledGameEvent};

#[derive(Clone, Default)]
pub(crate) struct Parameters {
    pub(crate) after_us: Option<u64>,
    pub(crate) target: Option<usize>,
    pub(crate) critical: bool,
    pub(crate) approach: bool,
    pub(crate) parry: bool,
    pub(crate) direction: Option<crate::simulation::GameDashDirection>,
    pub(crate) plunge: Option<GamePlungeInput>,
    pub(crate) hold: Option<crate::simulation::GameHoldInput>,
    pub(crate) branch: Option<crate::simulation::GameBranchInput>,
    pub(crate) linko_sync: Option<Vec<Option<usize>>>,
}

struct ActionContinuation<'r, 'a> {
    loc: &'r SourceLocation,
    next_input: Continuation<'r, 'a>,
}

/// Validate possible source inputs without evaluating control flow.
pub(super) fn validate_actions(
    config: &CompiledConfiguration,
) -> Result<std::collections::BTreeSet<(usize, &str)>, Diagnostic> {
    use crate::dsl::StatementKind;
    let mut required = std::collections::BTreeSet::new();
    let mut blocks = vec![config.rotation.as_slice()];
    while let Some(block) = blocks.pop() {
        for statement in block {
            match &statement.kind {
                StatementKind::ActionList { actor, actions } => {
                    let (actor_index, owner) = config
                        .actors
                        .iter()
                        .enumerate()
                        .find(|(_, owner)| owner.name == *actor)
                        .ok_or_else(|| {
                            failure(format!("Unknown actor '{actor}'."), &statement.loc)
                        })?;
                    for action in actions {
                        if let Some(expression) = action
                            .params
                            .iter()
                            .find(|field| field.key == "approach")
                            .map(|field| &field.value)
                        {
                            crate::characters::source_choices::approach(
                                &owner.actor.character_id,
                                &action.action,
                            )
                            .map_err(|message| failure(message, &expression.range))?;
                        }
                        if let Some(expression) = action
                            .params
                            .iter()
                            .find(|field| field.key == "sync")
                            .map(|field| &field.value)
                        {
                            let crate::dsl::ExpressionKind::StringLiteral(text) = &expression.kind
                            else {
                                return Err(failure(
                                    "sync requires a string literal.".into(),
                                    &expression.range,
                                ));
                            };
                            crate::dsl::action_parameters::linko_sync(
                                config,
                                actor_index,
                                &action.action,
                                &Value::Text(text.clone()),
                            )
                            .map_err(|message| failure(message, &expression.range))?;
                        }
                        validate_parry(action, &owner.actor.character_id)?;
                        for name in [action.action.as_str(), "swap"] {
                            required.insert((actor_index, name));
                            if !owner.projection.public_actions.contains_key(name) {
                                return Err(failure(
                                    format!("Unsupported {name} model for {actor}."),
                                    &action.loc,
                                ));
                            }
                        }
                    }
                }
                StatementKind::If {
                    then_branch,
                    else_branch,
                    ..
                } => {
                    blocks.push(then_branch);
                    if let Some(branch) = else_branch {
                        blocks.push(branch);
                    }
                }
                StatementKind::Repeat { body, .. } | StatementKind::While { body, .. } => {
                    blocks.push(body)
                }
                StatementKind::For(loop_) => blocks.push(&loop_.body),
                StatementKind::RangeFor(loop_) => blocks.push(&loop_.body),
                _ => {}
            }
        }
    }
    Ok(required)
}

impl Trial<'_> {
    pub(super) fn action(
        &mut self,
        actor: &str,
        action: &str,
        params: &[(&str, Value)],
        loc: &SourceLocation,
        rotation: &mut Rotation<'_>,
    ) -> Result<(), String> {
        let actor_index = self
            .program
            .config
            .actors
            .iter()
            .position(|config| config.name == actor)
            .ok_or_else(|| format!("Unknown actor '{actor}'."))?;
        let mut params = parameters(
            action,
            params,
            self.request.targets.len(),
            actor_index,
            &self.program.config,
        )?;
        self.current_occurrence
            .as_mut()
            .expect("current occurrence")
            .after_us = params.after_us;
        let descriptors = &self.program.config.actors[actor_index]
            .projection
            .public_actions;
        let descriptor = descriptors
            .get(action)
            .ok_or_else(|| format!("Unsupported {action} model for {actor}."))?;
        let switches_actor = actor_index != self.execution.state.active_actor_index;
        let options = &self.program.config.options;
        let ordinary_delay_us = options.input_delay_us;
        let press_delay_us = if switches_actor || action == "swap" {
            options.swap_delay_us
        } else {
            ordinary_delay_us
        };
        if !self.advance_input_delay(press_delay_us, params.after_us, loc)? {
            return Ok(());
        }
        self.current_occurrence
            .as_mut()
            .expect("current occurrence")
            .started_us = self.execution.state.current_time_us;
        if switches_actor {
            let switch = descriptors
                .get("swap")
                .ok_or("Switch descriptor is missing.")?;
            let switched = self.admit_descriptor(
                actor_index,
                "swap",
                switch,
                if action == "swap" {
                    params.clone()
                } else {
                    // The exact interval belongs to the implicit switch only.
                    Parameters {
                        after_us: params.after_us.take(),
                        ..Default::default()
                    }
                },
                ActionContinuation {
                    loc,
                    next_input: if action == "swap" {
                        Continuation::Authored(rotation)
                    } else {
                        Continuation::Known(NextAction {
                            actor,
                            name: action,
                            hold: params.hold,
                            direction: params.direction,
                            approach: params.approach,
                        })
                    },
                },
            )?;
            if !switched
                || !self.execution.success
                || !self.execution.execution_completed
                || self.victory()
                || self.time_completed()
            {
                return Ok(());
            }
            if action == "swap" {
                return Ok(());
            }
            if !self.advance_input_delay(ordinary_delay_us, None, loc)? {
                return Ok(());
            }
        }
        if action == "attack"
            && let Some(hold) = params.hold
            && crate::registry::validate_source_held_opener(
                &self.request.actors[actor_index],
                &self.execution.state.actors[actor_index],
                &descriptor.command,
                hold,
                self.execution.state.current_time_us,
            )?
        {
            // Both native stages belong to the same press and source occurrence.
            let opened = self.admit_descriptor(
                actor_index,
                action,
                descriptor,
                Parameters {
                    after_us: params.after_us,
                    target: params.target,
                    ..Default::default()
                },
                ActionContinuation {
                    loc,
                    next_input: Continuation::HeldOpener(rotation),
                },
            )?;
            // An earlier exact button replaces the pending second stage.
            let now = self.execution.state.current_time_us;
            if !opened
                || !self.execution.success
                || !self.execution.execution_completed
                || self.victory()
                || self.time_completed()
                || crate::registry::held_input_window(
                    &self.request,
                    &self.execution.state.actors[actor_index],
                    now,
                )?
                .is_none_or(|gate| now < gate)
            {
                return Ok(());
            }
        }
        self.admit_descriptor(
            actor_index,
            action,
            descriptor,
            params,
            ActionContinuation {
                loc,
                next_input: Continuation::Authored(rotation),
            },
        )?;
        Ok(())
    }

    fn admit_descriptor(
        &mut self,
        actor: usize,
        name: &str,
        descriptor: &crate::build::PublicAction,
        params: Parameters,
        continuation: ActionContinuation<'_, '_>,
    ) -> Result<bool, String> {
        let ActionContinuation { loc, next_input } = continuation;
        loop {
            self.attempt(actor, name, descriptor, &params, loc)?;
            if self.execution.rejected_action.is_none() {
                break;
            }
            match self.recover_block(actor, name, &params, loc)? {
                super::warnings::Recovery::Retry => continue,
                super::warnings::Recovery::Skip => return Ok(false),
                super::warnings::Recovery::Halt => {
                    self.describe_rejection(actor, name, loc);
                    return Ok(false);
                }
            }
        }
        let context = self.begin_time_context(
            crate::simulation::GameTimeContextKind::Action {
                command_index: self.request.actions.len() - 1,
            },
            loc,
        );
        let result = self.advance_to_followup(actor, next_input);
        self.end_time_context(context);
        result?;
        Ok(true)
    }

    fn attempt(
        &mut self,
        actor: usize,
        name: &str,
        descriptor: &crate::build::PublicAction,
        params: &Parameters,
        loc: &SourceLocation,
    ) -> Result<(), String> {
        self.command_budget()?;
        let mut params = params.clone();
        // Resolve after input delay and before descriptor lookup. Replay already
        // represents an omitted aim at the first dummy with an absent map entry.
        if params.target.is_none() {
            params.target = self
                .execution
                .state
                .first_living_target()
                .filter(|&i| i != 0);
        }
        let now = self.execution.state.current_time_us;
        let mut command = crate::registry::source_command(
            &self.request,
            &self.request.actors[actor],
            &self.execution.state.actors[actor],
            &descriptor.command,
            now,
        )?;
        super::resolution::normalize(&mut command, actor)?;
        if let GameActionCommand::PlayerInput {
            critical_success, ..
        } = &mut command
        {
            *critical_success = params.critical;
        }

        let resolved =
            self.program
                .action_cache
                .resolve(self.program, actor, name, command, &params)?;
        let index = self.request.actions.len();
        let mut projected_command = resolved.projected_command.clone();
        projected_command.set_timestamp_us(now);

        let event = match &projected_command {
            GameActionCommand::SwitchActor {
                target_actor_index,
                cooldown_us,
                ..
            } => GameEventData::SwitchActor {
                command_index: index,
                target_actor_index: *target_actor_index,
                cooldown_us: *cooldown_us,
            },
            _ => GameEventData::ActionAdmission {
                command_index: index,
            },
        };
        self.request.actions.push(projected_command);
        if self.execution.state.record_detail {
            let mut replay_command = resolved.replay_command.clone();
            replay_command.set_timestamp_us(now);
            self.replay_actions.push(replay_command);
            self.locations.push(loc.clone());
        }
        self.packets.push(resolved.packet.clone());
        if params.parry {
            let event_index = self.request.parry_events.len();
            self.request
                .parry_events
                .push(crate::simulation::GameActorParryEvent::AfterAction {
                    command_index: index,
                });
            self.execution.register_action_parry(index, event_index)?;
        }
        if let Some(target) = params.target {
            self.request.aim_targets.insert(index, target);
        }
        if params.approach {
            self.request.approach_inputs.insert(index);
        }
        if let Some(plunge) = params.plunge {
            self.request.plunge_inputs.insert(index, plunge);
        }
        if let Some(hold) = params.hold {
            self.request.hold_inputs.insert(index, hold);
        }
        if let Some(direction) = params.direction {
            self.request.dash_directions.insert(index, direction);
        }
        if let Some(branch) = params.branch {
            self.request.branch_inputs.insert(index, branch);
        }
        if let Some(sync) = &params.linko_sync {
            self.request.linko_sync_inputs.insert(index, sync.clone());
        }
        if self.execution.state.record_detail {
            for receipt in &resolved.talent_receipts {
                crate::simulation::talents::push_receipt(
                    &mut self.talents,
                    std::borrow::Cow::Borrowed(receipt),
                    index,
                )?;
            }
        }
        self.execution.seq += 1;
        self.execution.queue.push(ScheduledGameEvent {
            time_us: now,
            priority: CausalPriority::Observation,
            seq: self.execution.seq,
            data: event,
        });
        self.advance(now)
    }
}

fn validate_parry(
    action: &crate::dsl::ActionInvocation,
    character: &str,
) -> Result<(), Diagnostic> {
    if let Some(expression) = action
        .params
        .iter()
        .find(|field| field.key == "parry")
        .map(|field| &field.value)
    {
        crate::characters::parry_inputs::Input::source(&action.action)
            .and_then(|input| crate::characters::parry_inputs::validate(character, input))
            .map_err(|message| failure(message, &expression.range))?;
    }
    Ok(())
}

fn parameters(
    action: &str,
    params: &[(&str, Value)],
    target_count: usize,
    actor: usize,
    config: &CompiledConfiguration,
) -> Result<Parameters, String> {
    let after_us = params
        .iter()
        .find(|(key, _)| *key == "after")
        .map(|(_, value)| value.number()?.to_microseconds())
        .transpose()?;
    let target = params
        .iter()
        .find(|(key, _)| *key == "target")
        .map(|(_, value)| {
            let Value::Text(name) = value else {
                return Err("target requires a dummy identifier tN.".into());
            };
            crate::dsl::action_parameters::target_name(name, target_count)
        })
        .transpose()?;
    if action == "plunge" {
        return Ok(Parameters {
            after_us,
            target,
            plunge: Some(plunge(params)?),
            hold: params
                .iter()
                .find(|(key, _)| *key == "hold")
                .map(|(_, value)| {
                    Ok::<_, String>(crate::simulation::GameHoldInput {
                        duration_us: value.number()?.to_microseconds()?,
                        moving: false,
                        reserved_stocks: None,
                    })
                })
                .transpose()?,
            ..Default::default()
        });
    }
    let mut result = Parameters {
        after_us,
        target,
        branch: crate::dsl::action_parameters::branch(
            params,
            params.iter().any(|(key, _)| *key == "hold"),
        )?,
        ..Default::default()
    };
    let mut moving = None;
    let mut stocks = None;
    for (key, value) in params {
        if *key == "sync" {
            result.linko_sync = Some(crate::dsl::action_parameters::linko_sync(
                config, actor, action, value,
            )?);
            continue;
        }
        if *key == "approach" {
            result.approach = crate::dsl::action_parameters::boolean(value, "approach")?;
            continue;
        }
        if *key == "parry" {
            result.parry = crate::dsl::action_parameters::boolean(value, "parry")?;
            continue;
        }
        if matches!(
            *key,
            "target" | "after" | "launchable" | "landing" | "height_bonus%"
        ) {
            continue;
        }
        if *key == "stocks" {
            stocks = Some(crate::dsl::action_parameters::stocks(value)?);
            continue;
        }
        if *key == "moving" {
            moving = Some(crate::dsl::action_parameters::boolean(
                value,
                &format!("{action} moving"),
            )?);
            continue;
        }
        if *key == "hold" {
            result.hold = Some(crate::simulation::GameHoldInput {
                duration_us: value.number()?.to_microseconds()?,
                moving: false,
                reserved_stocks: None,
            });
            continue;
        }
        if action != "dash" || !matches!(*key, "critical" | "back") {
            return Err(format!("Unsupported {action} action parameter '{key}'."));
        }
        let flag = crate::dsl::action_parameters::boolean(value, &format!("dash {key}"))?;
        if *key == "critical" {
            result.critical = flag;
        } else {
            result.direction = Some(if flag {
                crate::simulation::GameDashDirection::Back
            } else {
                crate::simulation::GameDashDirection::Front
            });
        }
    }
    if let Some(moving) = moving {
        result
            .hold
            .as_mut()
            .ok_or("moving requires an explicit hold duration.")?
            .moving = moving;
    }
    if let Some(stocks) = stocks {
        result
            .hold
            .as_mut()
            .ok_or("stocks require an explicit hold duration.")?
            .reserved_stocks = Some(stocks);
    }
    Ok(result)
}

fn plunge(params: &[(&str, Value)]) -> Result<GamePlungeInput, String> {
    let mut landing = None;
    let mut height = None;
    for (key, value) in params {
        match *key {
            "target" | "after" | "hold" => {}
            "airtime" if landing.is_none() => {
                landing = Some(crate::dsl::action_parameters::plunge_airtime(value)?);
            }
            "height_bonus%" if height.is_none() => {
                height = Some(crate::dsl::action_parameters::plunge_height(value)?);
            }
            _ => return Err(format!("Unsupported or repeated plunge parameter '{key}'.")),
        }
    }
    Ok(GamePlungeInput {
        landing_delay_us: landing.ok_or("plunge requires airtime.")?,
        height_bonus: height.ok_or("plunge requires height_bonus%.")?,
    })
}
