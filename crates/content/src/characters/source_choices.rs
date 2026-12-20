//! Supported input choices shared by the source adapters.

pub(crate) fn approach(character: &str, action: &str) -> Result<(), String> {
    if crate::registry::lookup_kit(character).is_some_and(|kit| kit.supports_approach(action)) {
        Ok(())
    } else {
        Err("approach requires a supported Mint attack.".into())
    }
}

/// Full source recovery must also pass later owner-specific next-Normal gates.
pub(crate) fn completion_deadline(
    actor: &crate::simulation::state::ActorRuntime,
    now_us: u64,
    source_timing: bool,
) -> u64 {
    actor
        .character
        .kit()
        .and_then(|kit| kit.completion_gate(actor, now_us, source_timing))
        .map_or(actor.locked_until_us, |deadline| {
            actor.locked_until_us.max(deadline)
        })
}

/// Bind an already implemented Normal-family airborne row. Its owner still
/// derives landing contacts, recovery, resources and recipients from the profile.
pub(crate) fn plunge(
    character: &str,
    normal: &crate::build::PublicAction,
) -> Result<Option<crate::build::PublicAction>, String> {
    let Some((packet, timing)) =
        crate::registry::lookup_kit(character).and_then(|kit| kit.normal_plunge())
    else {
        return Ok(None);
    };
    let mut action = normal.clone();
    let crate::simulation::GameActionCommand::InvokeAbility {
        damage_effect_id,
        hit_delay_us,
        recovery_us,
        ..
    } = &mut action.command
    else {
        return Err("A source plunge requires an ordinary ability descriptor.".into());
    };
    *damage_effect_id = packet.into();
    if let Some((contact, recovery)) = timing {
        *hit_delay_us = contact;
        *recovery_us = recovery;
        action.advance_us = *recovery_us;
    }
    Ok(Some(action))
}
