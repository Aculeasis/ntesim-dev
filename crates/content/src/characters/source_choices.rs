//! Supported input choices shared by the source adapters.
use crate::simulation::SourceActionWindow;

pub(crate) fn approach(character: &str, action: &str) -> Result<(), String> {
    if crate::registry::lookup_kit(character).is_some_and(|kit| kit.supports_approach(action)) {
        Ok(())
    } else {
        Err("approach requires a supported Mint attack.".into())
    }
}

pub(crate) fn validate_window(
    character: &str,
    action: &str,
    window: SourceActionWindow,
) -> Result<(), String> {
    if crate::registry::lookup_kit(character).is_some_and(|kit| kit.source_window(action, window)) {
        return Ok(());
    }
    match window {
        SourceActionWindow::Swap => {
            return Err(
                "The swap window requires Lacrimosa's dash or skill, or Hotori's attack.".into(),
            );
        }
        SourceActionWindow::Attack => {
            return Err(format!("Unsupported attack input window for {character}."));
        }
        SourceActionWindow::Hold => {
            return Err(format!("Unsupported hold input window for {character}."));
        }
        _ => {}
    }
    super::player_inputs::validate(character, crate::simulation::PlayerInput::Jump).map_err(|_| {
        format!(
            "Unsupported {} input window for {character}.",
            window.label()
        )
    })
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
