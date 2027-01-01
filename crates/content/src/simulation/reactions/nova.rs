//! Each Nova owner has a damage deadline and a separate status expiry.
use super::*;

pub(super) fn apply_from_owner(
    ctx: &mut EventContext<'_>,
    command_index: usize,
    owner_index: usize,
    target_index: usize,
) -> Result<(), String> {
    crate::registry::validate_nova_extensions(ctx.request, ctx.state, target_index)?;
    validate_discord_pair_admission(ctx.request, ctx.state, ReactionResult::Nova, target_index)?;
    let snapshot = owner_snapshot(ctx, owner_index, command_index, None)?;
    record_esper_cycle(ctx, ReactionResult::Nova)?;
    apply(ctx, ctx.state.current_time_us, target_index, snapshot)
}

fn attribute_direct_hit(
    ctx: &mut EventContext<'_>,
    snapshot: &mut ReactionSnapshot,
    ability: &str,
) -> Result<(), String> {
    if snapshot.switch_origin.is_none() {
        snapshot.command_index = ctx.state.origins.register(
            ctx.request,
            crate::simulation::GameAutonomousEventReceipt {
                actor_index: snapshot.owner_index,
                active_actor_index: ctx.state.active_actor_index,
                ability_id: ability.into(),
                time_us: ctx.state.current_time_us,
                trigger: crate::simulation::GameCausalTrigger::Action {
                    command_index: snapshot.command_index,
                },
                recipient_healing: None,
            },
        )?;
    }
    Ok(())
}

pub(in crate::simulation) fn apply(
    ctx: &mut EventContext<'_>,
    now_us: u64,
    target_index: usize,
    snapshot: ReactionSnapshot,
) -> Result<(), String> {
    apply_with_lineage(ctx, now_us, target_index, snapshot, true)
}

fn apply_with_lineage(
    ctx: &mut EventContext<'_>,
    now_us: u64,
    target_index: usize,
    snapshot: ReactionSnapshot,
    reapply: bool,
) -> Result<(), String> {
    let tick_at = now_us
        .checked_add(NOVA_PACKET_DELAY_US)
        .ok_or("Nova packet deadline overflow")?;
    let end_at = now_us
        .checked_add(NOVA_STATUS_US)
        .ok_or("Nova expiry deadline overflow")?;
    let generation = ctx.state.reactions.allocate_generation();
    let replaced = ctx
        .state
        .reactions
        .nova
        .entry(target_index)
        .or_default()
        .insert(
            snapshot.owner_index,
            NovaGeneration {
                generation,
                snapshot: snapshot.clone(),
                expires_at_us: end_at,
            },
        );
    if let Some(replaced) = replaced {
        // The replacement is already active when the old packet settles.
        schedule(
            ctx,
            now_us,
            GameEventData::ReactionNovaEnd(Box::new(NovaEvent {
                target_index,
                generation: replaced.generation,
                snapshot: replaced.snapshot,
            })),
        )?;
    }
    let event = NovaEvent {
        target_index,
        generation,
        snapshot,
    };
    schedule(
        ctx,
        tick_at,
        GameEventData::ReactionNovaDetonate(Box::new(event.clone())),
    )?;
    crate::runtime_api::increment_sequence(ctx.sequence)?;
    ctx.queue.push(ScheduledGameEvent {
        time_us: end_at,
        priority: CausalPriority::BuffTickOrExpiry,
        seq: *ctx.sequence,
        data: GameEventData::ReactionNovaEnd(Box::new(event.clone())),
    });
    apply_status(
        ctx,
        target_index,
        event.snapshot.owner_index,
        NOVA_STATUS_ID,
        BTreeSet::from(["Ability.Player.Buff.Reaction.AnHun".to_owned()]),
        NOVA_STATUS_US,
    )?;
    enhancement::create(
        ctx.request,
        ctx.state,
        target_index,
        generation,
        (reapply && event.snapshot.switch_origin.is_some()).then_some(event.snapshot.command_index),
        end_at,
        reapply,
    )?;
    super::try_discord_pair(ctx, target_index, &event.snapshot)
}

pub(in crate::simulation) fn settle(
    ctx: &mut EventContext<'_>,
    event: NovaEvent,
) -> Result<(), String> {
    if !ctx.state.reactions.fired_novas.insert(event.generation)
        || ctx.state.targets[event.target_index].hp_current == 0
    {
        return Ok(());
    }
    let mut snapshot = event.snapshot;
    attribute_direct_hit(ctx, &mut snapshot, REACTION_SOURCE)?;
    let base = base_with_intensity(
        ReactionDamage::Nova,
        snapshot.level,
        snapshot.cycle_intensity,
    )?;
    let resistance = resistance_factor(
        ExactFraction::from_ratio(ctx.request.targets[event.target_index].mental_resistance())?,
        crate::simulation::state::target_resistance_reduction(
            &ctx.state.buffs,
            event.target_index,
            "MENTAL",
        )?
        .add(
            ctx.request.actors[snapshot.owner_index]
                .static_stats
                .combat_modifiers
                .penetration("MENTAL")?,
        )?,
    )?;
    if super::super::hit_history::ResistanceSplit::at(ctx.state, event.target_index).is_some() {
        // A Nova snapshots its own delayed damage. Recompute it independently.
        ctx.hits.group = None;
    }
    let damage = base.mul(resistance)?;
    let metadata = cached_reaction_metadata(
        "ntesim.reaction.nova",
        DamageKind::Mental,
        None,
        "EExecutionDamageTypeEX::DAMAGE_TYPE_MENTAL",
        None,
    )?;
    settle_damage(
        ctx,
        event.target_index,
        &snapshot,
        damage,
        &metadata,
        GameEventPayload {
            target_index: Some(event.target_index),
            nova_generation: Some(event.generation),
            ..Default::default()
        },
        super::damage::ReactionRoll::Fixed,
    )
}

pub(in crate::simulation) fn end(
    ctx: &mut EventContext<'_>,
    event: NovaEvent,
) -> Result<(), String> {
    if !ctx.state.reactions.ended_novas.insert(event.generation) {
        return Ok(());
    }
    settle(ctx, event.clone())?;
    let owner_index = event.snapshot.owner_index;
    let last_expired = ctx
        .state
        .reactions
        .nova
        .get_mut(&event.target_index)
        .is_some_and(|owners| {
            if owners
                .get(&owner_index)
                .is_some_and(|current| current.generation == event.generation)
            {
                owners.remove(&owner_index);
            }
            owners.is_empty()
        });
    if last_expired {
        ctx.state.reactions.nova.remove(&event.target_index);
        ctx.state.buffs.remove_target_buff(
            NOVA_STATUS_ID,
            REACTION_SOURCE,
            &event.target_index.to_string(),
        );
    }
    let status_ended = last_expired && ctx.state.targets[event.target_index].hp_current > 0;
    let effects = crate::registry::on_nova_removed(
        &mut crate::runtime_api::CallbackContext {
            request: ctx.request,
            state: ctx.state,
            queue: ctx.queue,
            sequence: ctx.sequence,
            trace: ctx.trace,
        },
        event.target_index,
        event.generation,
        event.snapshot.command_index,
        status_ended,
    )?;
    let effect = enhancement::strongest(effects, ctx.hits.group.as_deref_mut())?;
    let reapply = effect
        .as_ref()
        .filter(|effect| effect.reapply)
        .map(|effect| effect.owner_actor_index);
    if let Some(effect) = effect {
        settle_extension(ctx, &event, effect)?;
    }
    if ctx.state.targets[event.target_index].hp_current == 0 {
        return Ok(());
    }
    trace(
        ctx,
        "reaction_nova_ended",
        Some(event.snapshot.owner_index),
        || GameEventPayload {
            target_index: Some(event.target_index),
            nova_generation: Some(event.generation),
            ..Default::default()
        },
    );
    if let Some(owner_index) = reapply
        && !ctx.state.reactions.nova.contains_key(&event.target_index)
    {
        let snapshot = owner_snapshot(
            ctx,
            owner_index,
            event.snapshot.command_index,
            event.snapshot.switch_origin,
        )?;
        record_esper_cycle(ctx, ReactionResult::Nova)?;
        apply_with_lineage(
            ctx,
            ctx.state.current_time_us,
            event.target_index,
            snapshot,
            false,
        )?;
        trace(ctx, "reaction_nova_reapplied", Some(owner_index), || {
            GameEventPayload {
                target_index: Some(event.target_index),
                nova_generation: Some(event.generation),
                ..Default::default()
            }
        });
    }
    Ok(())
}

fn settle_extension(
    ctx: &mut EventContext<'_>,
    event: &NovaEvent,
    effect: crate::runtime_api::NovaEndEffect,
) -> Result<(), String> {
    if effect.pending_damage.is_zero() {
        return Ok(());
    }
    let provenance = MetadataProvenance::Modeled;
    let mut metadata = reaction_metadata(
        effect.damage_effect_id,
        DamageKind::Mental,
        None,
        "EExecutionDamageTypeEX::DAMAGE_TYPE_MENTAL",
    )?;
    let action = metadata.action_mut();
    action.ability_id = effect.ability_id.into();
    action.provenance = provenance.clone();
    action.input_role_provenance = Some(provenance.clone());
    metadata.packet_mut().provenance = provenance.clone();
    metadata.binding.initiating_ability_id = effect.ability_id.into();
    metadata.binding.provenance = Some(provenance);
    let mut snapshot = event.snapshot.clone();
    snapshot.owner_index = effect.owner_actor_index;
    attribute_direct_hit(ctx, &mut snapshot, effect.ability_id)?;
    metadata
        .packet_mut()
        .semantic_tags
        .insert("State.Damage.SpecialSettlement".into());
    // This pending value is already scaled and capped by the content owner.
    // Fixed settlement bypasses another crit/DEF/RES/bonus calculation.
    settle_damage(
        ctx,
        event.target_index,
        &snapshot,
        effect.pending_damage,
        &metadata.into(),
        GameEventPayload {
            target_index: Some(event.target_index),
            nova_generation: Some(event.generation),
            fixed: Some(true),
            ..Default::default()
        },
        super::damage::ReactionRoll::Pending(effect.companion_damage),
    )
}
