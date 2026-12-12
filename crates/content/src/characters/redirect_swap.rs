use crate::simulation::{
    GameActionCommand, GameActorConfig, GameScenarioRequest, state::ActorRuntime,
};

/// Internal owner recovery query for the independent E swap coordinate.
pub(crate) const INPUT: &str = "redirect_skill_swap";

pub(crate) fn deadline(
    request: &GameScenarioRequest,
    config: &GameActorConfig,
    actor: &ActorRuntime,
    now: u64,
    existing: Option<u64>,
    owner_opening: impl FnOnce() -> Result<Option<u64>, String>,
) -> Result<Option<u64>, String> {
    if !request.uses_source_timing() || actor.locked_until_us <= now {
        return Ok(None);
    }
    let Some(command) = actor.redirect_cast else {
        return Ok(None);
    };
    let Some(GameActionCommand::InvokeAbility {
        ability_id,
        timestamp_us,
        ..
    }) = request.actions.get(command)
    else {
        return Ok(None);
    };
    if *timestamp_us != actor.last_action_start_us {
        return Ok(None);
    }
    let owner = config.character_id.as_str();
    let held = request
        .hold_inputs
        .get(&command)
        .is_some_and(|hold| hold.duration_us > 0);
    let kit = crate::registry::lookup_kit(owner);
    if existing.is_some_and(|time| time != actor.locked_until_us)
        && !kit.is_some_and(|kit| kit.redirect_overrides_switch())
    {
        return Ok(None);
    }
    let deadline = match kit.map(|kit| kit.redirect_deadline(actor, ability_id, command, held)) {
        Some(Redirect::Bound(deadline)) => deadline,
        Some(Redirect::Query) | None => owner_opening()?,
    };
    Ok(deadline.filter(|&time| *timestamp_us <= time && time < actor.locked_until_us))
}

/// A bound but unavailable redirect suppresses the ordinary recovery query.
pub(crate) enum Redirect {
    Query,
    Bound(Option<u64>),
}
