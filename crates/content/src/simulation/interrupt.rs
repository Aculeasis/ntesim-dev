//! Explicit scenario interruption is separate from incoming HP damage and input readiness.
use super::{GameActorInterruptReceipt, GameScenarioRequest};
use crate::runtime_api::CallbackContext;

pub(super) fn validate(request: &GameScenarioRequest) -> Result<(), String> {
    let mut previous = 0;
    for (index, event) in request.interrupt_events.iter().enumerate() {
        if event.timestamp_us < previous || event.timestamp_us > request.absolute_limit_us {
            return Err(format!(
                "interrupt event {index} timestamp violates monotonicity or horizon"
            ));
        }
        let config = request
            .actors
            .get(event.actor_index)
            .ok_or("interrupt actor index out of bounds")?;
        if !crate::gear::arc::Arc::validates_interrupt(
            request,
            event.actor_index,
            event.timestamp_us,
        )? {
            crate::registry::interrupt_handler(config)?;
        }
        if let Some(pressure) = event.armor_damage {
            if !crate::registry::lookup_kit(&config.character_id)
                .is_some_and(|kit| kit.supports_armor_pressure())
            {
                return Err("armor pressure requires Zankou or Exe".into());
            }
            super::ExactFraction::from_ratio(pressure)?;
        }
        previous = event.timestamp_us;
    }
    Ok(())
}

pub(super) fn settle(
    ctx: &mut CallbackContext<'_>,
    event_index: usize,
) -> Result<Option<GameActorInterruptReceipt>, String> {
    let actor_index = ctx.request.interrupt_events[event_index].actor_index;
    if let Some(receipt) = crate::gear::arc::Arc::interrupt_startup(ctx, actor_index, event_index)?
    {
        trace_interrupt(ctx, actor_index, event_index, &receipt);
        return Ok(ctx.state.record_detail.then_some(receipt));
    }
    if let Some(pressure) = ctx.request.interrupt_events[event_index].armor_damage
        && let Some(kit) =
            crate::registry::lookup_kit(&ctx.request.actors[actor_index].character_id)
        && let Some(receipt) = kit.absorb_interrupt(ctx, actor_index, event_index, pressure)?
    {
        return Ok(ctx.state.record_detail.then_some(receipt));
    }
    let handler = crate::registry::interrupt_handler(&ctx.request.actors[actor_index])?;
    let receipt = handler(ctx, actor_index, event_index)?;
    if let Some(command) = receipt.interrupted_command_index {
        super::pause::cancel_cinematic(ctx.state, ctx.queue, actor_index, Some(command))?;
    }
    trace_interrupt(ctx, actor_index, event_index, &receipt);
    Ok(ctx.state.record_detail.then_some(receipt))
}

fn trace_interrupt(
    ctx: &mut CallbackContext<'_>,
    actor_index: usize,
    event_index: usize,
    receipt: &GameActorInterruptReceipt,
) {
    ctx.trace.detail(|| super::GameEventReceipt {
        time_us: ctx.state.current_time_us,
        phase: "SettlementAndDeath".into(),
        event_kind: "actor_interrupt".into(),
        active_actor: ctx.state.active_actor_index,
        hit_index: None,
        from_actor: None,
        to_actor: Some(actor_index),
        energy_change: None,
        energy_fanout: None,
        data: Some(super::GameEventPayload {
            event_index: Some(event_index),
            command_index: receipt.interrupted_command_index,
            count: Some(receipt.cancelled_hit_deliveries),
            field_cancelled: receipt.field_cancelled.then_some(true),
            ..Default::default()
        }),
    });
}
