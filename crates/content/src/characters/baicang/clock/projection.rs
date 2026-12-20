use super::*;
use crate::callbacks::ContentEvent;

#[derive(Clone, Debug)]
struct Anchor {
    seq: u64,
    offset: u64,
    travel: u64,
    emitted_at: u64,
    committed: bool,
}

#[derive(Clone, Debug)]
pub(super) struct Action {
    command: usize,
    start: u64,
    recovery: u64,
    is_skill: bool,
    first_emission: Option<u64>,
    field_generation: Option<u64>,
    anchors: Vec<Anchor>,
}

impl Action {
    pub(super) fn capture(ctx: &CastContext<'_>) -> Result<Self, String> {
        let crate::characters::RuntimeState::Baicang(state) = &ctx.actor.character else {
            return Err("Baicang clock state missing".into());
        };
        let window = state
            .cancel_window
            .ok_or("Baicang clock requires an admitted producer")?;
        let mut anchors = Vec::new();
        for event in ctx.queue.iter() {
            let emitted = match &event.data {
                GameEventData::HitDelivery {
                    actor_index,
                    command_index,
                    ability_id,
                    damage_effect_id,
                    ..
                } if *actor_index == ctx.actor_index
                    && *command_index == ctx.command_index
                    && ability_id == window.ability_id
                    && !damage_effect_id.starts_with("GE_Player_Cang_World")
                    && damage_effect_id != "GE_Player_Cang_UltraSkill_Damage" =>
                {
                    if window.emission == super::super::cancel::EmissionKind::Branch1
                        && damage_effect_id == super::super::branches::BRANCH1_1_PACKET
                    {
                        Some(
                            ctx.time_us
                                .checked_add(window.hold_us)
                                .and_then(|t| t.checked_add(416_667))
                                .ok_or("Baicang branch emitter overflow")?,
                        )
                    } else {
                        Some(window.emitted_at(damage_effect_id, event.time_us)?)
                    }
                }
                GameEventData::Content(
                    ContentEvent::BaicangFieldWords {
                        actor_index,
                        generation,
                        ..
                    }
                    | ContentEvent::BaicangDomainTick {
                        actor_index,
                        generation,
                        ..
                    }
                    | ContentEvent::BaicangDomainEnd {
                        actor_index,
                        generation,
                        ..
                    },
                ) if *actor_index == ctx.actor_index
                    && *generation == state.domain_generation
                    && window.emission == super::super::cancel::EmissionKind::Burst =>
                {
                    Some(state.domain_start_us)
                }
                _ => None,
            };
            if let Some(emitted_at) = emitted {
                anchors.push(Anchor {
                    seq: event.seq,
                    offset: emitted_at
                        .checked_sub(ctx.time_us)
                        .ok_or("Baicang emitter before input")?,
                    travel: event
                        .time_us
                        .checked_sub(emitted_at)
                        .ok_or("Baicang impact before emission")?,
                    emitted_at,
                    committed: false,
                });
            }
        }
        let is_skill = window.ability_id == "GA_Cang_Skill";
        let first_emission = if is_skill {
            anchors.iter().map(|a| a.emitted_at).min()
        } else {
            None
        };
        Ok(Self {
            command: ctx.command_index,
            start: ctx.time_us,
            recovery: ctx.actor.locked_until_us - ctx.time_us,
            is_skill,
            first_emission,
            field_generation: (window.emission == super::super::cancel::EmissionKind::Burst)
                .then_some(state.domain_generation),
            anchors,
        })
    }

    pub(super) fn dodge(window: super::super::cancel::Window, recovery: u64) -> Self {
        Self {
            command: window.command_index,
            start: window.start_us,
            recovery: recovery - window.start_us,
            is_skill: false,
            first_emission: None,
            field_generation: None,
            anchors: Vec::new(),
        }
    }

    pub(super) fn emitted_at(&self, seq: u64) -> Option<u64> {
        self.anchors
            .iter()
            .find(|a| a.seq == seq)
            .map(|a| a.emitted_at)
    }

    pub(super) fn first_skill_emission(&self) -> Option<u64> {
        self.first_emission
    }
}

/// All delayed packets of a Skill share its first emission. Recheck that
/// boundary after contact pause or interruption before changing their clock.
pub(crate) fn skill_flight(
    ctx: &mut CallbackContext<'_>,
    actor_index: usize,
    command_index: usize,
) -> Result<(), String> {
    let clock = &ctx.state.actors[actor_index].character.baicang_mut()?.clock;
    let Some(action) = clock
        .current
        .as_ref()
        .filter(|a| a.command == command_index)
    else {
        return Ok(());
    };
    let Some(emission) = action.first_emission else {
        return Ok(());
    };
    if emission > ctx.state.current_time_us {
        return ctx.enqueue_content(
            emission,
            ntesim_core::execution::CausalPriority::BuffTickOrExpiry,
            ContentEvent::BaicangSkillFlight {
                actor_index,
                command_index,
            },
        );
    }
    let mut released = Vec::new();
    ctx.queue.retain_raw(|time, event| {
        if action
            .anchors
            .iter()
            .any(|a| a.seq == event.seq && a.travel > 0)
        {
            let mut delivery = event.clone();
            delivery.time_us = time;
            released.push(delivery);
            return false;
        }
        true
    });
    for delivery in released {
        ctx.queue
            .push_on(ntesim_core::kernel::timing::ClockDomain::World, delivery);
    }
    Ok(())
}

pub(super) fn project(
    actor: &mut crate::simulation::state::ActorRuntime,
    queue: &mut crate::simulation::timer_queue::EventQueue,
    clock: &mut State,
    actor_index: usize,
    now: u64,
) -> Result<(), String> {
    let Some(action) = &mut clock.current else {
        return Ok(());
    };
    let old_recovery = actor.locked_until_us;
    let state = actor.character.baicang_mut()?;
    if state
        .cancel_window
        .is_none_or(|w| w.command_index != action.command)
        || old_recovery < now
    {
        clock.current = None;
        return Ok(());
    }
    let resolve = |offset| {
        clock
            .tracker
            .resolve_real_deadline(actor_index, action.start, offset)
            .map_err(|e| format!("Baicang caster deadline: {e:?}"))
    };
    let recovery = resolve(action.recovery)?;
    if action.is_skill && action.first_emission.is_some_and(|time| time > now) {
        let offset = action
            .anchors
            .iter()
            .map(|a| a.offset)
            .min()
            .ok_or("Baicang Skill emitter missing")?;
        action.first_emission = Some(resolve(offset)?);
    }
    action
        .anchors
        .retain(|anchor| queue.contains_seq(anchor.seq));
    let mut seq_times = Vec::with_capacity(action.anchors.len());
    for anchor in &mut action.anchors {
        if anchor.emitted_at <= now {
            anchor.committed = true;
        }
        if anchor.committed {
            continue;
        }
        anchor.emitted_at = resolve(anchor.offset)?;
        let time = anchor
            .emitted_at
            .checked_add(anchor.travel)
            .ok_or("Baicang arrival overflow")?;
        seq_times.push((anchor.seq, time));
    }
    if state.normal_started_us == Some(old_recovery) {
        state.normal_started_us = Some(recovery);
    }
    if state.derived_skill_stage_expires_at_us == old_recovery.saturating_add(2_000_000) {
        state.derived_skill_stage_expires_at_us = recovery
            .checked_add(2_000_000)
            .ok_or("Baicang derived deadline overflow")?;
    }
    if state.heavy_dodge_until_us == old_recovery.saturating_add(2_000_000) {
        state.heavy_dodge_until_us = recovery
            .checked_add(2_000_000)
            .ok_or("Baicang Dodge follow-up deadline overflow")?;
    }
    let update_domain =
        action.field_generation == Some(state.domain_generation) && state.domain_start_us > now;
    if update_domain {
        let field_start = resolve(2_664_744)?;
        let duration = state.domain_until_us - state.domain_start_us;
        state.domain_start_us = field_start;
        state.domain_until_us = field_start
            .checked_add(duration)
            .ok_or("Baicang field deadline overflow")?;
    }
    let domain_gen = state.domain_generation;
    let domain_until_us = state.domain_until_us;
    if !seq_times.is_empty() || update_domain {
        queue.update_events_in_place(
            |event| {
                seq_times.iter().any(|(s, _)| *s == event.seq)
                    || (update_domain
                        && matches!(
                            &event.data,
                            GameEventData::Content(ContentEvent::BaicangDomainTick {
                                actor_index: source,
                                generation,
                                ..
                            }) if *source == actor_index && *generation == domain_gen
                        ))
            },
            |_, event| {
                if update_domain
                    && let GameEventData::Content(ContentEvent::BaicangDomainTick {
                        actor_index: source,
                        generation,
                        end_time_us,
                        ..
                    }) = &mut event.data
                    && *source == actor_index
                    && *generation == domain_gen
                {
                    *end_time_us = domain_until_us;
                }
                Ok(seq_times
                    .iter()
                    .find(|(s, _)| *s == event.seq)
                    .map(|(_, t)| *t))
            },
        )?;
    }
    actor.locked_until_us = recovery;
    Ok(())
}
