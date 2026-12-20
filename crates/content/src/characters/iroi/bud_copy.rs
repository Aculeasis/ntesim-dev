use crate::runtime_api::CallbackContext;
use crate::simulation::reactions::ReactionSnapshot;

// Measured launch approximation from copy visibility, excluding projectile flight.
const COPY_FIRST_LAUNCH_US: u64 = 700_000;
const COPY_INTERVAL_US: u64 = 524_000;
const COPY_SHOTS: u64 = 20;
const COPY_LIFETIME_US: u64 = COPY_FIRST_LAUNCH_US + (COPY_SHOTS - 1) * COPY_INTERVAL_US;

pub(crate) fn iroi_has_b2(request: &crate::simulation::GameScenarioRequest) -> Option<usize> {
    for (index, actor_config) in request.actors.iter().enumerate() {
        if actor_config.character_id == "character:1075" {
            let breakthrough = ntesim_data::skill_levels::breakthrough(
                &actor_config.character_id,
                actor_config.character_level,
                actor_config.character_max_level,
            )
            .unwrap_or(0);
            if breakthrough >= 2 {
                return Some(index);
            }
        }
    }
    None
}

pub(crate) fn on_bud_copy_check(
    ctx: &mut CallbackContext<'_>,
    bud_id: u64,
    snapshot: ReactionSnapshot,
) -> Result<(), String> {
    let Some(iroi_index) = iroi_has_b2(ctx.request) else {
        return Ok(());
    };
    if ctx.state.actors[iroi_index].hp == 0 {
        return Ok(());
    }

    // Check if parent bud still exists
    let bud_exists = ctx
        .state
        .reactions
        .buds()
        .iter()
        .any(|bud| bud.id == bud_id);
    if !bud_exists {
        return Ok(());
    }

    let state = ctx.state.actors[iroi_index].character.iroi_mut()?;
    if state.bud_copy_ids.contains(&bud_id) {
        return Ok(());
    }
    let replaced = (state.bud_copy_ids.len() == 3).then(|| state.bud_copy_ids.pop_front().unwrap());
    state.bud_copy_ids.push_back(bud_id);
    if let Some(replaced) = replaced {
        crate::simulation::reactions::expire_bud(ctx, replaced, true)?;
    }

    // Time Stop can consume the copy's independent lifetime without banking volleys.
    let now = ctx.state.current_time_us;
    let expiry = now
        .checked_add(COPY_LIFETIME_US)
        .ok_or("Iroi copy lifetime overflow")?;
    crate::runtime_api::increment_sequence(ctx.sequence)?;
    ctx.queue.push_on(
        ntesim_core::kernel::timing::ClockDomain::ObjectLifetime,
        crate::simulation::events::ScheduledGameEvent {
            time_us: expiry,
            priority: ntesim_core::execution::CausalPriority::SettlementAndDeath,
            seq: *ctx.sequence,
            data: crate::simulation::events::GameEventData::Content(
                crate::callbacks::ContentEvent::BlossomBudExpiry {
                    bud_id,
                    is_copy: true,
                },
            ),
        },
    );
    for emission in 0..COPY_SHOTS {
        let delay_us = COPY_FIRST_LAUNCH_US + emission * COPY_INTERVAL_US;
        crate::runtime_api::increment_sequence(ctx.sequence)?;
        ctx.queue
            .push(crate::simulation::events::ScheduledGameEvent {
                time_us: now + delay_us,
                priority: ntesim_core::execution::CausalPriority::BuffTickOrExpiry,
                seq: *ctx.sequence,
                data: crate::simulation::events::GameEventData::ReactionPistil(Box::new(
                    crate::simulation::reactions::PistilEvent {
                        bud_id,
                        snapshot: snapshot.clone(),
                        is_copy: true,
                    },
                )),
            });
    }

    Ok(())
}
