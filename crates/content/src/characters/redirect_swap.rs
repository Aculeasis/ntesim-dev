use crate::simulation::{GameActionCommand, GameScenarioRequest, state::ActorRuntime};

/// Some Skills project the notify delay and World duration into one deadline
/// at admission. Only the remaining delay progresses during a World pause.
pub(crate) struct ContinuingSkill<'a> {
    pub cooldowns: &'a mut ntesim_core::kernel::timing::ProjectedDeadlines<String>,
    pub world_us: u64,
    pub delta_us: u64,
}

impl ContinuingSkill<'_> {
    pub(crate) fn advance_marker(self, ability: &str, cooldown_us: u64) -> Option<u64> {
        let remaining = self.cooldowns.remaining_us(ability)?;
        let progress = remaining.saturating_sub(cooldown_us).min(self.delta_us);
        if progress == 0 {
            return None;
        }
        let ready = self.cooldowns.get(ability)? - progress;
        self.cooldowns.insert(ability.into(), ready);
        Some(ready)
    }
}

pub(crate) fn deadline(
    request: &GameScenarioRequest,
    actor: &ActorRuntime,
    now: u64,
    existing: Option<u64>,
) -> Result<Option<u64>, String> {
    if !request.uses_source_timing() || actor.locked_until_us <= now {
        return Ok(None);
    }
    let Some(command) = actor.redirect_cast else {
        return Ok(None);
    };
    let Some(GameActionCommand::InvokeAbility { timestamp_us, .. }) = request.actions.get(command)
    else {
        return Ok(None);
    };
    if *timestamp_us != actor.last_action_start_us {
        return Ok(None);
    }
    let hold = request
        .hold_inputs
        .get(&command)
        .map_or(0, |h| h.duration_us);
    if actor
        .character
        .kit()
        .is_some_and(|kit| kit.owns_skill_switch(actor, command, hold != 0))
    {
        return Ok(None);
    }
    // A gate equal to recovery is the default for an unbound switch.
    let opening = match existing {
        Some(gate) if gate != actor.locked_until_us => gate.max(*timestamp_us),
        _ => timestamp_us
            .checked_add(hold)
            .ok_or("Skill switch deadline overflow")?,
    };
    Ok((opening < actor.locked_until_us).then_some(opening))
}
