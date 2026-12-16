use crate::callbacks::ContentEvent;
use crate::simulation::GameScenarioRequest;
use crate::simulation::events::{GameEventData, ScheduledGameEvent};

pub(crate) fn execute_owner(
    request: &GameScenarioRequest,
    state: &crate::simulation::state::GameSimulatorState,
    parent_actor: usize,
    target_index: usize,
    hp_loss: u64,
) -> Option<usize> {
    if hp_loss == 0 || state.targets[target_index].hp_current == 0 {
        return None;
    }
    let target = &state.targets[target_index];
    let threshold = if target.is_boss { 5 } else { 10 };
    if u128::from(target.hp_current) * 100 >= u128::from(target.hp_max) * threshold {
        return None;
    }
    state.actors.iter().enumerate().find_map(|(index, actor)| {
        let crate::characters::RuntimeState::Baicang(field) = &actor.character else {
            return None;
        };
        (actor.hp > 0
            && field.domain_start_us <= state.current_time_us
            && field.domain_until_us > state.current_time_us
            && ((index == parent_actor && state.active_actor_index == index)
                || request.actors[index].awakening.has_resonance_6()))
        .then_some(index)
    })
}

pub(crate) fn intercept_fatal_hit(
    ctx: &mut crate::runtime_api::IncomingHpContext<'_>,
    vitals: &mut ntesim_core::state::VitalState,
) -> Result<bool, String> {
    let now_us = ctx.state.current_time_us;
    let actor_index = ctx.actor_index;
    let hp_before = ctx.hp_before;
    let residual = ctx.residual;
    let field = ctx.state.actors[actor_index].character.baicang_mut()?;
    if !field.fatal_hit_armed || now_us < field.domain_start_us || now_us >= field.domain_until_us {
        return Ok(false);
    }
    field.fatal_hit_armed = false;
    field.fatal_hit_debt_total = field.fatal_hit_debt_total.saturating_add(residual);
    field.domain_until_us = field.domain_until_us.min(now_us.saturating_add(3_000_000));
    let end = field.domain_until_us;
    let generation = field.domain_generation;
    vitals
        .settle_hp_damage(hp_before.saturating_sub(1))
        .map_err(|e| format!("settle HP failed: {e:?}"))?;

    // Move the existing ObjectLifetime event. Its settlement priority keeps
    // a final World tick at exactly the same instant eligible for delivery.
    ctx.queue.update_events_in_place(
        |event| {
            matches!(
                &event.data,
                GameEventData::Content(ContentEvent::BaicangDomainEnd {
                    actor_index: owner, generation: live, ..
                }) if *owner == actor_index && *live == generation
            )
        },
        |_, event| {
            if let GameEventData::Content(ContentEvent::BaicangDomainEnd { fatal_debt, .. }) =
                &mut event.data
            {
                *fatal_debt = residual;
            }
            Ok(Some(end))
        },
    )?;
    ctx.trace.detail(|| crate::simulation::GameEventReceipt {
        time_us: now_us,
        phase: "HitDelivery".into(),
        event_kind: "baicang_fatal_hit_intercepted".into(),
        active_actor: ctx.state.active_actor_index,
        hit_index: None,
        from_actor: None,
        to_actor: Some(actor_index),
        energy_change: None,
        energy_fanout: None,
        data: Some(crate::simulation::GameEventPayload {
            amount: Some(residual),
            hp_after: Some(1),
            duration_us: Some(end - now_us),
            ..Default::default()
        }),
    });

    Ok(true)
}

// World may be paused at the instant ObjectLifetime reaches the endpoint.
// Start the independent installments here, never from a predicted absolute end.
pub(crate) fn start_repayment(
    ctx: &mut crate::runtime_api::CallbackContext<'_>,
    actor_index: usize,
    residual: u64,
) -> Result<(), String> {
    if residual == 0 {
        return Ok(());
    }
    let end = ctx.state.current_time_us;
    let each = residual / 10;
    for slot in 1..=10 {
        crate::runtime_api::increment_sequence(ctx.sequence)?;
        ctx.queue.push(ScheduledGameEvent {
            time_us: end
                .checked_add(slot * 1_000_000)
                .ok_or("fatal debt deadline overflow")?,
            priority: ntesim_core::execution::CausalPriority::SettlementAndDeath,
            seq: *ctx.sequence,
            data: GameEventData::Content(ContentEvent::BaicangFatalDebtInstallment {
                actor_index,
                amount: if slot == 10 {
                    residual - 9 * each
                } else {
                    each
                },
            }),
        });
    }
    Ok(())
}

pub(crate) fn finishing_damage(
    ctx: &crate::runtime_api::FinishHitContext<'_>,
    owner: usize,
) -> Result<Option<crate::runtime_api::FinishDamage>, String> {
    if execute_owner(
        ctx.request,
        ctx.state,
        ctx.parent_actor,
        ctx.target_index,
        ctx.applied_hp_loss,
    ) != Some(owner)
    {
        return Ok(None);
    }
    Ok(Some(crate::runtime_api::FinishDamage {
        owner,
        ability_id: "GA_Cang_UltraSkill",
        damage_effect_id: "ntesim.baicang.execute",
    }))
}
