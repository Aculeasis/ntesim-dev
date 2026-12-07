//! Model declarations for supported authored choices, shared by source adapters.
use super::{blackbird, chaos, chiz, daffodil, edgar, fadia, haniel, hathor};
use crate::HypothesisId;
use std::collections::BTreeMap;

/// Live execution initializes these owners even without an authored owner cast.
/// The frozen scheduled Studio adapter keeps its separate timing contract.
pub(crate) fn initial_assumptions(character: &str) -> BTreeMap<String, String> {
    match character {
        "character:1042" => [
            blackbird::clock::MODEL,
            blackbird::malice::MODEL,
            blackbird::cancel::MODEL,
        ]
        .into_iter()
        .map(|id| (id.into(), id.description().into()))
        .collect(),
        "character:1019" => super::mint::clock::source::assumptions(),
        "character:1036" => super::zankou::source_assumptions(),
        "character:1003" => super::sakiri::source_assumptions(),
        "character:1055" => {
            let id = super::jiuyuan::normal::MODEL;
            BTreeMap::from([(id.into(), id.description().into())])
        }
        "character:1075" => super::iroi::source_assumptions(),
        "character:1072" => [
            super::linko::skill::PET_HYPOTHESIS_ID,
            super::linko::skill::CHAIN_HYPOTHESIS_ID,
            crate::simulation::energy::LINKO_HIT_ENERGY_HYPOTHESIS_ID,
            HypothesisId::CombatPacketCycleAccrualV1,
        ]
        .into_iter()
        .map(|id| (id.into(), id.description().into()))
        .collect(),
        _ => BTreeMap::new(),
    }
}

pub(crate) fn assumptions(
    character: &str,
    action: &str,
    held: bool,
    stamina_profile: bool,
) -> BTreeMap<String, String> {
    let models: &[HypothesisId] = match (character, action, held) {
        ("character:1033", "dash", _) => &[super::adler::riposte::HYPOTHESIS_ID],
        ("character:1070", "dash", _) => &[super::aurelia::riposte::HYPOTHESIS_ID],
        ("character:1003", "dash", _) if stamina_profile => {
            &[super::sakiri::riposte::HYPOTHESIS_ID]
        }
        ("character:1070", "plunge", _) => &[
            super::aurelia::plunge::HYPOTHESIS_ID,
            crate::simulation::energy::AURELIA_DIRECT_PACKET_ENERGY_HYPOTHESIS_ID,
        ],
        (super::hotori::CHARACTER_ID, "plunge", _) => &[super::hotori::plunge::MODEL],
        (super::hotori::CHARACTER_ID, "attack", true) => &[super::hotori::katana::MODEL],
        ("character:1046", "dash" | "jump" | "plunge", _) => &[super::zero::secondary::MODEL],
        ("character:1036", "attack" | "dash" | "plunge" | "jump", _) => {
            &[super::zankou::forms::MODEL]
        }
        ("character:1019", "attack" | "plunge", true) => {
            &[super::mint::clock::MODEL, super::mint::hold::HYPOTHESIS_ID]
        }
        ("character:1019", "dash" | "plunge" | "jump", _) => &[super::mint::clock::MODEL],
        ("character:1042", "attack", true) => &[
            blackbird::clock::MODEL,
            blackbird::malice::MODEL,
            blackbird::branches::MODEL,
        ],
        ("character:1042", "jump", _) => &[
            blackbird::clock::MODEL,
            blackbird::malice::MODEL,
            blackbird::secondary::MODEL,
            blackbird::cancel::MODEL,
        ],
        ("character:1071", "jump", _) => &[
            chaos::clock::MODEL,
            chaos::resources::MODEL,
            chaos::secondary::MODEL,
            chaos::cancel::JUMP,
        ],
        ("character:1010", "jump", _) => &[super::nanally::clock::MODEL],
        ("character:1071", "attack", true) => &[
            chaos::clock::MODEL,
            chaos::resources::MODEL,
            chaos::verdict::MODEL,
            chaos::cancel::COMBO,
            chaos::cancel::CONTINUATION,
        ],
        ("character:1054", "attack", true) => &[
            daffodil::clock::MODEL,
            daffodil::clock::cancel::MODEL,
            daffodil::secondary::MODEL,
            daffodil::held::MODEL,
        ],
        ("character:1020", "attack", true) => &[haniel::clock::MODEL, haniel::cannon::MODEL],
        ("character:1073", "attack", true) => &[
            chiz::clock::MODEL,
            chiz::pressed::MODEL,
            chiz::finance::MODEL,
            chiz::cancel::MODEL,
            chiz::secondary::MODEL,
            chiz::barren::MODEL,
        ],
        ("character:1042", "dash" | "plunge", _) => &[
            blackbird::clock::MODEL,
            blackbird::malice::MODEL,
            blackbird::secondary::MODEL,
        ],
        ("character:1071", "dash", _) => &[
            chaos::clock::MODEL,
            chaos::resources::MODEL,
            chaos::secondary::MODEL,
        ],
        ("character:1054", "dash" | "plunge" | "jump", _) => &[
            daffodil::clock::MODEL,
            daffodil::clock::cancel::MODEL,
            daffodil::secondary::MODEL,
        ],
        ("character:1020", "dash" | "plunge" | "jump", _) => {
            &[haniel::clock::MODEL, haniel::secondary::MODEL]
        }
        ("character:1073", "dash" | "plunge" | "jump", _) => &[
            chiz::clock::MODEL,
            chiz::pressed::MODEL,
            chiz::finance::MODEL,
            chiz::cancel::MODEL,
            chiz::secondary::MODEL,
        ],
        ("character:1025", "plunge", _) => &[hathor::air::MODEL],
        ("character:1075", "attack", true) => &[
            super::iroi::clock::MODEL,
            super::iroi::branch::HYPOTHESIS_ID,
        ],
        ("character:1075", "skill", true) => &[
            super::iroi::clock::MODEL,
            super::iroi::regression::HYPOTHESIS_ID,
        ],
        ("character:1075", "burst", _) => {
            &[super::iroi::clock::MODEL, super::iroi::dream::HYPOTHESIS_ID]
        }
        ("character:1075", "dash" | "plunge" | "jump", _) => &[
            super::iroi::clock::MODEL,
            super::iroi::riposte::HYPOTHESIS_ID,
            super::iroi::plunge::HYPOTHESIS_ID,
        ],
        ("character:1057", "dash" | "plunge" | "jump", _) => {
            &[super::akane::clock::MODEL, super::akane::secondary::MODEL]
        }
        ("character:1090", "dash" | "plunge" | "jump" | "special", _) => {
            &[super::elyms::clock::MODEL, super::elyms::secondary::MODEL]
        }
        ("character:1090", "attack", true) => {
            &[super::elyms::clock::MODEL, super::elyms::secondary::MODEL]
        }
        (super::exe::ID, _, _) => &[super::exe::MODEL],
        _ => &[],
    };
    models
        .iter()
        .map(|id| ((*id).into(), id.description().into()))
        .collect()
}

pub(crate) fn approach(character: &str, action: &str) -> Result<(), String> {
    if character == "character:1019" && action == "attack" {
        Ok(())
    } else {
        Err("approach requires a supported Mint attack.".into())
    }
}

pub(crate) fn window_assumptions(
    character: &str,
    window: crate::simulation::SourceActionWindow,
) -> Result<BTreeMap<String, String>, String> {
    use crate::simulation::SourceActionWindow;
    if character == "character:1055"
        && matches!(
            window,
            SourceActionWindow::Attack | SourceActionWindow::Dash
        )
    {
        return Ok(initial_assumptions(character));
    }
    if character == super::hotori::CHARACTER_ID
        && matches!(
            window,
            SourceActionWindow::Attack | SourceActionWindow::Swap
        )
    {
        return Ok(BTreeMap::from([(
            super::hotori::katana::MODEL.as_str().into(),
            super::hotori::katana::MODEL.description().into(),
        )]));
    }
    if window == SourceActionWindow::Attack {
        return Err(format!("Unsupported attack input window for {character}."));
    }
    if window == crate::simulation::SourceActionWindow::Hold {
        return if matches!(
            character,
            "character:1042" | "character:1071" | "character:1054" | "character:1036"
        ) {
            Ok(assumptions(character, "attack", true, false))
        } else {
            Err(format!("Unsupported hold input window for {character}."))
        };
    }
    super::player_inputs::validate(character, crate::simulation::PlayerInput::Jump).map_err(
        |_| {
            format!(
                "Unsupported {} input window for {character}.",
                window.label()
            )
        },
    )?;
    Ok(assumptions(character, "jump", false, false))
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
        .map_or(actor.locked_until_us, |(deadline, _)| {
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
    action
        .model_assumptions
        .extend(assumptions(character, "plunge", false, false));
    Ok(Some(action))
}
