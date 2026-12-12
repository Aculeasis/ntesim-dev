use super::*;

// Ability provenance precedes packet resolution; packet legality follows it.
// Keeping both stages preserves the caller's diagnostic and mutation order.
pub(crate) fn normal_action_override(
    config: &GameActorConfig,
    actor: &ActorRuntime,
    now: u64,
) -> Option<crate::runtime_api::NormalActionOverride> {
    let kit = lookup_kit(&config.character_id)?;
    kit.normal_action_override(actor, now).or_else(|| {
        actor
            .aiming
            .then(|| kit.aim_packet())
            .flatten()
            .map(|packet| crate::runtime_api::NormalActionOverride {
                packet,
                role: None,
                timing: None,
            })
    })
}

pub(crate) fn held_normal_override(
    request: &GameScenarioRequest,
    command_index: usize,
    actor: &ActorRuntime,
    time_us: u64,
) -> Result<Option<crate::runtime_api::NormalActionOverride>, String> {
    let Some(&input) = request.hold_inputs.get(&command_index) else {
        return Ok(None);
    };
    match actor.character.kit() {
        Some(kit) => kit.held_normal(request, command_index, actor, input, time_us),
        None => crate::registry::traits::unsupported_hold(input),
    }
}

fn held_recovery_override(
    request: &GameScenarioRequest,
    actor: &ActorRuntime,
    ability: &str,
    input: Option<crate::simulation::GameHoldInput>,
    now: u64,
) -> Result<Option<u64>, String> {
    match (input, actor.character.kit()) {
        (Some(input), Some(kit)) => kit.held_recovery(request, actor, ability, input, now),
        _ => Ok(None),
    }
}

pub(crate) fn held_input_window(
    request: &GameScenarioRequest,
    actor: &ActorRuntime,
    now: u64,
) -> Result<u64, String> {
    actor
        .character
        .kit()
        .and_then(|kit| kit.held_input_window(request, actor, now))
        .ok_or("Unsupported owner hold input window.")?
}

pub(crate) fn validate_back_dash_binding(
    request: &crate::simulation::GameScenarioRequest,
    config: &GameActorConfig,
) -> Result<(), String> {
    if let Some(kit) = lookup_kit(&config.character_id)
        && kit.back_dash(request)?
    {
        Ok(())
    } else {
        Err("no owner Back Dodge binding".into())
    }
}

pub(crate) fn on_committed_player_input(
    ctx: &mut crate::runtime_api::CallbackContext<'_>,
    command_index: usize,
    actor: usize,
    input: crate::simulation::PlayerInput,
) -> Result<(), String> {
    lookup_kit(&ctx.request.actors[actor].character_id).map_or(Ok(()), |kit| {
        kit.committed_input(ctx, command_index, actor, input)
    })
}

pub(crate) fn validate_source_held_opener(
    config: &GameActorConfig,
    actor: &ActorRuntime,
    command: &crate::simulation::GameActionCommand,
    hold: crate::simulation::GameHoldInput,
    now: u64,
) -> Result<bool, String> {
    if let crate::simulation::GameActionCommand::InvokeAbility { ability_id, .. } = command
        && let Some(kit) =
            lookup_kit(&config.character_id).filter(|kit| kit.held_starts_with_normal(ability_id))
    {
        kit.validate_held_opener(actor, hold, now)?;
        return Ok(true);
    }
    Ok(false)
}

pub(crate) fn input_recovery(
    request: &GameScenarioRequest,
    config: &GameActorConfig,
    actor: &ActorRuntime,
    input: &crate::runtime_api::RecoveryInput<'_>,
    now_us: u64,
    phase: crate::runtime_api::RecoveryPhase,
) -> Result<Option<u64>, String> {
    use crate::runtime_api::RecoveryPhase;
    if input.ability == "switch_actor" {
        return switch_recovery(request, config, actor, now_us).map(|(deadline, _)| deadline);
    }
    let held = if input.hold.is_some()
        && phase == RecoveryPhase::Lookahead
        && lookup_kit(&config.character_id)
            .is_some_and(|kit| kit.held_starts_with_normal(input.ability))
    {
        Ok(None)
    } else {
        held_recovery_override(request, actor, input.ability, input.hold, now_us)
    };
    match phase {
        RecoveryPhase::Lookahead => match held {
            Ok(Some(gate)) => Ok(Some(gate)),
            _ => ordinary_input_recovery(request, config, actor, input, now_us),
        },
        RecoveryPhase::Admission => Ok(held?.or(ordinary_input_recovery(
            request, config, actor, input, now_us,
        )?)),
    }
}

pub(crate) fn switch_recovery(
    request: &GameScenarioRequest,
    config: &GameActorConfig,
    actor: &ActorRuntime,
    now_us: u64,
) -> Result<(Option<u64>, bool), String> {
    let opening = |ability| {
        ordinary_input_recovery(
            request,
            config,
            actor,
            &crate::runtime_api::RecoveryInput {
                ability,
                ..Default::default()
            },
            now_us,
        )
    };
    let existing = opening("switch_actor")?;
    let redirect = crate::characters::redirect_swap::deadline(
        request,
        config,
        actor,
        now_us,
        existing,
        || opening(crate::characters::redirect_swap::INPUT),
    )?;
    Ok((redirect.or(existing), redirect.is_some()))
}

fn ordinary_input_recovery(
    request: &GameScenarioRequest,
    config: &GameActorConfig,
    actor: &ActorRuntime,
    input: &crate::runtime_api::RecoveryInput<'_>,
    now_us: u64,
) -> Result<Option<u64>, String> {
    let ability_id = input.ability;
    if ability_id == "switch_actor"
        && actor.single_support_start_us == Some(actor.last_action_start_us)
        && let Some(_profile) =
            lookup_kit(&config.character_id).and_then(|kit| kit.single_packet_support_for(request))
    {
        return Ok(Some(actor.switch_action_locked_until_us));
    }
    let Some(kit) = lookup_kit(&config.character_id) else {
        return Ok(None);
    };
    Ok(kit
        .cancel_recovery(request, actor, ability_id, now_us)?
        .or_else(|| kit.recovery_for_input(request, actor, input, now_us)))
}

pub(crate) fn validate_player_input(
    request: &GameScenarioRequest,
    config: &GameActorConfig,
    input: crate::simulation::PlayerInput,
) -> Result<(), String> {
    lookup_kit(&config.character_id).map_or(Ok(()), |kit| kit.validate_player_input(request, input))
}

pub(crate) fn native_action_inputs<'a>(
    request: &'a GameScenarioRequest,
    packets: &'a [Option<crate::simulation::metadata::ActionPacketMetadata>],
) -> impl Iterator<Item = (usize, &'a crate::simulation::GameActionCommand)> {
    request
        .actions
        .iter()
        .zip(packets)
        .enumerate()
        .filter_map(|(index, (action, packet))| {
            (!packet
                .as_ref()
                .is_some_and(|p| p.is_authored_research_packet()))
            .then_some((index, action))
        })
}

pub(crate) fn validate_action_inputs(
    request: &GameScenarioRequest,
    packets: &[Option<crate::simulation::metadata::ActionPacketMetadata>],
) -> Result<(), String> {
    crate::characters::blackbird::form::validate_inputs(request)?;
    crate::characters::chaos::form::validate(request)?;
    crate::characters::chaos::support::validate(request)?;
    crate::characters::chaos::secondary::validate(request)?;
    crate::characters::chaos::remora::validate_inputs(request)?;
    crate::characters::akane::passive::validate_inputs(request)?;
    crate::characters::akane::secondary::validate(request)?;
    crate::characters::elyms::secondary::validate(request)?;
    crate::characters::chaos::verdict::validate(request, packets)?;
    crate::characters::blackbird::branches::validate_packets(packets)?;
    crate::characters::chiz::secondary::validate(request)?;
    crate::characters::chiz::barren::validate(request)?;
    crate::characters::mint::clock::validate(request)?;
    crate::characters::daffodil::secondary::validate(request)?;
    crate::characters::nanally::plunge::validate(request)?;
    crate::characters::nanally::clock::held::validate(request)?;
    crate::characters::edgar::secondary::validate(request, packets)?;
    crate::characters::fadia::clock::validate(request, packets)?;
    crate::characters::haniel::clock::validate(request, packets)?;
    crate::characters::hathor::clock::validate(request, packets)?;
    crate::characters::hathor::gaze::validate(request)?;
    validate_holds(request, packets)?;
    crate::characters::hathor::branch::validate(request)?;
    crate::characters::linko::skill::validate_inputs(request)?;
    crate::characters::exe::combat::validate_inputs(request)?;
    crate::characters::hathor::burst::validate(request)?;
    crate::characters::hathor::air::validate(request)?;
    Ok(())
}

fn validate_holds(
    request: &GameScenarioRequest,
    packets: &[Option<crate::simulation::metadata::ActionPacketMetadata>],
) -> Result<(), String> {
    use crate::simulation::GameActionCommand::{InvokeAbility, SwitchActor};

    for (&command, input) in &request.hold_inputs {
        let action = request.actions.get(command);
        if input.reserved_stocks.is_some() && !matches!(action, Some(InvokeAbility { .. })) {
            return Err("hold reserved_stocks requires an InvokeAbility".into());
        }
        match action {
            Some(InvokeAbility {
                actor_index,
                timestamp_us,
                ability_id,
                damage_effect_id,
                ..
            }) => {
                let kit =
                    lookup_kit(&request.actors[*actor_index].character_id).ok_or_else(|| {
                        if input.reserved_stocks.is_some() {
                            "hold reserved_stocks has no supported owner".into()
                        } else {
                            format!("hold_inputs index {command} has no supported owner binding")
                        }
                    })?;
                kit.validate_hold_stock_selection(input)?;
                kit.validate_held_ability(&crate::runtime_api::HeldAbilityContext {
                    request,
                    command,
                    input,
                    ability_id,
                    damage_effect_id,
                    timestamp_us: *timestamp_us,
                    metadata: packets[command].as_ref(),
                })?;
            }
            Some(SwitchActor {
                target_actor_index, ..
            }) => {
                let kit = lookup_kit(&request.actors[*target_actor_index].character_id)
                    .ok_or_else(|| {
                        format!("hold_inputs index {command} must identify an InvokeAbility")
                    })?;
                kit.validate_held_entry(request, command)?;
            }
            _ => {
                return Err(format!(
                    "hold_inputs index {command} must identify an InvokeAbility"
                ));
            }
        }
    }
    Ok(())
}

pub(crate) fn validate_plunge_binding(
    character: &str,
    ctx: &crate::runtime_api::PlungeInputContext<'_>,
) -> Result<(), String> {
    lookup_kit(character)
        .ok_or("no supported owner plunge binding")?
        .validate_plunge(ctx)
}

pub(crate) fn on_player_input(
    request: &GameScenarioRequest,
    config: &GameActorConfig,
    actor: &mut ActorRuntime,
    input: crate::simulation::PlayerInput,
) -> Result<(), String> {
    lookup_kit(&config.character_id)
        .map_or(Ok(()), |kit| kit.on_player_input(request, actor, input))
}

pub(crate) fn validate_player_input_state(
    request: &GameScenarioRequest,
    config: &GameActorConfig,
    actor: &ActorRuntime,
) -> Result<(), String> {
    lookup_kit(&config.character_id).map_or(Ok(()), |kit| {
        kit.validate_player_input_state(request, actor)
    })
}
