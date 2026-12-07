use crate::HypothesisId;
use crate::simulation::{PlayerInput, state::ActorRuntime};

pub(crate) const AIM_HYPOTHESIS_ID: HypothesisId = HypothesisId::AimModeTransitionsV1;

pub(crate) fn aim_packet(character: &str) -> Option<&'static str> {
    crate::registry::lookup_kit(character).and_then(|kit| kit.aim_packet())
}

pub(crate) fn validate(character: &str, input: PlayerInput) -> Result<(), String> {
    let kit = crate::registry::lookup_kit(character);
    match input {
        PlayerInput::Dash => Ok(()),
        PlayerInput::Jump if kit.is_some_and(|kit| kit.supports_jump()) => Ok(()),
        PlayerInput::Jump => Err(format!("Unsupported jump model for {character}")),
        PlayerInput::Special if kit.is_some_and(|kit| kit.supports_special_input()) => Ok(()),
        PlayerInput::Special => Err(format!("Unsupported {input:?} model for {character}")),
        PlayerInput::Arc => Err("Arc requires a supported equipped weapon".into()),
    }
}

pub(crate) fn special_ability(
    character: &str,
    actor: &ActorRuntime,
) -> Option<(&'static str, &'static str)> {
    crate::registry::lookup_kit(character).and_then(|kit| kit.special_input(actor))
}

pub(crate) fn mode_hypothesis(character: &str) -> Option<HypothesisId> {
    crate::registry::lookup_kit(character).and_then(|kit| kit.input_mode_hypothesis())
}

pub(crate) fn apply(
    actor: &mut ActorRuntime,
    input: PlayerInput,
    character: &str,
    request: &crate::simulation::GameScenarioRequest,
) -> Result<(), String> {
    match input {
        PlayerInput::Arc | PlayerInput::Jump => {}
        PlayerInput::Special => actor.aiming = !actor.aiming,
        PlayerInput::Dash => actor.aiming = false,
    }
    if let Some(kit) = crate::registry::lookup_kit(character) {
        kit.commit_input_mode(request, actor, input)?;
    }
    Ok(())
}

pub(crate) fn attack_mode(character: &str, actor: &ActorRuntime) -> &'static str {
    crate::registry::lookup_kit(character)
        .and_then(|kit| kit.input_mode(actor))
        .unwrap_or(if actor.aiming { "aim" } else { "normal" })
}
