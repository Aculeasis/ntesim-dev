//! Engine-owned Support Skill dispatch on an admitted entry switch (B3/Q2).
//! An ordinary admission rejection skips the incoming action. Unresolved
//! dependencies propagate through the simulator's incomplete-run boundary.

use super::availability::AbilityAvailability;
use super::context::EventContext;
use super::{GameActionCommand, GameEventPayload, GameEventReceipt};

/// Inspect the same owner entry selection used by a switch, without applying
/// its effects or admitting a Support. Entry attacks are not Support skills.
pub(super) fn availability(
    request: &super::GameScenarioRequest,
    state: &super::state::GameSimulatorState,
    actor_index: usize,
) -> Result<AbilityAvailability, String> {
    let old = state.active_actor_index;
    use crate::runtime_api::SwitchPlan;

    if actor_index == old {
        return Ok(AbilityAvailability::default());
    }
    let Some(target) = state.first_living_target() else {
        return Ok(AbilityAvailability::default());
    };
    let mut candidate;
    let state = match crate::registry::switch_plan(request, state, actor_index)? {
        SwitchPlan::Rejected(_) => return Ok(AbilityAvailability::default()),
        SwitchPlan::Substitute(_) => {
            return Ok(AbilityAvailability {
                ready: true,
                ..Default::default()
            });
        }
        SwitchPlan::Ordinary => state,
        SwitchPlan::Restore(restore) => {
            // Restoration can change HP and Cycle before entry selection. Discard
            // timer cancellations along with the private preview.
            candidate = state.clone();
            restore(
                request,
                &mut candidate,
                &mut super::timer_queue::EventQueue::new(),
                old,
                actor_index,
            )?;
            &candidate
        }
    };
    let actor = &state.actors[actor_index];
    if actor.hp == 0 {
        return Ok(AbilityAvailability::default());
    }
    let until = actor.locked_until_us.max(actor.switch_cooldown_until_us);
    if until > state.current_time_us {
        // The return cooldown runs in absolute time. Only an outstanding
        // recovery on a frozen action clock can postpone this opening.
        let progressing = actor.locked_until_us <= state.current_time_us
            || actor
                .action_clock
                .is_none_or(|domain| state.mode_clock.progresses(domain));
        return Ok(AbilityAvailability::blocked_until(until, progressing));
    }
    let qualified =
        super::reactions::validate_on_switch(request, state, old, actor_index, target)?.is_some();
    if !qualified {
        return Ok(AbilityAvailability::default());
    }
    let entry = match crate::registry::entry_action(request, state, old, actor_index, qualified)? {
        Some(crate::runtime_api::OwnerEntryAction::Support(entry)) => Some(entry),
        Some(crate::runtime_api::OwnerEntryAction::Effect { support, .. }) => support,
        Some(crate::runtime_api::OwnerEntryAction::Attack(_)) | None => None,
    };
    let Some(entry) = entry else {
        return Ok(AbilityAvailability::default());
    };
    super::talents::qte_coordinate(&request.actors[actor_index])?;
    Ok(super::availability::ability(
        request,
        state,
        actor_index,
        entry.ability_id,
        entry.damage_effect_id,
        0,
    ))
}

fn prepare_packet(
    request: &super::GameScenarioRequest,
    config: &super::GameActorConfig,
    ability_id: &str,
    effect: &str,
    array_index: u32,
) -> Result<
    (
        crate::formula::Ratio,
        super::NativeScalingStat,
        super::metadata::ActionPacketMetadata,
    ),
    String,
> {
    let tables = ntesim_data::skill_levels::frozen::tables();
    let coeff = crate::build::resolve_native_packet_coefficient(
        tables,
        &crate::build::PacketCoefficientRequest {
            content_id: &request.content_id,
            character_id: &config.character_id,
            ability_id,
            damage_effect_id: effect,
            array_index,
            research_metadata: None,
        },
    )?;
    let atk_rate = coeff.atk_rate;
    let scaling_stat = coeff.scaling_stat;
    let metadata = super::metadata::resolve_requested_action_packet(
        &request.content_id,
        tables,
        &config.character_id,
        ability_id,
        effect,
        None,
    )?;
    Ok((atk_rate, scaling_stat, metadata))
}

/// The entry switch is already admitted. A later owner/gear observer failure
/// must roll back only this attempted Support, including its queued children.
fn admit_support(
    ctx: &mut EventContext<'_>,
    command_index: usize,
    command: &GameActionCommand,
    metadata: super::metadata::ActionPacketMetadata,
) -> Result<Option<super::rejection::AdmissionFailure>, String> {
    // A normal skip is read-only. An error after commitment aborts the
    // compact trial, which is discarded and replayed in detail. Only the
    // detailed failure report needs a snapshot of the admitted switch.
    let rollback = ctx.state.record_detail.then(|| {
        (
            ctx.state.clone(),
            ctx.queue.clone(),
            *ctx.sequence,
            ctx.trace.checkpoint(),
            ctx.action_metadata_ledger.len(),
        )
    });
    let result = super::admission::admit_ability(
        ctx,
        command_index,
        command,
        Some(metadata.into()),
        super::admission::AdmissionOrigin::SupportDispatch,
    );
    if result.is_err()
        && let Some((state, queue, sequence, trace_len, ledger_len)) = rollback
    {
        *ctx.state = state;
        *ctx.queue = queue;
        *ctx.sequence = sequence;
        ctx.trace.truncate(trace_len);
        ctx.action_metadata_ledger.truncate(ledger_len);
    }
    result
}

/// Returns whether a Support cast was admitted for this switch.
pub(super) fn dispatch_owner_entry(
    ctx: &mut EventContext<'_>,
    command_index: usize,
    actor_index: usize,
    entry: crate::runtime_api::OwnerEntryAction,
) -> Result<bool, String> {
    let entry = match entry {
        crate::runtime_api::OwnerEntryAction::Attack(entry) => entry,
        crate::runtime_api::OwnerEntryAction::Support(entry) => {
            return dispatch_entry(ctx, command_index, actor_index, entry);
        }
        crate::runtime_api::OwnerEntryAction::Effect {
            source_actor_index,
            support,
            apply,
        } => {
            apply(
                &mut crate::runtime_api::CallbackContext {
                    state: ctx.state,
                    request: ctx.request,
                    queue: ctx.queue,
                    sequence: ctx.sequence,
                    trace: ctx.trace,
                },
                source_actor_index,
                actor_index,
                command_index,
            )?;
            return if let Some(entry) = support {
                dispatch_entry(ctx, command_index, actor_index, entry)
            } else {
                Ok(false)
            };
        }
    };
    let now = ctx.state.current_time_us;
    let config = &ctx.request.actors[actor_index];
    if ctx.state.actors[actor_index].locked_until_us > now {
        ctx.trace.detail(|| GameEventReceipt {
            time_us: now,
            phase: "ActionAdmission".into(),
            event_kind: "owner_entry_skipped".into(),
            active_actor: actor_index,
            hit_index: None,
            from_actor: Some(actor_index),
            to_actor: None,
            energy_change: None,
            energy_fanout: None,
            data: Some(GameEventPayload {
                reason: Some("recovery_lock".into()),
                cooldown_until_us: Some(ctx.state.actors[actor_index].locked_until_us),
                ..Default::default()
            }),
        });
        return Ok(false);
    }
    let coordinate =
        u32::try_from(entry.coordinate).map_err(|_| "entry talent coordinate overflow")?;
    let (rate, scaling, mut metadata) =
        prepare_packet(ctx.request, config, entry.ability, entry.effect, coordinate)?;
    let action = metadata.action_mut();
    action.input_role = Some(super::metadata::InputActionRole::Other);
    action.primary_slot = None;
    let command = GameActionCommand::InvokeAbility {
        timestamp_us: now,
        actor_index,
        ability_id: entry.ability.into(),
        damage_effect_id: entry.effect.into(),
        array_index: entry.coordinate,
        atk_rate: rate,
        scaling_stat: scaling,
        energy_cost: 0,
        recovery_us: entry.recovery_us,
        cooldown_us: 0,
        hit_delay_us: entry.hit_delay_us,
    };
    let (kind, data) = match admit_support(ctx, command_index, &command, metadata)? {
        None => (
            "owner_entry",
            GameEventPayload {
                ability_id: Some(entry.ability.into()),
                damage_effect_id: Some(entry.effect.into()),
                command_index: Some(command_index),
                ..Default::default()
            },
        ),
        Some(failure) => (
            "owner_entry_skipped",
            GameEventPayload {
                ability_id: Some(entry.ability.into()),
                damage_effect_id: Some(entry.effect.into()),
                command_index: Some(command_index),
                reason: Some(failure.message),
                ..Default::default()
            },
        ),
    };
    ctx.trace.detail(|| GameEventReceipt {
        time_us: now,
        phase: "ActionAdmission".into(),
        event_kind: kind.into(),
        active_actor: actor_index,
        hit_index: None,
        from_actor: Some(actor_index),
        to_actor: None,
        energy_change: None,
        energy_fanout: None,
        data: Some(data),
    });
    Ok(false)
}

fn dispatch_entry(
    ctx: &mut EventContext<'_>,
    command_index: usize,
    actor_index: usize,
    entry: &crate::runtime_api::SupportEntry,
) -> Result<bool, String> {
    let request = ctx.request;
    let config = &request.actors[actor_index];
    let now_us = ctx.state.current_time_us;
    let skip = |ctx: &mut EventContext<'_>, reason: String| {
        ctx.trace.detail(|| GameEventReceipt {
            time_us: now_us,
            phase: "ActionAdmission".into(),
            event_kind: "support_dispatch_skipped".into(),
            active_actor: actor_index,
            hit_index: None,
            from_actor: Some(actor_index),
            to_actor: None,
            energy_change: None,
            energy_fanout: None,
            data: Some(GameEventPayload {
                ability_id: Some(entry.ability_id.into()),
                reason: Some(reason),
                ..Default::default()
            }),
        });
    };
    if ctx.state.actors[actor_index].locked_until_us > now_us {
        skip(ctx, "recovery_lock".into());
        return Ok(false);
    }
    let array_index = super::talents::qte_coordinate(config)?;
    for effect in entry.extra_damage_effects {
        prepare_packet(request, config, entry.ability_id, effect, array_index)?;
    }
    let (atk_rate, scaling_stat, metadata) = prepare_packet(
        request,
        config,
        entry.ability_id,
        entry.damage_effect_id,
        array_index,
    )?;
    let command = GameActionCommand::InvokeAbility {
        actor_index,
        ability_id: entry.ability_id.into(),
        array_index: array_index as usize,
        damage_effect_id: entry.damage_effect_id.into(),
        atk_rate,
        scaling_stat,
        energy_cost: 0,
        recovery_us: entry.recovery_us,
        cooldown_us: 0,
        hit_delay_us: entry.hit_delay_us,
        timestamp_us: now_us,
    };
    match admit_support(ctx, command_index, &command, metadata) {
        Ok(None) => {
            ctx.trace.detail(|| GameEventReceipt {
                time_us: now_us,
                phase: "ActionAdmission".into(),
                event_kind: "support_dispatch".into(),
                active_actor: actor_index,
                hit_index: None,
                from_actor: Some(actor_index),
                to_actor: None,
                energy_change: None,
                energy_fanout: None,
                data: Some(GameEventPayload {
                    ability_id: Some(entry.ability_id.into()),
                    damage_effect_id: Some(entry.damage_effect_id.into()),
                    command_index: Some(command_index),
                    ..Default::default()
                }),
            });
            Ok(true)
        }
        Ok(Some(failure)) => {
            skip(ctx, failure.message);
            Ok(false)
        }
        Err(reason) => Err(reason),
    }
}
