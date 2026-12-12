use super::*;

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
            crate::registry::traits::StaminaProfile::Optional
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

pub(crate) fn has_before_hit(character_id: &str) -> bool {
    lookup_kit(character_id).is_some_and(|kit| kit.has_before_hit())
}

pub(crate) fn before_hit(ctx: &mut HitContext<'_>) -> Result<(), String> {
    lookup_kit(&ctx.config.character_id).map_or(Ok(()), |kit| kit.before_hit(ctx))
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
