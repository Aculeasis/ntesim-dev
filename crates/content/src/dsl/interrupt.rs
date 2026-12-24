//! Compile explicit scenario actor interruptions.

use super::{
    Declaration, DeclarationKind,
    actor::ActorDraft,
    configuration::failure,
    evaluate::{Bindings, Evaluator},
    validation::Diagnostic,
};
use crate::simulation::GameActorInterruptEvent;

pub(super) fn compile(
    declaration: &Declaration,
    actors: &[ActorDraft],
    constants: &Bindings,
    evaluator: &mut Evaluator,
) -> Result<GameActorInterruptEvent, Diagnostic> {
    let DeclarationKind::Interrupt { actor, pairs, .. } = &declaration.kind else {
        return Err(failure(
            "Expected interrupt declaration.".into(),
            &declaration.loc,
        ));
    };
    let actor_index = super::configuration::declared_actor(actors, actor, &declaration.loc)?;

    let mut at = None;
    for field in pairs {
        let (key, expression) = (&field.key, &field.value);
        match key.as_str() {
            "at" => {
                let ts = super::configuration::event_time(expression, constants, evaluator)?;
                if at.replace(ts).is_some() {
                    return Err(failure(
                        "Duplicate interrupt field 'at'.".into(),
                        &expression.range,
                    ));
                }
            }
            _ => {
                return Err(failure(
                    format!("Unsupported interrupt field '{key}'."),
                    &field.loc,
                ));
            }
        }
    }

    let timestamp_us =
        at.ok_or_else(|| failure("interrupt requires at.".into(), &declaration.loc))?;

    Ok(GameActorInterruptEvent {
        timestamp_us,
        actor_index,
        armor_damage: None,
    })
}
