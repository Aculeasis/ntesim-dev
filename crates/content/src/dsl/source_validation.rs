//! Validate closed scalar inputs without interpreting control flow or combat.
use super::{
    evaluate::{Bindings, Evaluator},
    number::ExactNumber,
    validation::Diagnostic,
    *,
};
use std::collections::BTreeSet;

fn closed(expression: &Expression, constants: &Bindings, shadowed: &BTreeSet<&str>) -> bool {
    match &expression.kind {
        ExpressionKind::Identifier(name) => {
            constants.0.contains_key(name) && !shadowed.contains(name.as_str())
        }
        ExpressionKind::FieldAccess(_) => false,
        ExpressionKind::Unary { expr, .. } => closed(expr, constants, shadowed),
        ExpressionKind::Binary { left, right, .. } => {
            closed(left, constants, shadowed) && closed(right, constants, shadowed)
        }
        ExpressionKind::Call { args, .. } => {
            args.iter().all(|arg| closed(arg, constants, shadowed))
        }
        _ => true,
    }
}

fn scalar<T>(
    expression: &Expression,
    convert: fn(&ExactNumber) -> Result<T, String>,
    constants: &Bindings,
    shadowed: &BTreeSet<&str>,
    evaluator: &mut Evaluator,
) -> Result<(), Diagnostic> {
    if closed(expression, constants, shadowed) {
        let value = evaluator
            .evaluate(expression, constants)
            .map_err(Diagnostic::from)?;
        value
            .number()
            .and_then(convert)
            .map_err(|message| super::configuration::failure(message, &expression.loc))?;
    }
    Ok(())
}

fn action_scalar_inputs(
    action: &ActionInvocation,
    target_count: usize,
    constants: &Bindings,
    shadowed: &BTreeSet<&str>,
    evaluator: &mut Evaluator,
) -> Result<(), Diagnostic> {
    branch_inputs(action, constants, shadowed, evaluator)?;
    let has_hold = action.params.iter().any(|(name, _)| name == "hold");
    for (name, expression) in &action.params {
        if name == "window" {
            super::action_parameters::window(expression)
                .map_err(|message| super::configuration::failure(message, &expression.loc))?;
            if !matches!(
                action.action.as_str(),
                "attack" | "skill" | "burst" | "dash" | "plunge"
            ) {
                return Err(super::configuration::failure(
                    "window requires a montage-producing action.".into(),
                    &expression.loc,
                ));
            }
        }
        if name == "hold" {
            scalar(
                expression,
                ExactNumber::to_microseconds,
                constants,
                shadowed,
                evaluator,
            )?;
        }
        if name == "target" {
            super::action_parameters::target(expression, target_count)
                .map_err(|message| super::configuration::failure(message, &expression.loc))?;
        }
        let flag = name == "approach"
            || name == "parry"
            || name == "moving"
            || action.action == "dash" && matches!(name.as_str(), "critical" | "back");
        if matches!(name.as_str(), "moving" | "stocks") && !has_hold {
            return Err(super::configuration::failure(
                if name == "moving" {
                    "moving requires an explicit hold duration."
                } else {
                    "stocks require an explicit hold duration."
                }
                .into(),
                &expression.loc,
            ));
        }
        if (flag || name == "stocks") && closed(expression, constants, shadowed) {
            let value = evaluator
                .evaluate(expression, constants)
                .map_err(Diagnostic::from)?;
            let valid = if name == "stocks" {
                super::action_parameters::stocks(&value).map(|_| ())
            } else {
                super::action_parameters::boolean(&value, &format!("{} {name}", action.action))
                    .map(|_| ())
            };
            valid.map_err(|message| super::configuration::failure(message, &expression.loc))?;
        }
    }
    Ok(())
}

fn branch_inputs(
    action: &ActionInvocation,
    constants: &Bindings,
    shadowed: &BTreeSet<&str>,
    evaluator: &mut Evaluator,
) -> Result<(), Diagnostic> {
    if action.action == "plunge" {
        return Ok(());
    }
    let choices = action
        .params
        .iter()
        .filter(|(name, _)| matches!(name.as_str(), "launchable" | "landing" | "height_bonus%"))
        .collect::<Vec<_>>();
    if choices.is_empty() {
        return Ok(());
    }
    for required in ["hold", "launchable", "landing"] {
        if !action.params.iter().any(|(name, _)| name == required) {
            return Err(super::configuration::failure(
                format!("Branch requires {required}."),
                &action.loc,
            ));
        }
    }
    for (name, expression) in choices {
        if closed(expression, constants, shadowed) {
            let value = evaluator
                .evaluate(expression, constants)
                .map_err(Diagnostic::from)?;
            let valid = match name.as_str() {
                "launchable" => super::action_parameters::boolean(&value, "launchable").map(|_| ()),
                "landing" => super::action_parameters::branch_landing(&value).map(|_| ()),
                _ => super::action_parameters::branch_height(&value).map(|_| ()),
            };
            valid.map_err(|message| super::configuration::failure(message, &expression.loc))?;
        }
    }
    Ok(())
}

pub(super) fn validate(
    config: &super::configuration::CompiledConfiguration,
) -> Result<(), Diagnostic> {
    validate_block(
        &config.rotation,
        None,
        config,
        &mut BTreeSet::new(),
        &mut Evaluator::default(),
    )
}

fn validate_block<'a>(
    block: &'a [Statement],
    loop_binding: Option<&'a str>,
    config: &super::configuration::CompiledConfiguration,
    shadowed: &mut BTreeSet<&'a str>,
    evaluator: &mut Evaluator,
) -> Result<(), Diagnostic> {
    let constants = &config.constants;
    let targets = &config.targets;
    // Track only new shadows so leaving this block can restore its parent's scope.
    let mut introduced = Vec::new();
    if let Some(name) = loop_binding
        && constants.0.contains_key(name)
        && shadowed.insert(name)
    {
        introduced.push(name);
    }
    for statement in block {
        match &statement.kind {
            StatementKind::Set {
                destination: SetDestination::LacrimosaTechnique,
                ..
            } => {
                return Err(super::configuration::failure(
                    "Lacrimosa's technique must be set before rotation.".into(),
                    &statement.loc,
                ));
            }
            StatementKind::Set {
                destination: SetDestination::MenacingGaze,
                value,
            } => {
                if !config.actors.iter().any(|actor| {
                    actor.actor.character_id == crate::characters::shinku::CHARACTER_ID
                }) {
                    return Err(super::configuration::failure(
                        "set shinku.res.menacing_gaze requires Shinku in the party.".into(),
                        &statement.loc,
                    ));
                }
                scalar(
                    value,
                    ExactNumber::to_safe_integer,
                    constants,
                    shadowed,
                    evaluator,
                )?;
            }
            StatementKind::Set {
                destination: SetDestination::CycleEnergy(_),
                value,
            } => {
                scalar(
                    value,
                    ExactNumber::to_safe_integer,
                    constants,
                    shadowed,
                    evaluator,
                )?;
            }
            StatementKind::Set {
                destination: SetDestination::TargetGauge(target),
                value: expression,
            } => {
                let index = super::action_parameters::target(target, targets.len())
                    .map_err(|message| super::configuration::failure(message, &target.loc))?;
                if targets[index].break_profile.is_none() {
                    return Err(super::configuration::failure(
                        format!("Target t{index} requires an explicit Break profile."),
                        &target.loc,
                    ));
                }
                if closed(expression, constants, shadowed) {
                    let value = evaluator
                        .evaluate(expression, constants)
                        .map_err(Diagnostic::from)?;
                    value
                        .number()
                        .and_then(|number| number.to_safe_ratio())
                        .map_err(|message| {
                            super::configuration::failure(message, &expression.loc)
                        })?;
                }
            }
            StatementKind::ActionList { actions, .. } => {
                for action in actions {
                    action_scalar_inputs(action, targets.len(), constants, shadowed, evaluator)?;
                }
            }
            StatementKind::Expression(expression) => {
                if let ExpressionKind::Call { callee, args } = &expression.kind
                    && ["delay", "wait", "wait_until", "wait_for_energy"].contains(&callee.as_str())
                {
                    if args.len() != 1 {
                        return Err(super::configuration::failure(
                            format!("{callee} requires one argument."),
                            &expression.loc,
                        ));
                    }
                    scalar(
                        &args[0],
                        if callee == "wait_for_energy" {
                            ExactNumber::to_safe_integer
                        } else {
                            ExactNumber::to_microseconds
                        },
                        constants,
                        shadowed,
                        evaluator,
                    )?;
                }
            }
            StatementKind::Variable { name, .. } => {
                if constants.0.contains_key(name) && shadowed.insert(name.as_str()) {
                    introduced.push(name);
                }
            }
            StatementKind::Repeat { count, body } => {
                scalar(
                    count,
                    ExactNumber::to_safe_integer,
                    constants,
                    shadowed,
                    evaluator,
                )?;
                validate_block(body, None, config, shadowed, evaluator)?;
            }
            StatementKind::While { body, .. } => {
                validate_block(body, None, config, shadowed, evaluator)?;
            }
            StatementKind::For(loop_) => {
                validate_block(
                    &loop_.body,
                    Some(&loop_.var_name),
                    config,
                    shadowed,
                    evaluator,
                )?;
            }
            StatementKind::RangeFor(loop_) => {
                for bound in [&loop_.start, &loop_.end] {
                    scalar(
                        bound,
                        ExactNumber::to_signed_safe_integer,
                        constants,
                        shadowed,
                        evaluator,
                    )?;
                }
                validate_block(
                    &loop_.body,
                    Some(&loop_.var_name),
                    config,
                    shadowed,
                    evaluator,
                )?;
            }
            StatementKind::If {
                then_branch,
                else_branch,
                ..
            } => {
                validate_block(then_branch, None, config, shadowed, evaluator)?;
                if let Some(branch) = else_branch {
                    validate_block(branch, None, config, shadowed, evaluator)?;
                }
            }
            _ => {}
        }
    }
    for name in introduced {
        shadowed.remove(name);
    }
    Ok(())
}
