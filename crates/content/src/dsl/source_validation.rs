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
            .map_err(|message| super::configuration::failure(message, &expression.range))?;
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
    use super::{action_parameters, configuration::failure};
    let has = |key| action.params.iter().any(|field| field.key == key);
    if action.action != "plunge" && (has("launchable") || has("landing") || has("height_bonus%")) {
        for required in ["hold", "launchable", "landing"] {
            if !has(required) {
                return Err(failure(format!("Branch requires {required}."), &action.loc));
            }
        }
    }
    for field in &action.params {
        let key = field.key.as_str();
        let expression = &field.value;
        let invalid = |message| failure(message, &expression.range);
        match key {
            "window" => return Err(invalid(
                "window was removed. Write the next action directly or give it an after duration."
                    .into(),
            )),
            "target" => {
                action_parameters::target(expression, target_count).map_err(invalid)?;
            }
            "sync" if action.action != "plunge" => {} // Checked with the actor's build.
            "moving" | "stocks" if !has("hold") && action.action != "plunge" => {
                let message = if key == "moving" {
                    "moving requires an explicit hold duration."
                } else {
                    "stocks require an explicit hold duration."
                };
                return Err(invalid(message.into()));
            }
            _ if action_parameters::scalar_key(&action.action, key) => {
                if closed(expression, constants, shadowed) {
                    let value = evaluator
                        .evaluate(expression, constants)
                        .map_err(Diagnostic::from)?;
                    action_parameters::check_scalar(&action.action, key, &value)
                        .map_err(invalid)?;
                }
            }
            _ => {
                return Err(failure(
                    format!("Unsupported {} action parameter '{key}'.", action.action),
                    &field.loc,
                ));
            }
        }
    }
    Ok(())
}

pub(crate) fn validate_rotation(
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

fn validate_set(
    destination: &SetDestination,
    value: &Expression,
    loc: &SourceLocation,
    config: &super::configuration::CompiledConfiguration,
    shadowed: &BTreeSet<&str>,
    evaluator: &mut Evaluator,
) -> Result<(), Diagnostic> {
    let constants = &config.constants;
    let targets = &config.targets;
    match destination {
        SetDestination::LacrimosaTechnique => {
            return Err(super::configuration::failure(
                "Lacrimosa's technique must be set before rotation.".into(),
                loc,
            ));
        }
        SetDestination::MenacingGaze | SetDestination::CycleEnergy(_) => {
            if matches!(destination, SetDestination::MenacingGaze)
                && !config.actors.iter().any(|actor| {
                    actor.actor.character_id == crate::characters::shinku::CHARACTER_ID
                })
            {
                return Err(super::configuration::failure(
                    "set shinku.res.menacing_gaze requires Shinku in the party.".into(),
                    loc,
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
        SetDestination::TargetGauge(target) => {
            let index = super::action_parameters::target(target, targets.len())
                .map_err(|message| super::configuration::failure(message, &target.loc))?;
            if targets[index].break_profile.is_none() {
                return Err(super::configuration::failure(
                    format!("Target t{index} requires an explicit Break profile."),
                    &target.loc,
                ));
            }
            if closed(value, constants, shadowed) {
                let result = evaluator
                    .evaluate(value, constants)
                    .map_err(Diagnostic::from)?;
                result
                    .number()
                    .and_then(|number| number.to_safe_ratio())
                    .map_err(|message| super::configuration::failure(message, &value.range))?;
            }
        }
    }
    Ok(())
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
            StatementKind::Set { destination, value } => validate_set(
                destination,
                value,
                &statement.loc,
                config,
                shadowed,
                evaluator,
            )?,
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
                            &expression.range,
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
