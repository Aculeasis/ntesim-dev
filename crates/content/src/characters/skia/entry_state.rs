//! Actual Skill.4 control state consumed by teammate entry selectors.
use crate::runtime_api::{CallbackContext, CastContext};
use crate::simulation::events::{GameEventData, ScheduledGameEvent};

pub(super) const SKILL_IMPACTS_US: [u64; 6] =
    [153_592, 216_117, 296_382, 369_313, 871_421, 913_168];
pub(super) const CRIT_RATE_MARKER_US: u64 = 153_991;
const GNAW_PERIOD_US: u64 = 350_000;

pub(super) const SKILL_COOLDOWN_US: u64 = 15_000_000;

pub(crate) fn public_skill_timing() -> (u64, u64, u64) {
    (1_335_873, SKILL_COOLDOWN_US + 154_028, SKILL_IMPACTS_US[0])
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Boundary {
    CritRate { command_index: usize },
    Begin { command_index: usize },
    Attack,
    End,
}

pub(crate) fn is_sneaking(actor: &crate::simulation::state::ActorRuntime, now: u64) -> bool {
    actor.hp > 0
        && matches!(&actor.character, crate::characters::RuntimeState::Skia(state) if state.gnaw_until_us > now)
}

pub(crate) fn leave(ctx: &mut CallbackContext<'_>, actor: usize, continue_redirect: bool) {
    let now = ctx.state.current_time_us;
    let runtime = &mut ctx.state.actors[actor];
    if let crate::characters::RuntimeState::Skia(state) = &mut runtime.character {
        state.gnaw_until_us = 0;
        state.ordinary_dash_started_us = None;
        if state.normal_unbound_input_deadline_us.take().is_some() {
            // A legal switch ends the outgoing Normal's recovery.
            runtime.locked_until_us = runtime.locked_until_us.min(now);
        }
    }
    ctx.queue.retain_raw(|_, event| match &event.data {
        GameEventData::Content(crate::callbacks::ContentEvent::SkiaEntryState {
            actor_index,
            boundary,
            ..
        }) if *actor_index == actor => {
            continue_redirect && matches!(boundary, Boundary::CritRate { .. })
        }
        _ => true,
    });
}

pub(crate) fn before_cast(ctx: &mut CastContext<'_>) -> Result<(), String> {
    if is_sneaking(ctx.actor, ctx.time_us)
        && matches!(
            ctx.ability_id,
            "GA_Skia_Melee" | "GA_Skia_QTE" | "GA_Skia_UltraSkill"
        )
    {
        let state = ctx.actor.character.skia_mut()?;
        state.gnaw_until_us = 0;
        let actor = ctx.actor_index;
        ctx.queue.retain_raw(|_, event| {
            !matches!(&event.data, GameEventData::Content(
                crate::callbacks::ContentEvent::SkiaEntryState { actor_index, .. }) if *actor_index == actor)
        });
    }
    Ok(())
}

pub(crate) fn on_cast(ctx: &mut CastContext<'_>) -> Result<(), String> {
    if ctx.ability_id != "GA_Skia_Skill" {
        return Ok(());
    }
    let (_, cooldown_us, _) = public_skill_timing();
    ctx.actor.ability_cooldowns.insert(
        "GA_Skia_Skill".into(),
        ctx.time_us
            .checked_add(cooldown_us)
            .ok_or("Skia cooldown overflow")?,
    );
    let state = ctx.actor.character.skia_mut()?;
    state.gnaw_generation = state
        .gnaw_generation
        .checked_add(1)
        .ok_or("Skia generation overflow")?;
    state.gnaw_until_us = 0;
    state.gnaw_command = ctx.command_index;
    if ctx.config.awakening.has_effect(2) {
        schedule(
            ctx.queue,
            ctx.sequence,
            ctx.actor_index,
            state.gnaw_generation,
            ctx.time_us
                .checked_add(CRIT_RATE_MARKER_US)
                .ok_or("Skia Skill.6 marker overflow")?,
            Boundary::CritRate {
                command_index: ctx.command_index,
            },
        )?;
    }
    schedule(
        ctx.queue,
        ctx.sequence,
        ctx.actor_index,
        state.gnaw_generation,
        ctx.time_us
            .checked_add(1_048_984)
            .ok_or("Skia Gnaw marker overflow")?,
        // Gnaw starts at Skill.4 on the cast clock. Only the resulting
        // attacks and expiry run on World time.
        Boundary::Begin {
            command_index: ctx.command_index,
        },
    )
}

pub(crate) fn event(
    ctx: &mut CallbackContext<'_>,
    actor: usize,
    generation: u64,
    boundary: Boundary,
) -> Result<(), String> {
    let now = ctx.state.current_time_us;
    let runtime = &mut ctx.state.actors[actor];
    let state = runtime.character.skia_mut()?;
    let command = state.gnaw_command;
    // Skill.6 belongs to the cast. Field exit retires only the shadow's generation.
    let live = match boundary {
        Boundary::CritRate { command_index } => command_index == command,
        _ => generation == state.gnaw_generation && ctx.state.active_actor_index == actor,
    };
    if runtime.hp == 0 || !live {
        return Ok(());
    }
    match boundary {
        Boundary::CritRate { .. } => {
            use super::parameters::PARAMETERS;
            use ntesim_core::buffs::dispatch::{BuffRecipient, BuffStackingScope};

            crate::simulation::state::apply_timed_buff(
                &mut ctx.state.buffs,
                crate::simulation::state::TimedBuffDeclaration::reset(
                    "skia.a2_crit_rate",
                    &ctx.request.actors[actor].character_id,
                    BuffRecipient::SelfActor,
                    PARAMETERS.a2_duration_us,
                    BuffStackingScope::PerSource,
                    std::collections::BTreeMap::from([(
                        "crit_rate_bonus".into(),
                        PARAMETERS.a2_crit_rate,
                    )]),
                ),
                actor,
                runtime.world_time_us,
            )
        }
        Boundary::Begin { .. } => {
            state.gnaw_until_us = now
                .checked_add(5_000_000)
                .ok_or("Skia Gnaw duration overflow")?;
            schedule(
                ctx.queue,
                ctx.sequence,
                actor,
                generation,
                now.checked_add(GNAW_PERIOD_US)
                    .ok_or("Skia Gnaw attack overflow")?,
                Boundary::Attack,
            )?;
            schedule(
                ctx.queue,
                ctx.sequence,
                actor,
                generation,
                state.gnaw_until_us,
                Boundary::End,
            )?;
            ctx.trace.detail(|| crate::simulation::GameEventReceipt {
                time_us: now,
                phase: "BuffTickOrExpiry".into(),
                event_kind: "skia_gnaw_enter".into(),
                active_actor: actor,
                hit_index: None,
                from_actor: Some(actor),
                to_actor: Some(actor),
                energy_change: None,
                energy_fanout: None,
                data: Some(crate::simulation::GameEventPayload {
                    expires_at_us: Some(state.gnaw_until_us),
                    ..Default::default()
                }),
            });
            Ok(())
        }
        Boundary::Attack if state.gnaw_until_us > now => {
            let until = state.gnaw_until_us;
            super::skill::schedule_shadow_atk(ctx, actor, command)?;
            let next = now
                .checked_add(GNAW_PERIOD_US)
                .ok_or("Skia Gnaw attack overflow")?;
            if next < until {
                schedule(
                    ctx.queue,
                    ctx.sequence,
                    actor,
                    generation,
                    next,
                    Boundary::Attack,
                )?;
            }
            Ok(())
        }
        Boundary::End if state.gnaw_until_us == now => {
            state.gnaw_until_us = 0;
            Ok(())
        }
        _ => Ok(()),
    }
}

fn schedule(
    queue: &mut crate::simulation::timer_queue::EventQueue,
    seq: &mut u64,
    actor_index: usize,
    generation: u64,
    time_us: u64,
    boundary: Boundary,
) -> Result<(), String> {
    crate::runtime_api::increment_sequence(seq)?;
    queue.push(ScheduledGameEvent {
        time_us,
        priority: ntesim_core::execution::CausalPriority::BuffTickOrExpiry,
        seq: *seq,
        data: GameEventData::Content(crate::callbacks::ContentEvent::SkiaEntryState {
            actor_index,
            generation,
            boundary,
        }),
    });
    Ok(())
}
