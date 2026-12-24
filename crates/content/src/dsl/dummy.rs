//! Compile authored dummy combat observations.

use super::{
    Declaration, DeclarationKind,
    actor::ActorDraft,
    configuration::failure,
    evaluate::{Bindings, Evaluator},
    validation::Diagnostic,
};
use crate::simulation::GameDummyCombatEvent;

pub(super) fn compile(
    declaration: &Declaration,
    actors: &[ActorDraft],
    target_count: usize,
    constants: &Bindings,
    evaluator: &mut Evaluator,
) -> Result<GameDummyCombatEvent, Diagnostic> {
    let DeclarationKind::Dummy {
        kind,
        kind_loc,
        target_loc,
        target,
        pairs,
    } = &declaration.kind
    else {
        return Err(failure(
            "Expected dummy declaration.".into(),
            &declaration.loc,
        ));
    };

    let mut at = None;
    let mut actor_index = None;
    let mut in_proximity = None;
    let mut explicit_target = None;

    if let Some(t_str) = target {
        let index = super::action_parameters::target_name(t_str, target_count)
            .map_err(|err| failure(err, target_loc))?;
        explicit_target = Some(index);
    }

    for field in pairs {
        let (key, expression) = (&field.key, &field.value);
        match key.as_str() {
            "at" => {
                let ts = super::configuration::event_time(expression, constants, evaluator)?;
                if at.replace(ts).is_some() {
                    return Err(failure(
                        "Duplicate dummy field 'at'.".into(),
                        &expression.range,
                    ));
                }
            }
            "target" => {
                let target_idx = super::action_parameters::declaration_target(
                    expression,
                    target_count,
                    constants,
                    evaluator,
                )?;
                if explicit_target.replace(target_idx).is_some() {
                    return Err(failure(
                        "Duplicate dummy field 'target'.".into(),
                        &expression.range,
                    ));
                }
            }
            "actor" => {
                let parsed_actor = match &expression.kind {
                    crate::dsl::ExpressionKind::Identifier(name) => {
                        super::configuration::declared_actor(actors, name, &expression.range)?
                    }
                    _ => {
                        return Err(failure(
                            "Expected actor identifier.".into(),
                            &expression.range,
                        ));
                    }
                };
                if actor_index.replace(parsed_actor).is_some() {
                    return Err(failure(
                        "Duplicate dummy field 'actor'.".into(),
                        &expression.range,
                    ));
                }
            }
            "in_proximity" | "proximity" => {
                let val = evaluator
                    .evaluate(expression, constants)
                    .map_err(Diagnostic::from)?;
                let flag = super::action_parameters::boolean(&val, "in_proximity")
                    .map_err(|err| failure(err, &expression.range))?;
                if in_proximity.replace(flag).is_some() {
                    return Err(failure(
                        "Duplicate dummy field 'in_proximity'.".into(),
                        &expression.range,
                    ));
                }
            }
            _ => {
                return Err(failure(
                    format!("Unsupported dummy field '{key}'."),
                    &field.loc,
                ));
            }
        }
    }

    let timestamp_us = at.ok_or_else(|| failure("dummy requires at.".into(), &declaration.loc))?;
    let target_index = explicit_target.unwrap_or(0);
    if target_index >= target_count {
        return Err(failure(
            format!("Unknown target 't{target_index}'."),
            &declaration.loc,
        ));
    }

    match kind.as_str() {
        "attack_start" => {
            let actor_index = actor_index.ok_or_else(|| {
                failure(
                    "dummy attack_start requires actor.".into(),
                    &declaration.loc,
                )
            })?;
            Ok(GameDummyCombatEvent::AttackStart {
                timestamp_us,
                target_index,
                actor_index,
            })
        }
        "proximity" => {
            let in_proximity = in_proximity.ok_or_else(|| {
                failure(
                    "dummy proximity requires in_proximity.".into(),
                    &declaration.loc,
                )
            })?;
            Ok(GameDummyCombatEvent::Proximity {
                timestamp_us,
                target_index,
                in_proximity,
            })
        }
        _ => Err(failure(
            format!("Unknown dummy combat kind '{kind}'."),
            kind_loc,
        )),
    }
}
