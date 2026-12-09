use crate::callbacks::ContentEvent;
use crate::runtime_api::CastContext;
use crate::simulation::events::{GameEventData, ScheduledGameEvent};
use crate::simulation::{ExactFraction, GameEventReceipt};
use ntesim_core::execution::CausalPriority;

pub(crate) fn on_cast(ctx: &mut CastContext<'_>) -> Result<(), String> {
    // GA_Edgar_UltraSkill enters Finnegan's Wake state
    // Base duration: 10s (10_000_000 us) per DT_EdgarEffectFigure GA_UltraSkill_Duration
    // Plus 1s per Key of Truth per GA_UltraSkill_PerKeyAddDuration
    super::clock::cast(ctx)
}

pub(crate) fn heal_tick(
    ctx: &mut crate::runtime_api::CallbackContext<'_>,
    actor_index: usize,
    generation: u64,
    _end_time_us: u64,
    interval_us: u64,
    flat_heal: ExactFraction,
    max_hp_ratio: ExactFraction,
) -> Result<(), String> {
    let end_time_us = match &ctx.state.actors[actor_index].character {
        crate::characters::RuntimeState::Edgar(state) => state.finnegan_wake_until_us,
        _ => return Err("periodic producer owner mismatch".into()),
    };

    let is_current = matches!(
        ctx.state.actors[actor_index].character,
        crate::characters::RuntimeState::Edgar(ref state)
            if state.healing_generation == generation
    );
    if !is_current {
        return Ok(());
    }
    if ctx.state.actors[actor_index].hp == 0 {
        if let crate::characters::RuntimeState::Edgar(state) =
            &mut ctx.state.actors[actor_index].character
        {
            state.healing_generation = state
                .healing_generation
                .checked_add(1)
                .ok_or("Edgar healing generation overflow")?;
        }
        ctx.trace.detail(|| GameEventReceipt {
            time_us: ctx.state.current_time_us,
            phase: "BuffTickOrExpiry".into(),
            event_kind: "edgar_healing_cancelled".into(),
            active_actor: ctx.state.active_actor_index,
            hit_index: None,
            from_actor: Some(actor_index),
            to_actor: None,
            energy_change: None,
            energy_fanout: None,
            data: Some(crate::simulation::GameEventPayload {
                reason: Some("source_defeated".into()),
                ..Default::default()
            }),
        });
        return Ok(());
    }
    let target_index = ctx.state.active_actor_index;
    let source_hp_max = crate::simulation::state::effective_hp_max(
        &ctx.state.buffs,
        ctx.state.actors[actor_index].hp_max_base,
        &ctx.state.actors[actor_index].hp_max_static_bonus,
        actor_index,
        ctx.state.actors[actor_index].hp_max,
    )?;
    let base_heal =
        flat_heal.add(ExactFraction::new(source_hp_max.into(), 1)?.mul(max_hp_ratio)?)?;
    let settlement = ctx.settle_healing(actor_index, target_index, base_heal)?;
    let gross_heal = settlement.gross;
    let before = settlement.before_hp;
    if before == 0 {
        ctx.trace.detail(|| GameEventReceipt {
            time_us: ctx.state.current_time_us,
            phase: "BuffTickOrExpiry".into(),
            event_kind: "edgar_healing_tick".into(),
            active_actor: target_index,
            hit_index: None,
            from_actor: Some(actor_index),
            to_actor: Some(target_index),
            energy_change: None,
            energy_fanout: None,
            data: Some(crate::simulation::GameEventPayload {
                target_alive: Some(false),
                gross: Some(gross_heal),
                applied: Some(0),
                overflow: Some(gross_heal),
                ..Default::default()
            }),
        });
    } else {
        ctx.trace.detail(|| GameEventReceipt {
            time_us: ctx.state.current_time_us,
            phase: "BuffTickOrExpiry".into(),
            event_kind: "edgar_healing_tick".into(),
            active_actor: target_index,
            hit_index: None,
            from_actor: Some(actor_index),
            to_actor: Some(target_index),
            energy_change: None,
            energy_fanout: None,
            data: Some(crate::simulation::GameEventPayload {
                target_alive: Some(true),
                hp_max: Some(source_hp_max),
                gross: Some(gross_heal),
                applied: Some(settlement.applied),
                overflow: Some(settlement.excess),
                hp_before: Some(before),
                hp_after: Some(settlement.after_hp),
                ..Default::default()
            }),
        });
    }
    crate::gear::on_healing(ctx, actor_index, target_index, gross_heal)?;
    let next_tick_us = ctx
        .state
        .current_time_us
        .checked_add(interval_us)
        .ok_or("Edgar next healing tick overflow")?;
    if next_tick_us <= end_time_us {
        crate::runtime_api::increment_sequence(ctx.sequence)?;
        ctx.queue.push(ScheduledGameEvent {
            time_us: next_tick_us,
            priority: CausalPriority::BuffTickOrExpiry,
            seq: *ctx.sequence,
            data: GameEventData::Content(ContentEvent::EdgarHealTick {
                actor_index,
                generation,
                end_time_us,
                interval_us,
                flat_heal,
                max_hp_ratio,
            }),
        });
    }
    Ok(())
}
