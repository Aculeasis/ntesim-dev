//! Supported input choices shared by the source adapters.
use super::{blackbird, chiz, daffodil, edgar, fadia, haniel, hathor};

pub(crate) fn approach(character: &str, action: &str) -> Result<(), String> {
    if character == "character:1019" && action == "attack" {
        Ok(())
    } else {
        Err("approach requires a supported Mint attack.".into())
    }
}

pub(crate) fn validate_window(
    character: &str,
    window: crate::simulation::SourceActionWindow,
) -> Result<(), String> {
    use crate::simulation::SourceActionWindow;
    if character == "character:1055"
        && matches!(
            window,
            SourceActionWindow::Attack | SourceActionWindow::Dash
        )
    {
        return Ok(());
    }
    if character == super::hotori::CHARACTER_ID
        && matches!(
            window,
            SourceActionWindow::Attack | SourceActionWindow::Swap
        )
    {
        return Ok(());
    }
    if window == SourceActionWindow::Attack {
        return Err(format!("Unsupported attack input window for {character}."));
    }
    if window == crate::simulation::SourceActionWindow::Hold {
        return if matches!(
            character,
            "character:1042" | "character:1071" | "character:1054" | "character:1036"
        ) {
            Ok(())
        } else {
            Err(format!("Unsupported hold input window for {character}."))
        };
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
    super::hotori::katana::recovery_lock(actor, "GA_Jin_Melee", now_us)
        .or_else(|| {
            super::hotori::skill::normal_followup(actor, "GA_Jin_Melee", now_us)
                .filter(|_| source_timing)
        })
        .or_else(|| {
            super::lacrimosa::skill::recovery_override(actor, "GA_Lacrimosa_Melee", now_us)
                .filter(|_| source_timing)
        })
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
    let packet = match character {
        super::hotori::CHARACTER_ID => super::hotori::plunge::NORMAL,
        "character:1019" => super::mint::plunge::PACKET,
        "character:1036" => super::zankou::secondary::PLUNGE,
        "character:1075" => super::iroi::plunge::PACKET,
        "character:1042" => blackbird::secondary::PLUNGE,
        "character:1046" => super::zero::secondary::PLUNGE,
        "character:1073" => chiz::secondary::PLUNGE,
        "character:1054" => daffodil::secondary::PLUNGE,
        "character:1021" => edgar::secondary::PLUNGE,
        "character:1039" => fadia::secondary::PLUNGE,
        "character:1020" => haniel::secondary::PLUNGE,
        "character:1025" => hathor::air::PACKET,
        "character:1090" => super::elyms::secondary::PLUNGE,
        "character:1072" => super::linko::skill::PLUNGE,
        "character:1070" => super::aurelia::plunge::PACKET,
        _ => return Ok(None),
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
    if character == "character:1070" {
        *hit_delay_us = super::aurelia::plunge::CONTACT_US;
        *recovery_us = super::aurelia::plunge::RECOVERY_US;
        action.advance_us = *recovery_us;
    }
    Ok(Some(action))
}
