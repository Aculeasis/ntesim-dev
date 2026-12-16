//! Current A3/A5 owner effects; explicit fixtures never create enemy behavior.
use super::parameters::PARAMETERS;
use crate::runtime_api::{CallbackContext, CastContext};
use crate::simulation::events::{GameEventData, ScheduledGameEvent};
use crate::simulation::{ExactFraction as F, GameEventPayload, GameEventReceipt};
use ntesim_core::buffs::dispatch::*;
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) enum Event {
    Heal { owner: usize },
    ResonanceAtk { owner: usize },
}
pub(crate) fn schedule_resonance_atk(
    actor: &mut crate::simulation::state::ActorRuntime,
    owner: usize,
    time_us: u64,
    queue: &mut crate::simulation::timer_queue::EventQueue,
    sequence: &mut u64,
) -> Result<(), String> {
    let state = actor.character.zankou_mut()?;
    if actor.hp == 0 || state.r6_atk_pending {
        return Ok(());
    }
    crate::runtime_api::increment_sequence(sequence)?;
    state.r6_atk_pending = true;
    queue.push(ScheduledGameEvent {
        time_us,
        // Model the native next-tick batch after all damage at this timestamp.
        priority: ntesim_core::execution::CausalPriority::ProcCallback,
        seq: *sequence,
        data: GameEventData::Content(crate::callbacks::ContentEvent::ZankouCombat(
            Event::ResonanceAtk { owner },
        )),
    });
    Ok(())
}
fn push(
    queue: &mut crate::simulation::timer_queue::EventQueue,
    seq: &mut u64,
    owner: usize,
    at: u64,
) -> Result<(), String> {
    crate::runtime_api::increment_sequence(seq)?;
    queue.push(ScheduledGameEvent {
        time_us: at,
        priority: ntesim_core::execution::CausalPriority::BuffTickOrExpiry,
        seq: *seq,
        data: GameEventData::Content(crate::callbacks::ContentEvent::ZankouCombat(Event::Heal {
            owner,
        })),
    });
    Ok(())
}
fn delusion(actor: &crate::simulation::state::ActorRuntime, now: u64) -> bool {
    matches!(&actor.character,crate::characters::RuntimeState::Zankou(s) if actor.hp>0 && (s.a1 || s.delusion_until_us>now))
}
pub(crate) fn arm_heal(ctx: &mut CastContext<'_>) -> Result<(), String> {
    schedule_heal(
        ctx.request,
        ctx.actor,
        ctx.actor_index,
        ctx.time_us,
        ctx.queue,
        ctx.sequence,
    )
}

pub(crate) fn arm_passive(ctx: &mut CallbackContext<'_>, owner: usize) -> Result<(), String> {
    schedule_heal(
        ctx.request,
        &mut ctx.state.actors[owner],
        owner,
        ctx.state.current_time_us,
        ctx.queue,
        ctx.sequence,
    )
}

fn schedule_heal(
    request: &crate::simulation::GameScenarioRequest,
    actor: &mut crate::simulation::state::ActorRuntime,
    owner: usize,
    now: u64,
    queue: &mut crate::simulation::timer_queue::EventQueue,
    sequence: &mut u64,
) -> Result<(), String> {
    if !request.actors[owner].awakening.has_effect(3)
        || !delusion(actor, now)
        || actor.character.zankou_mut()?.healing_next_us.is_some()
    {
        return Ok(());
    }
    let at = now.checked_add(1_000_000).ok_or("Zankou heal overflow")?;
    if at > request.absolute_limit_us {
        return Ok(());
    }
    actor.character.zankou_mut()?.healing_next_us = Some(at);
    push(queue, sequence, owner, at)
}
pub(crate) fn initialize(ctx: &mut CallbackContext<'_>) -> Result<(), String> {
    for (owner, config) in ctx.request.actors.iter().enumerate() {
        if config.character_id != "character:1036" || ctx.state.actors[owner].hp == 0 {
            continue;
        }
        if config.awakening.has_effect(5) {
            ctx.state
                .buffs
                .apply_buff(
                    BuffDefinition {
                        id: "zankou.a5_break".into(),
                        source: "character:1036".into(),
                        recipient: BuffRecipient::TeamAll,
                        source_lifetime: BuffSourceLifetime::WhileAlive,
                        stacking_scope: BuffStackingScope::PerSource,
                        duration_us: None,
                        refresh_policy: RefreshPolicy::Reset,
                        max_stacks: 1,
                        decay_policy: DecayPolicy::AllAtOnce,
                        semantic_tags: Default::default(),
                        stat_modifiers: [(
                            "break_damage_bonus".into(),
                            crate::formula::Ratio {
                                numerator: 3,
                                denominator: 1,
                            },
                        )]
                        .into(),
                    },
                    owner,
                    0,
                )
                .map_err(|e| format!("Zankou A5 modifier: {e:?}"))?;
        }
        arm_passive(ctx, owner)?;
    }
    Ok(())
}
pub(crate) fn event(ctx: &mut CallbackContext<'_>, event: Event) -> Result<(), String> {
    let owner = match event {
        Event::Heal { owner } => owner,
        Event::ResonanceAtk { owner } => {
            let actor = &mut ctx.state.actors[owner];
            actor.character.zankou_mut()?.r6_atk_pending = false;
            if actor.hp > 0 {
                crate::simulation::state::apply_timed_buff(
                    &mut ctx.state.buffs,
                    crate::simulation::state::TimedBuffDeclaration::reset(
                        "zankou_resonance_6_atk",
                        "character:1036",
                        BuffRecipient::SelfActor,
                        PARAMETERS.resonance_duration_us,
                        BuffStackingScope::PerSource,
                        [("atk_percent".into(), PARAMETERS.resonance_atk_percent)].into(),
                    ),
                    owner,
                    ctx.state.mode_clock.relative_us(),
                )?;
            }
            return Ok(());
        }
    };
    let now = ctx.state.current_time_us;
    let actor = &mut ctx.state.actors[owner];
    if actor.character.zankou_mut()?.healing_next_us != Some(now) {
        return Ok(());
    }
    actor.character.zankou_mut()?.healing_next_us = None;
    if !delusion(actor, now) {
        return Ok(());
    }
    let max = crate::simulation::state::effective_hp_max(
        &ctx.state.buffs,
        actor.hp_max_base,
        &actor.hp_max_static_bonus,
        owner,
        actor.hp_max,
    )?;
    let heal = ctx.settle_healing(owner, owner, F::new(max.into(), 25)?)?;
    ctx.trace.detail(|| GameEventReceipt {
        time_us: now,
        phase: "BuffTickOrExpiry".into(),
        event_kind: "zankou_a3_heal".into(),
        active_actor: ctx.state.active_actor_index,
        hit_index: None,
        from_actor: Some(owner),
        to_actor: Some(owner),
        energy_change: None,
        energy_fanout: None,
        data: Some(GameEventPayload {
            gross: Some(heal.gross),
            applied: Some(heal.applied),
            ..Default::default()
        }),
    });
    arm_passive(ctx, owner)
}
pub(crate) fn armor_pressure(
    ctx: &mut CallbackContext<'_>,
    owner: usize,
    pressure: crate::formula::Ratio,
) -> Result<bool, String> {
    let now = ctx.state.current_time_us;
    let actor = &mut ctx.state.actors[owner];
    if actor.hp == 0 {
        return Ok(false);
    }
    let state = actor.character.zankou_mut()?;
    let coefficient = if ctx.request.actors[owner].awakening.has_effect(3) && state.is_in_hunt(now)
    {
        F::new(1, 2)?
    } else {
        F::new(1, 1)?
    };
    let effective = F::from_ratio(pressure)?.mul(coefficient)?;
    let total = state
        .armor_pressure_halves
        .unwrap_or(F::new(0, 1)?)
        .add(effective)?;
    state.armor_pressure_halves = Some(total);
    let interrupted = total
        .try_cmp(F::new(1, 1)?)
        .map_err(|e| e.to_string())?
        .is_ge();
    ctx.trace.detail(|| GameEventReceipt {
        time_us: now,
        phase: "SettlementAndDeath".into(),
        event_kind: "zankou_armor_pressure".into(),
        active_actor: ctx.state.active_actor_index,
        hit_index: None,
        from_actor: None,
        to_actor: Some(owner),
        energy_change: None,
        energy_fanout: None,
        data: Some(GameEventPayload {
            exact_delta: Some(effective),
            exact_after: Some(total),
            active: Some(interrupted),
            ..Default::default()
        }),
    });
    Ok(interrupted)
}
pub(crate) fn impulse(
    ctx: &mut CallbackContext<'_>,
    owner: usize,
    command: usize,
) -> Result<(), String> {
    let actor = &ctx.state.actors[owner];
    if actor.hp == 0
        || owner != ctx.state.active_actor_index
        || !ctx.request.actors[owner].awakening.has_effect(5)
    {
        return Ok(());
    }
    let mut remaining = super::parameters::BOX_TARGET_CAP;
    for target in 0..ctx.state.targets.len() {
        if remaining == 0 {
            break;
        }
        if ctx.state.targets[target].hp_current == 0 {
            continue;
        }
        remaining -= 1;
        if !ctx.state.actors[owner]
            .character
            .zankou_mut()?
            .a5_targets
            .insert(target)
        {
            continue;
        }
        crate::simulation::break_state::schedule_unbalance(
            ctx.state,
            ctx.queue,
            ctx.sequence,
            crate::simulation::break_state::BreakTrigger::Command(command),
            owner,
            target,
            Some(F::new(999_999, 1)?.into()),
            true,
            false,
        )?;
        ctx.trace.detail(|| GameEventReceipt {
            time_us: ctx.state.current_time_us,
            phase: "BuffTickOrExpiry".into(),
            event_kind: "zankou_a5_impulse".into(),
            active_actor: ctx.state.active_actor_index,
            hit_index: None,
            from_actor: Some(owner),
            to_actor: None,
            energy_change: None,
            energy_fanout: None,
            data: Some(GameEventPayload {
                command_index: Some(command),
                target_index: Some(target),
                ..Default::default()
            }),
        });
    }
    Ok(())
}

pub(crate) fn transition(
    ctx: &mut crate::runtime_api::CallbackContext<'_>,
    actor: usize,
    event: usize,
) -> Result<crate::simulation::GameActorCombatTransitionReceipt, String> {
    let zankou = ctx.state.actors[actor].character.zankou_mut()?;
    zankou.a5_targets.clear();
    zankou.kindling_stacks = 0;
    zankou.kindling_active_for_ultra = false;
    Ok(crate::simulation::GameActorCombatTransitionReceipt {
        event_index: event,
        actor_index: actor,
        time_us: ctx.state.current_time_us,
        leaving: ctx.request.combat_transition_events[event].leaving,
        malice_granted: crate::simulation::ExactFraction::new(0, 1)?,
        leave_grant_due_us: None,
        resource_deposits: Default::default(),
    })
}
