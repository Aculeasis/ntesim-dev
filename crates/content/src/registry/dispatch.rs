use super::lookup_kit;
use super::traits::CharacterKit;
use crate::runtime_api::{
    ActorHitContext, BreakContext, BreakModifiers, CastContext, DamageContext, HitContext,
    HitModifiers, RecipientContext,
};
use crate::simulation::metadata::{ActionCategory, ActionPacketMetadata, PacketMetadata};
use crate::simulation::state::{ActorRuntime, GameSimulatorState};
use crate::simulation::{ExactFraction, GameActorConfig, GameScenarioRequest};
use ntesim_data::reaction_values::ReactionResult;
use std::sync::Arc;

pub(crate) fn static_hp(
    character: &str,
    awakening: &ntesim_data::AwakeningSelection,
) -> Option<crate::build::CharacterStaticHp> {
    lookup_kit(character).and_then(|kit| kit.static_hp(awakening))
}

pub(crate) fn skill_gear_trigger_on_finish(
    request: &GameScenarioRequest,
    config: &GameActorConfig,
) -> bool {
    lookup_kit(&config.character_id).is_some_and(|kit| kit.skill_gear_trigger_on_finish(request))
}

pub(crate) fn on_cast(ctx: &mut CastContext<'_>) -> Result<(), String> {
    let Some(kit) = lookup_kit(&ctx.config.character_id) else {
        return Ok(());
    };
    if let Some(profile) = kit.single_packet_support_for(ctx.request)
        && ctx.ability_id == profile.entry.ability_id
        && matches!(
            ctx.request.actions.get(ctx.command_index),
            Some(crate::simulation::GameActionCommand::SwitchActor { .. })
        )
    {
        ctx.scope_primary_aoe(profile.entry.damage_effect_id)?;
        ctx.actor.single_support_contact = Some(ctx.command_index);
        if ctx.actor_index == ctx.active_actor_index {
            ctx.actor.single_support_start_us = Some(ctx.time_us);
            ctx.actor.switch_action_locked_until_us = ctx
                .time_us
                .checked_add(profile.switch_gate_us)
                .ok_or("Support switch gate overflow")?;
        }
    }
    kit.on_cast(ctx)
}

pub(crate) fn cooldown_override(
    config: &GameActorConfig,
    actor: &ActorRuntime,
    ability_id: &str,
    damage_effect_id: &str,
) -> Option<u64> {
    lookup_kit(&config.character_id)?.cooldown_override(actor, ability_id, damage_effect_id)
}

pub(crate) fn reads_owned_status_counts(character_id: &str) -> bool {
    lookup_kit(character_id).is_some_and(CharacterKit::reads_owned_status_counts)
}

pub(crate) fn preserves_cooldown(
    config: &GameActorConfig,
    ability_id: &str,
    damage_effect_id: &str,
) -> bool {
    lookup_kit(&config.character_id)
        .is_some_and(|kit| kit.preserves_cooldown(ability_id, damage_effect_id))
}

pub(crate) fn utility_invocation(
    config: &GameActorConfig,
    actor: &ActorRuntime,
    ability: &str,
    now: u64,
) -> Option<crate::runtime_api::UtilityInvocation> {
    lookup_kit(&config.character_id).and_then(|kit| kit.utility_invocation(actor, ability, now))
}

pub(crate) fn source_command(
    request: &GameScenarioRequest,
    config: &GameActorConfig,
    actor: &ActorRuntime,
    mut command: crate::simulation::GameActionCommand,
) -> Result<crate::simulation::GameActionCommand, String> {
    if let Some(kit) = lookup_kit(&config.character_id) {
        kit.select_source_command(request, actor, &mut command)?;
    }
    Ok(command)
}

pub(crate) fn entry_action(
    request: &GameScenarioRequest,
    state: &crate::simulation::state::GameSimulatorState,
    old: usize,
    new: usize,
    qualified_support: bool,
) -> Result<Option<crate::runtime_api::OwnerEntryAction>, String> {
    lookup_kit(&request.actors[new].character_id).map_or(Ok(None), |kit| {
        kit.entry_action(request, state, old, new, qualified_support)
    })
}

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
        None => super::traits::unsupported_hold(input),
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

pub(crate) fn validate_parry(
    request: &GameScenarioRequest,
    config: &GameActorConfig,
) -> Result<(), String> {
    lookup_kit(&config.character_id)
        .filter(|kit| kit.parry_input().is_some())
        .ok_or("unsupported parry/combat-transition owner")?
        .validate_parry(request, config)
}

pub(crate) fn parry_actor(
    ctx: &mut crate::runtime_api::CallbackContext<'_>,
    actor: usize,
    event: usize,
) -> Result<crate::simulation::GameActorParryReceipt, String> {
    lookup_kit(&ctx.request.actors[actor].character_id)
        .ok_or("unsupported parry/combat-transition owner")?
        .parry_actor(ctx, actor, event)
}

pub(crate) fn validate_combat_transition(
    _request: &GameScenarioRequest,
    config: &GameActorConfig,
) -> Result<(), String> {
    lookup_kit(&config.character_id)
        .filter(|kit| kit.supports_combat_transition())
        .map(|_| ())
        .ok_or_else(|| "unsupported parry/combat-transition owner".into())
}

pub(crate) fn combat_transition(
    ctx: &mut crate::runtime_api::CallbackContext<'_>,
    actor: usize,
    event: usize,
) -> Result<crate::simulation::GameActorCombatTransitionReceipt, String> {
    lookup_kit(&ctx.request.actors[actor].character_id)
        .ok_or("unsupported parry/combat-transition owner")?
        .combat_transition(ctx, actor, event)
}

pub(crate) fn validate_interrupt(
    request: &GameScenarioRequest,
    config: &GameActorConfig,
) -> Result<(), String> {
    lookup_kit(&config.character_id)
        .ok_or("unsupported interruption owner")?
        .validate_interrupt(request)
}

pub(crate) fn interrupt_actor(
    ctx: &mut crate::runtime_api::CallbackContext<'_>,
    actor_index: usize,
    event_index: usize,
) -> Result<crate::simulation::GameActorInterruptReceipt, String> {
    lookup_kit(&ctx.request.actors[actor_index].character_id)
        .ok_or("unsupported interruption owner")?
        .interrupt(ctx, actor_index, event_index)
}

pub(crate) fn requires_stamina_for_critical_dodge(config: &GameActorConfig) -> bool {
    lookup_kit(&config.character_id).is_some_and(|kit| {
        !matches!(
            kit.inputs().stamina,
            super::traits::StaminaProfile::Optional
        )
    })
}

pub(crate) fn on_critical_dodge(ctx: &mut CastContext<'_>) -> Result<(), String> {
    lookup_kit(&ctx.config.character_id).map_or(Ok(()), |kit| kit.on_critical_dodge(ctx))
}

pub(crate) fn validate_ability_admission(
    request: &GameScenarioRequest,
    config: &GameActorConfig,
    actor: &ActorRuntime,
    ability: &str,
    now: u64,
) -> Result<(), String> {
    lookup_kit(&config.character_id).map_or(Ok(()), |kit| {
        kit.validate_ability_admission(request, config, actor, ability, now)
    })
}

/// Located owner rule and packet description of one admitted action; recording
/// owners consume this without the simulation layer naming them.
pub(crate) struct RecordedAdmission<'a> {
    pub(crate) owner: usize,
    pub(crate) command_index: usize,
    pub(crate) ability_id: &'a str,
    pub(crate) array_index: usize,
    pub(crate) damage_effect_id: &'a str,
    pub(crate) atk_rate: ntesim_core::formula::Ratio,
    pub(crate) scaling_stat: crate::simulation::NativeScalingStat,
    pub(crate) hit_delay_us: u64,
    pub(crate) metadata: &'a crate::simulation::metadata::ActionPacketMetadata,
}

pub(crate) fn observe_recorded_admission(
    request: &GameScenarioRequest,
    state: &mut crate::simulation::state::GameSimulatorState,
    trace: &mut crate::simulation::GameTrace,
    origin: crate::simulation::admission::AdmissionOrigin,
    admission: RecordedAdmission<'_>,
) -> Result<(), String> {
    crate::characters::hotori::replay::observe_admission(request, state, trace, origin, admission)
}

pub(crate) fn resource_admission_failure(
    request: &GameScenarioRequest,
    command: usize,
    config: &GameActorConfig,
    actor: &ActorRuntime,
    ability: &str,
    now: u64,
    stamina: Option<&crate::simulation::CombatStaminaReport>,
) -> Option<crate::simulation::rejection::AdmissionFailure> {
    lookup_kit(&config.character_id)?
        .resource_admission_failure(request, command, actor, ability, now, stamina)
}

pub(crate) fn fixed_crit_encoding(effect: &str) -> Option<(ExactFraction, ExactFraction)> {
    crate::characters::packet_semantics::fixed_crit_encoding(effect)
}

pub(crate) fn validate_packet_admission(
    config: &GameActorConfig,
    actor: &ActorRuntime,
    ability: &str,
    packet_effect: &str,
    time_us: u64,
) -> Result<(), String> {
    lookup_kit(&config.character_id).map_or(Ok(()), |kit| {
        kit.validate_packet_admission(config, actor, ability, packet_effect, time_us)
    })
}

pub(crate) fn damage_bonus(
    ctx: &DamageContext<'_>,
    bonus: HitModifiers,
) -> Result<HitModifiers, String> {
    match lookup_kit(&ctx.config.character_id) {
        Some(kit) => kit.damage_bonus(ctx, bonus),
        None => Ok(bonus),
    }
}

pub(crate) fn crit_bonus(ctx: &DamageContext<'_>) -> Result<ExactFraction, String> {
    lookup_kit(&ctx.config.character_id)
        .map_or_else(|| ExactFraction::new(0, 1), |kit| kit.crit_bonus(ctx))
}

pub(crate) fn crit_rate_bonus(ctx: &DamageContext<'_>) -> Result<ExactFraction, String> {
    lookup_kit(&ctx.config.character_id)
        .map_or_else(|| ExactFraction::new(0, 1), |kit| kit.crit_rate_bonus(ctx))
}

pub(crate) fn defense_ignore(ctx: &DamageContext<'_>) -> Result<ExactFraction, String> {
    lookup_kit(&ctx.config.character_id)
        .map_or_else(|| ExactFraction::new(0, 1), |kit| kit.defense_ignore(ctx))
}

pub(crate) fn break_efficiency_bonus(
    config: &GameActorConfig,
    actor: &ActorRuntime,
    command_index: usize,
    ability: &str,
) -> Result<ExactFraction, String> {
    lookup_kit(&config.character_id).map_or(ExactFraction::new(0, 1), |kit| {
        kit.break_efficiency_bonus(config, actor, command_index, ability)
    })
}

pub(crate) fn break_modifiers(ctx: &BreakContext<'_>) -> Result<BreakModifiers, String> {
    lookup_kit(&ctx.config.character_id)
        .map_or_else(BreakModifiers::neutral, |kit| kit.break_modifiers(ctx))
}

pub(crate) fn cast_buff_duration(config: &GameActorConfig, ability: &str) -> Option<u64> {
    lookup_kit(&config.character_id).and_then(|kit| kit.cast_buff_duration(config, ability))
}

pub(crate) fn on_hit(ctx: &mut ActorHitContext<'_>) -> Result<(), String> {
    let Some(kit) = lookup_kit(&ctx.config.character_id) else {
        return Ok(());
    };
    if let Some(profile) = kit.single_packet_support_for(ctx.request)
        && ctx.damage_effect_id == profile.entry.damage_effect_id
        && ctx.actor.single_support_contact == Some(ctx.command_index)
        && ctx.applied_hp_loss > 0
    {
        ctx.actor.single_support_contact = None;
        if ctx.actor_index == ctx.active_actor_index
            && ctx.actor.single_support_start_us == Some(ctx.actor.last_action_start_us)
            && ctx.queue.event_replay().is_none()
        {
            ctx.actor.locked_until_us = ctx
                .actor
                .locked_until_us
                .checked_add(profile.connected_pause_us)
                .ok_or("Support recovery overflow")?;
            ctx.actor.switch_action_locked_until_us = ctx
                .actor
                .switch_action_locked_until_us
                .checked_add(profile.connected_pause_us)
                .ok_or("Support switch gate overflow")?;
        }
        kit.on_single_support_contact(ctx.actor)?;
    }
    kit.on_hit(ctx)
}

pub(crate) fn validate_unmodeled_scorch_dot_delivery(
    source_config: &GameActorConfig,
    source_actor: &ActorRuntime,
) -> Result<(), String> {
    lookup_kit(&source_config.character_id).map_or(Ok(()), |kit| {
        kit.validate_unmodeled_scorch_dot_delivery(source_actor)
    })
}

pub(crate) fn on_hp_loss_hit(ctx: &mut CastContext<'_>) -> Result<(), String> {
    lookup_kit(&ctx.config.character_id).map_or(Ok(()), |kit| kit.on_hp_loss_hit(ctx))
}

pub(crate) fn packet_cycle_grant(
    config: &GameActorConfig,
    effect: &str,
    group: Option<&str>,
) -> Result<Option<ExactFraction>, String> {
    if !lookup_kit(&config.character_id).is_some_and(|kit| kit.grants_packet_cycle(effect, group)) {
        return Ok(None);
    }
    ntesim_data::native_damage::cycle_add(ntesim_data::skill_levels::frozen::tables(), effect)?
        .map(crate::simulation::native_fraction)
        .transpose()
}

pub(crate) fn classify_party_support(
    request: &GameScenarioRequest,
    state: &GameSimulatorState,
    source: usize,
    metadata: &mut Arc<ActionPacketMetadata>,
) {
    if !metadata.action.categories.contains(&ActionCategory::Qte) {
        return;
    }
    let world_time_us = state.mode_clock.relative_us();
    for (owner, (config, runtime)) in request.actors.iter().zip(&state.actors).enumerate() {
        if owner != source
            && runtime.hp > 0
            && let Some(kit) = lookup_kit(&config.character_id)
        {
            kit.classify_ally_support(runtime, world_time_us, metadata);
        }
    }
}

pub(crate) fn hit_reaction(
    request: &GameScenarioRequest,
    state: &GameSimulatorState,
    actor: usize,
    command: usize,
    effect: &str,
) -> Result<Option<(usize, ReactionResult)>, String> {
    lookup_kit(&request.actors[actor].character_id).map_or(Ok(None), |kit| {
        kit.hit_reaction(request, actor, &state.actors[actor], command, effect)
    })
}

pub(crate) fn hexed_modifiers(
    request: &GameScenarioRequest,
    state: &GameSimulatorState,
) -> Option<crate::runtime_api::HexedModifiers> {
    request
        .actors
        .iter()
        .zip(&state.actors)
        .filter(|(_, actor)| actor.hp > 0)
        .find_map(|(config, _)| lookup_kit(&config.character_id)?.hexed_modifiers())
}

pub(crate) fn support_charge_actor(
    config: &GameActorConfig,
    actors: &[ActorRuntime],
    actor: usize,
    command: usize,
    packet: &PacketMetadata,
) -> Result<Option<usize>, String> {
    lookup_kit(&config.character_id).map_or(Ok(None), |kit| {
        kit.support_charge_actor(config, actors, actor, command, packet)
    })
}

pub(crate) fn validate_player_input(
    request: &GameScenarioRequest,
    config: &GameActorConfig,
    input: crate::simulation::PlayerInput,
) -> Result<(), String> {
    lookup_kit(&config.character_id).map_or(Ok(()), |kit| kit.validate_player_input(request, input))
}

pub(crate) fn has_before_hit(character_id: &str) -> bool {
    lookup_kit(character_id).is_some_and(|kit| kit.has_before_hit())
}

pub(crate) fn before_hit(ctx: &mut HitContext<'_>) -> Result<(), String> {
    lookup_kit(&ctx.config.character_id).map_or(Ok(()), |kit| kit.before_hit(ctx))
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

pub(crate) fn recipient_modifiers(
    ctx: &RecipientContext<'_>,
    value: HitModifiers,
) -> Result<HitModifiers, String> {
    match lookup_kit(&ctx.source_config.character_id) {
        Some(kit) => kit.recipient_modifiers(ctx, value),
        None => Ok(value),
    }
}

pub(crate) fn on_target_defeated(
    config: &GameActorConfig,
    actor: &mut crate::simulation::state::ActorRuntime,
    time_us: u64,
) -> Result<(), String> {
    actor
        .character
        .kit()
        .map_or(Ok(()), |kit| kit.on_target_defeated(config, actor, time_us))
}
pub(crate) fn owned_direct_packet_energy(
    kit: &dyn CharacterKit,
    ability: &str,
    packet: &str,
) -> Option<crate::runtime_api::DirectPacketEnergyPolicy> {
    kit.direct_packet_energy(ability, packet).or_else(|| {
        let support = &kit.single_packet_support()?.entry;
        (ability == support.ability_id && packet == support.damage_effect_id).then_some(
            crate::runtime_api::DirectPacketEnergyPolicy {
                trigger: crate::runtime_api::PacketEnergyTrigger::AppliedHpLoss,
                event_kind: "support_hit_energy_grant",
            },
        )
    })
}

pub(crate) fn cancel_owned_packet_after_defeat(config: &GameActorConfig, effect_id: &str) -> bool {
    lookup_kit(&config.character_id).is_some_and(|kit| kit.cancel_after_defeat(effect_id))
}

pub(crate) fn on_zero_periodic_delivery(
    ctx: &mut crate::runtime_api::CallbackContext<'_>,
    actor_index: usize,
    target_index: usize,
    effect_id: &str,
) -> Result<(), String> {
    lookup_kit(&ctx.request.actors[actor_index].character_id).map_or(Ok(()), |kit| {
        kit.on_zero_periodic_delivery(ctx, actor_index, target_index, effect_id)
    })
}

pub(crate) fn scorch_enhancement(
    request: &crate::simulation::GameScenarioRequest,
    state: &crate::simulation::state::GameSimulatorState,
) -> Result<Option<crate::runtime_api::ScorchEnhancement>, String> {
    crate::characters::zankou::scorch::policy(request, state)
}

pub(crate) fn stain_enhancement(
    request: &crate::simulation::GameScenarioRequest,
    state: &crate::simulation::state::GameSimulatorState,
) -> Result<Option<crate::runtime_api::StainEnhancement>, String> {
    crate::characters::blackbird::stain::policy(request, state)
}

pub(crate) fn remora_enhancement(
    request: &crate::simulation::GameScenarioRequest,
    state: &crate::simulation::state::GameSimulatorState,
) -> Result<Option<crate::runtime_api::RemoraEnhancement>, String> {
    crate::characters::hathor::remora::policy(request, state)
}

pub(crate) fn charge_reaction_bonus(request: &GameScenarioRequest) -> Result<u64, String> {
    crate::characters::chiz::passives::charge_bonus(request)
}

pub(crate) fn charge_reaction_override(
    request: &GameScenarioRequest,
    state: &mut crate::simulation::state::GameSimulatorState,
) -> Result<Option<u64>, String> {
    crate::characters::edgar::effects::charge(request, state)
}

pub(crate) fn on_charge_grant(
    ctx: &mut crate::runtime_api::CallbackContext<'_>,
    recipient: usize,
) -> Result<(), String> {
    crate::characters::zero::callback::on_charge_grant(ctx, recipient)
}

pub(crate) fn on_charge_reaction(
    ctx: &mut crate::runtime_api::CallbackContext<'_>,
    recipient: usize,
    snapshot_command: usize,
    raw: u64,
) -> Result<(), String> {
    crate::characters::shinku::passive::on_charge_reaction(ctx, recipient, snapshot_command, raw)
}

pub(crate) fn on_active_actor_energy_gain(
    ctx: &mut crate::runtime_api::CallbackContext<'_>,
    recipient: usize,
) -> Result<(), String> {
    crate::characters::elyms::passive::on_active_actor_energy_gain(ctx, recipient)
}

pub(crate) fn validate_discord_extensions(
    request: &GameScenarioRequest,
    state: &crate::simulation::state::GameSimulatorState,
) -> Result<(), String> {
    crate::characters::daffodil::discord::owner(request, state).map(|_| ())
}

pub(crate) fn on_discord(
    ctx: &mut crate::runtime_api::CallbackContext<'_>,
    source_actor: usize,
    target_index: usize,
    source_command_key: usize,
) -> Result<bool, String> {
    crate::characters::lacrimosa::skill::on_discord(ctx, target_index, source_command_key)?;
    let daffodil_broke = crate::characters::daffodil::discord::on_discord(
        ctx.request,
        ctx.state,
        ctx.queue,
        ctx.sequence,
        ctx.trace,
        source_actor,
        target_index,
    )?;
    Ok(daffodil_broke)
}

pub(crate) fn validate_remora_extensions(
    request: &crate::simulation::GameScenarioRequest,
    state: &crate::simulation::state::GameSimulatorState,
) -> Result<(), String> {
    crate::characters::chaos::remora::validate(request, state)
}
pub(crate) fn on_remora_created(
    ctx: &mut crate::runtime_api::CallbackContext<'_>,
    owner_index: usize,
    target: usize,
    generation: u64,
    existing_remaining_us: Option<u64>,
    allow_elyms_retrigger: bool,
) -> Result<bool, String> {
    let armed = crate::characters::chaos::remora::created(
        ctx,
        owner_index,
        target,
        generation,
        existing_remaining_us,
    )?;
    crate::characters::akane::passive::on_remora_applied(
        ctx,
        owner_index,
        target,
        existing_remaining_us,
    )?;
    crate::characters::elyms::passive::on_remora_created(
        ctx,
        owner_index,
        target,
        allow_elyms_retrigger,
    )?;
    Ok(armed)
}
pub(crate) fn on_remora_removed(
    ctx: &mut crate::runtime_api::CallbackContext<'_>,
    target: usize,
    generation: u64,
    elapsed: u64,
    command: usize,
) -> Result<(), String> {
    crate::characters::chaos::remora::removed(ctx, target, generation, elapsed, command)
}
pub(crate) fn has_remora_listener(
    state: &crate::simulation::state::GameSimulatorState,
    target: usize,
    generation: u64,
) -> bool {
    crate::characters::chaos::remora::has_listener(state, target, generation)
}

pub(crate) fn scorch_dot_eligible(
    request: &crate::simulation::GameScenarioRequest,
    state: &crate::simulation::state::GameSimulatorState,
    owner_actor_index: usize,
    damage_effect_id: &str,
    semantic_tags: &std::collections::BTreeSet<String>,
) -> bool {
    crate::characters::zankou::scorch::dot_eligible(
        request,
        state,
        owner_actor_index,
        damage_effect_id,
        semantic_tags,
    )
}

pub(crate) fn blossom_bud_copy_eligible(request: &crate::simulation::GameScenarioRequest) -> bool {
    crate::characters::iroi::bud_copy::iroi_has_b2(request).is_some()
}

pub(crate) fn validate_nova_extensions(
    request: &GameScenarioRequest,
    state: &crate::simulation::state::GameSimulatorState,
    target: usize,
) -> Result<bool, String> {
    crate::characters::haniel::stats::validate_nova(request, state, target)?;
    crate::characters::blackbird::nova::validate(request, state)
}

pub(crate) fn on_nova_created(
    ctx: &mut crate::runtime_api::CallbackContext<'_>,
    target: usize,
    generation: u64,
    command: usize,
    until_us: u64,
    reapply: bool,
) -> Result<(), String> {
    crate::characters::blackbird::nova::create(
        ctx.request,
        ctx.state,
        target,
        generation,
        command,
        until_us,
        reapply,
    )
}

pub(crate) fn observe_applied_hp(
    request: &GameScenarioRequest,
    state: &mut crate::simulation::state::GameSimulatorState,
    actor: usize,
    target: usize,
    command: usize,
    metadata: &crate::simulation::metadata::ActionPacketMetadata,
    applied_hp: u64,
) -> Result<(), String> {
    crate::characters::blackbird::nova::observe(
        request, state, target, command, metadata, applied_hp,
    )?;
    crate::characters::jiuyuan::pact::observe_damage(
        &mut state.actors[actor],
        target,
        &metadata.packet.damage_effect_id,
        applied_hp,
    );
    Ok(())
}

pub(crate) fn on_nova_removed(
    ctx: &mut crate::runtime_api::CallbackContext<'_>,
    target_index: usize,
    generation: u64,
    command_index: usize,
    status_ended: bool,
) -> Result<Vec<crate::runtime_api::NovaEndEffect>, String> {
    let mut effects = Vec::new();
    for owner in 0..ctx.request.actors.len() {
        if let Some(kit) = lookup_kit(&ctx.request.actors[owner].character_id)
            && let Some(effect) = kit.nova_removed(
                ctx,
                owner,
                target_index,
                generation,
                command_index,
                status_ended,
            )?
        {
            effects.push(effect);
        }
    }
    Ok(effects)
}

pub(crate) fn initialize_actor(
    config: &GameActorConfig,
    actor: &mut crate::simulation::state::ActorRuntime,
    request: &GameScenarioRequest,
) -> Result<(), String> {
    lookup_kit(&config.character_id).map_or(Ok(()), |kit| kit.initialize(request, config, actor))
}
pub(crate) fn initialize_team_effect(
    config: &GameActorConfig,
    actor_index: usize,
    buffs: &mut ntesim_core::buffs::dispatch::BuffManager,
    request: &crate::simulation::GameScenarioRequest,
) -> Result<(), String> {
    crate::characters::zankou::passives::initialize_team(config, actor_index, buffs, request)?;
    crate::characters::zankou::skill::initialize_team_effect(config, actor_index, buffs)?;
    crate::characters::adler::righteous_heart::initialize_team(
        config,
        actor_index,
        buffs,
        request,
    )?;
    crate::characters::iroi::awakenings::initialize_team_effect(config, actor_index, buffs)
}
pub(crate) fn observe_team_direct_hit(
    ctx: &mut crate::runtime_api::CallbackContext<'_>,
    actor: usize,
    target: usize,
    metadata: &crate::simulation::metadata::ActionPacketMetadata,
) -> Result<(), String> {
    crate::characters::haniel::hootie::observe(ctx, actor, target, metadata)
}

pub(crate) fn observe_party_hit(
    ctx: &mut crate::runtime_api::CallbackContext<'_>,
    hit_index: usize,
    hits: &[crate::simulation::hit_history::SettledHit],
    packet_group: Option<&str>,
) -> Result<(), String> {
    for owner in 0..ctx.request.actors.len() {
        if let Some(kit) = lookup_kit(&ctx.request.actors[owner].character_id) {
            kit.observe_party_hit(ctx, owner, hit_index, hits, packet_group)?;
        }
    }
    Ok(())
}

pub(crate) fn observe_cycle_hit(
    ctx: &mut crate::runtime_api::CallbackContext<'_>,
    hit_index: usize,
    hits: &[crate::simulation::hit_history::SettledHit],
) -> Result<(), String> {
    for owner in 0..ctx.request.actors.len() {
        if let Some(kit) = lookup_kit(&ctx.request.actors[owner].character_id) {
            kit.observe_cycle_hit(ctx, owner, hit_index, hits)?;
        }
    }
    Ok(())
}

pub(crate) fn blossom_emission_profile(
    request: &GameScenarioRequest,
    state: &crate::simulation::state::GameSimulatorState,
) -> Option<crate::runtime_api::BlossomEmissionProfile> {
    request
        .actors
        .iter()
        .zip(&state.actors)
        .find_map(|(config, actor)| {
            lookup_kit(&config.character_id).and_then(|kit| kit.blossom_emission_profile(actor))
        })
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct BlossomBudPolicy {
    pub bud_cap: usize,
    pub num_buds: usize,
}

pub(crate) fn on_blossom_pistil_hit(
    ctx: &mut crate::runtime_api::CallbackContext<'_>,
    hits: &[crate::simulation::hit_history::SettledHit],
    hit_index: usize,
    target_index: usize,
) -> Result<(), String> {
    crate::characters::jiuyuan::pact::on_pistil_hit(ctx, hits, hit_index, target_index)
}

pub(crate) fn blossom_bud_policy(
    state: &crate::simulation::state::GameSimulatorState,
) -> BlossomBudPolicy {
    state
        .actors
        .iter()
        .filter(|actor| actor.hp > 0)
        .find_map(|actor| actor.character.owner_state()?.blossom_buds())
        .unwrap_or(BlossomBudPolicy {
            bud_cap: crate::simulation::reactions::BLOSSOM_PARTY_BUD_CAP,
            num_buds: 1,
        })
}

pub(crate) fn on_actor_defeated(
    ctx: &mut crate::runtime_api::CallbackContext<'_>,
    actor: usize,
) -> Result<(), String> {
    crate::simulation::pause::cancel_cinematic(ctx.state, ctx.queue, actor, None)?;
    crate::weapons::dotted_horizon::on_defeat(ctx.state, actor);
    if let Some(kit) = lookup_kit(&ctx.request.actors[actor].character_id) {
        kit.on_defeat(&mut ctx.state.actors[actor]);
        kit.on_field_exit(ctx, actor, false)?;
    }
    crate::characters::jiuyuan::pact::on_defeat(ctx, actor)?;
    crate::characters::hathor::power::defeat(ctx, actor)?;
    crate::characters::hathor::gaze::defeat(ctx, actor)?;
    crate::characters::hotori::timepiece::defeat(ctx, actor)?;
    crate::simulation::reactions::discard_unobserved_remora_deadlines(ctx);
    crate::characters::haniel::hootie::on_defeat(ctx, actor)
}

pub(crate) fn on_field_entry(
    ctx: &mut crate::runtime_api::CallbackContext<'_>,
    actor: usize,
    trigger: crate::simulation::GameCausalTrigger,
) -> Result<(), String> {
    for owner in 0..ctx.request.actors.len() {
        if let Some(kit) = lookup_kit(&ctx.request.actors[owner].character_id) {
            kit.before_field_entry(ctx, owner, actor)?;
        }
    }
    if let Some(kit) = lookup_kit(&ctx.request.actors[actor].character_id) {
        kit.on_field_entry(ctx, actor)?;
    }
    for owner in 0..ctx.request.actors.len() {
        if let Some(kit) = lookup_kit(&ctx.request.actors[owner].character_id) {
            kit.on_party_entry(ctx, owner, actor, trigger)?;
        }
    }
    Ok(())
}

pub(crate) fn observes_vitals(request: &GameScenarioRequest) -> bool {
    request.actors.iter().any(|config| {
        lookup_kit(&config.character_id).is_some_and(|kit| kit.observes_vitals(request, config))
    })
}

pub(crate) fn on_vitals_changed(
    ctx: &mut crate::runtime_api::CallbackContext<'_>,
    changes: &[crate::simulation::vitals::HpChange],
    trigger: crate::simulation::GameCausalTrigger,
) -> Result<(), String> {
    for owner in 0..ctx.request.actors.len() {
        if let Some(kit) = lookup_kit(&ctx.request.actors[owner].character_id) {
            kit.on_vitals_changed(ctx, owner, changes, trigger)?;
        }
    }
    Ok(())
}

pub(crate) fn on_connected_packet(
    ctx: &mut crate::runtime_api::CallbackContext<'_>,
    key: usize,
    hit: &crate::simulation::hit_history::ConnectedHit<'_>,
) -> Result<(), String> {
    lookup_kit(&ctx.request.actors[hit.hit.actor_index].character_id)
        .map_or(Ok(()), |kit| kit.on_connected_packet(ctx, key, hit))
}

pub(crate) fn source_atk_percent(
    request: &GameScenarioRequest,
    config: &GameActorConfig,
    actor: &ActorRuntime,
    now: u64,
    world: u64,
) -> Result<ExactFraction, String> {
    lookup_kit(&config.character_id).map_or(ExactFraction::new(0, 1), |kit| {
        kit.source_atk_percent(request, config, actor, now, world)
    })
}

pub(crate) fn on_field_exit(
    ctx: &mut crate::runtime_api::CallbackContext<'_>,
    actor: usize,
    continue_redirect: bool,
) -> Result<(), String> {
    ctx.state.actors[actor].aiming = false;
    ctx.state.actors[actor].character.reset_normal_chain();
    lookup_kit(&ctx.request.actors[actor].character_id).map_or(Ok(()), |kit| {
        kit.on_field_exit(ctx, actor, continue_redirect)
    })
}

pub(crate) fn resource_summaries(
    actor: &crate::simulation::state::ActorRuntime,
) -> std::collections::BTreeMap<String, ntesim_core::kernel::state::Pool> {
    actor
        .character
        .owner_state()
        .map_or_else(Default::default, |state| state.resources())
}

pub(crate) fn fractional_resource_summaries(
    actor: &ActorRuntime,
    now_us: u64,
) -> Result<
    std::collections::BTreeMap<String, ntesim_core::kernel::state::ResourcePoolSummary>,
    String,
> {
    actor.character.owner_state().map_or_else(
        || Ok(Default::default()),
        |state| state.fractional_resources(now_us),
    )
}

pub fn primary_packet(character_id: &str, ability: &str) -> Option<&'static str> {
    lookup_kit(character_id).and_then(|kit| kit.primary_packet(ability))
}

pub(crate) fn incoming_damage_immune(
    config: &GameActorConfig,
    actor: &ActorRuntime,
    now_us: u64,
) -> bool {
    lookup_kit(&config.character_id).is_some_and(|kit| kit.incoming_damage_immune(actor, now_us))
}

pub(crate) fn settle_incoming_hp(
    mut ctx: crate::runtime_api::IncomingHpContext<'_>,
    vitals: &mut ntesim_core::state::VitalState,
) -> Result<crate::runtime_api::IncomingHpSettlement, String> {
    if let Some(kit) = lookup_kit(&ctx.request.actors[ctx.actor_index].character_id) {
        kit.validate_incoming_hp(&ctx)?;
    }
    if ctx.residual >= ctx.hp_before
        && let Some(kit) = lookup_kit(&ctx.request.actors[ctx.actor_index].character_id)
        && kit.intercept_fatal_hit(&mut ctx, vitals)?
    {
        return Ok(crate::runtime_api::IncomingHpSettlement {
            actual_hp_loss: ctx.hp_before.saturating_sub(1),
            overflow: 0,
            defeated: false,
        });
    }
    let (actual_hp_loss, overflow, defeated) = vitals
        .settle_hp_damage(ctx.residual)
        .map_err(|error| format!("incoming HP settlement failed: {error:?}"))?;
    Ok(crate::runtime_api::IncomingHpSettlement {
        actual_hp_loss,
        overflow,
        defeated,
    })
}

pub(crate) fn incoming_damage_plan(
    ctx: &mut crate::runtime_api::CallbackContext<'_>,
    actor: usize,
    damage: u64,
) -> Result<crate::runtime_api::IncomingDamagePlan, String> {
    crate::characters::fadia::incoming::plan(ctx, actor, damage)
}

pub(crate) fn finishing_damage(
    ctx: &crate::runtime_api::FinishHitContext<'_>,
) -> Result<Option<crate::runtime_api::FinishDamage>, String> {
    for (owner, config) in ctx.request.actors.iter().enumerate() {
        if let Some(kit) = lookup_kit(&config.character_id)
            && let Some(finish) = kit.finishing_damage(ctx, owner)?
        {
            return Ok(Some(finish));
        }
    }
    Ok(None)
}

pub(crate) fn on_finish_target_defeated(
    ctx: &mut crate::runtime_api::CallbackContext<'_>,
    owner: usize,
    target: usize,
) -> Result<(), String> {
    if let Some(kit) = lookup_kit(&ctx.request.actors[owner].character_id) {
        kit.on_finish(ctx, owner, target)?;
    }
    on_party_target_defeated(ctx, owner, target)?;
    crate::characters::team::on_target_defeated(ctx.request, ctx.state, target, ctx.trace)?;
    for (config, actor) in ctx.request.actors.iter().zip(&mut ctx.state.actors) {
        on_target_defeated(config, actor, ctx.state.current_time_us)?;
    }
    crate::gear::on_target_defeated(ctx, owner, target)
}

pub(crate) fn on_party_target_defeated(
    ctx: &mut crate::runtime_api::CallbackContext<'_>,
    owner: usize,
    target: usize,
) -> Result<(), String> {
    crate::simulation::reactions::cancel_target_remora(ctx, target)?;
    crate::characters::hathor::gaze::target_defeated(ctx, target)?;
    crate::characters::hathor::power::on_target_defeated(ctx, owner, target)?;
    crate::characters::chaos::warrant::on_party_defeat(ctx, owner, target)?;
    crate::characters::zankou::skill::on_scorch_target_defeated(ctx, owner, target)
}

/// Initialize content-owned world timers after the shared event queue exists.
pub(crate) fn initialize_combat(
    ctx: &mut crate::runtime_api::CallbackContext<'_>,
) -> Result<(), String> {
    crate::characters::zankou::combat_passives::initialize(ctx)?;
    crate::characters::hathor::gaze::initialize(ctx)?;
    crate::characters::mint::clock::tenacity::initialize(ctx)?;
    for owner in 0..ctx.request.actors.len() {
        if let Some(kit) = lookup_kit(&ctx.request.actors[owner].character_id) {
            kit.initialize_combat(ctx, owner)?;
        }
    }
    Ok(())
}
pub(crate) fn observe_dummy_combat(
    ctx: &mut crate::runtime_api::CallbackContext<'_>,
    event_index: usize,
) -> Result<(), String> {
    crate::characters::hathor::gaze::observe(ctx, event_index)
}

pub(crate) fn observe_dummy_contact(
    ctx: &mut crate::runtime_api::CallbackContext<'_>,
    target: usize,
) -> Result<(), String> {
    crate::characters::hathor::gaze::contact(ctx, target)
}

/// Sum live owner-managed carriers without coupling the hit pipeline to kits.
pub(crate) fn attached_dot_stacks(
    request: &GameScenarioRequest,
    state: &crate::simulation::state::GameSimulatorState,
    target: usize,
    now: u64,
) -> Result<u32, String> {
    request
        .actors
        .iter()
        .zip(&state.actors)
        .filter(|(_, actor)| actor.hp > 0)
        .try_fold(0u32, |count, (config, actor)| {
            let stacks = lookup_kit(&config.character_id)
                .map_or(0, |kit| kit.attached_dot_stacks(actor, target, now));
            count
                .checked_add(stacks)
                .ok_or_else(|| "attached DoT stack count overflow".into())
        })
}

pub(crate) struct ShieldBreakOverflow {
    pub(crate) owner: usize,
    pub(crate) effect_id: &'static str,
    kit: &'static dyn CharacterKit,
}

impl ShieldBreakOverflow {
    pub(crate) fn cap(
        &self,
        request: &GameScenarioRequest,
        state: &crate::simulation::state::GameSimulatorState,
    ) -> Result<Option<u64>, String> {
        self.kit
            .shield_break_overflow_cap(request, state, self.owner)
    }
}

pub(crate) fn shield_break_overflow(
    request: &GameScenarioRequest,
    shield: &str,
) -> Option<ShieldBreakOverflow> {
    request
        .actors
        .iter()
        .enumerate()
        .find_map(|(owner, config)| {
            let kit = lookup_kit(&config.character_id)?;
            let effect_id = kit.shield_break_overflow_effect(config, owner, shield)?;
            Some(ShieldBreakOverflow {
                owner,
                effect_id,
                kit,
            })
        })
}

pub(crate) fn active_dot_effects(
    request: &GameScenarioRequest,
    state: &crate::simulation::state::GameSimulatorState,
    target: usize,
    now: u64,
) -> usize {
    request
        .actors
        .iter()
        .zip(&state.actors)
        .fold(0usize, |count, (config, actor)| {
            count.saturating_add(
                lookup_kit(&config.character_id)
                    .map_or(0, |kit| kit.active_dot_effects(actor, target, now)),
            )
        })
}

pub(crate) enum DotSpreadDonor {
    VileAsh(crate::characters::zankou::vile_ash::VileAshApplication),
    Nightmare(crate::characters::lacrimosa::dot::NightmareApplication, u32),
    Adler(usize),
}

impl DotSpreadDonor {
    pub(crate) fn spread(
        self,
        ctx: &mut crate::runtime_api::CallbackContext<'_>,
    ) -> Result<(), String> {
        match self {
            Self::VileAsh(application) => {
                crate::characters::zankou::vile_ash::apply(ctx, application)
            }
            Self::Nightmare(application, stacks) => {
                crate::characters::lacrimosa::dot::spread(ctx, application, stacks)
            }
            Self::Adler(owner) => crate::characters::adler::skill::spread_train(ctx, owner),
        }
    }
}

pub(crate) fn dot_spread_donors(
    request: &GameScenarioRequest,
    state: &crate::simulation::state::GameSimulatorState,
    target: usize,
    now: u64,
) -> Vec<DotSpreadDonor> {
    let mut donors = Vec::new();
    for (owner, (config, actor)) in request.actors.iter().zip(&state.actors).enumerate() {
        if let Some(kit) = lookup_kit(&config.character_id) {
            kit.dot_spread_donors(owner, actor, target, now, &mut donors);
        }
    }
    donors
}
