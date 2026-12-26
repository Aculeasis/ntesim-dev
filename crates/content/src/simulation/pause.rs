//! Generation-owned cinematic pause transitions on the shared runtime clock.
use super::events::{GameEventData, ScheduledGameEvent};
use super::state::GameSimulatorState;
use crate::simulation::timer_queue::EventQueue;
use ntesim_core::kernel::timing::{ClockDomain, ModePauseKind, PauseOwner};

#[derive(Clone, Copy, Debug)]
pub(crate) struct CinematicCast {
    pub(crate) context: PauseOwner,
    release_us: u64,
    completion_us: u64,
}

pub(crate) fn cancel_cinematic(
    state: &mut GameSimulatorState,
    queue: &mut EventQueue,
    actor: usize,
    command: Option<usize>,
) -> Result<(), String> {
    if let Some(cast) = state.cinematic_casts.get(&actor).copied()
        && command.is_none_or(|command| cast.context.generation == command as u64)
    {
        state
            .mode_clock
            .end_pause(cast.context, state.current_time_us)
            .map_err(|e| e.to_string())?;
        state.cinematic_casts.remove(&actor);
        queue.retain_raw(|_, event| !matches!(event.data, GameEventData::CinematicRelease { context } if context == cast.context));
    }
    Ok(())
}

pub(crate) fn leave_field(
    state: &mut GameSimulatorState,
    queue: &mut EventQueue,
    actor: usize,
    continuing: bool,
) -> Result<(), String> {
    let runtime = &mut state.actors[actor];
    if continuing {
        // On return the owner can still interrupt this Skill or leave again.
        let context = runtime
            .action_clock
            .and_then(ClockDomain::live_action_context)
            .ok_or("Continuing Skill has no action clock")?;
        if context.owner != actor
            || runtime.redirect_cast.map(|index| index as u64) != Some(context.generation)
        {
            return Err("Continuing Skill generation mismatch".into());
        }
        if let Some(domain @ ClockDomain::Action { .. }) = runtime.action_clock {
            let continuing = state
                .mode_clock
                .continue_action(domain)
                .ok_or("Missing Skill clock at field transfer")?;
            runtime.action_clock = Some(continuing);
            queue.bind_action(continuing);
        }
    } else {
        runtime.interruptible_cast = false;
        runtime.redirect_cast = None;
        runtime.last_action_start_us = state.current_time_us;
    }
    cancel_cinematic(state, queue, actor, None)?;
    queue.sync(&state.mode_clock)
}

pub(crate) fn committed(
    state: &mut GameSimulatorState,
    request: &super::GameScenarioRequest,
    queue: &mut EventQueue,
    sequence: &mut u64,
    actor: usize,
    command: usize,
    primary_slot: Option<super::metadata::PrimaryActionSlot>,
    ability: &str,
    damage_effect_id: &str,
) -> Result<(), String> {
    // A new legal input may cancel its own old finite cinematic. Buffs and
    // independent producers never inherit the old cast's exemption.
    cancel_cinematic(state, queue, actor, None)?;
    let is_ultimate = primary_slot == Some(super::metadata::PrimaryActionSlot::Ultimate);
    let context = PauseOwner {
        owner: actor,
        generation: command as u64,
    };
    let character_id = &request.actors[actor].character_id;
    let kit = crate::registry::lookup_kit(character_id);
    let (active_stop, mode_generation) = kit.map_or((false, None), |kit| {
        kit.action_stop_policy(&state.actors[actor], is_ultimate, state.current_time_us)
    });
    if let Some(previous) = state.actors[actor]
        .action_clock
        .and_then(ClockDomain::live_action_context)
    {
        state.mode_clock.remove_action(previous);
    }
    state.mode_clock.register_action(context, active_stop);
    let domain = ClockDomain::Action {
        context,
        advance_during_active_stop: active_stop,
    };
    state.actors[actor].action_clock = Some(domain);
    queue.bind_action(domain);
    if let Some(generation) = mode_generation {
        queue.bind_mode(generation, context);
    }
    state.actors[actor].redirect_cast =
        (primary_slot == Some(super::metadata::PrimaryActionSlot::Skill)).then_some(command);
    let is_boss = request
        .targets
        .get(request.aim_target(command))
        .is_some_and(|target| target.is_boss);
    let binding = crate::characters::cinematics::action_binding(
        character_id,
        primary_slot,
        ability,
        damage_effect_id,
        is_boss,
    )?;
    let binding = if is_ultimate && request.uses_source_timing() {
        kit.and_then(|kit| kit.source_cinematic_release(&state.actors[actor], ability))
            .or(binding)
    } else {
        binding
    };
    let Some(binding) = binding else {
        return queue.sync(&state.mode_clock);
    };
    let now = state.current_time_us;
    // At commitment the owner has already projected its recovery through
    // inherited hitlag. Project the montage marker through that same clock.
    // Later contacts extend both from this baseline in release_cinematic.
    let marker = |progress_us| {
        if request.uses_source_timing()
            && let Some(clock) = state.actors[actor]
                .character
                .owner_state()
                .and_then(|owner| owner.cinematic_clock())
        {
            return clock
                .resolve_real_deadline(actor, now, progress_us)
                .map_err(|error| format!("cinematic release deadline: {error}"));
        }
        now.checked_add(progress_us)
            .ok_or_else(|| "cinematic release deadline overflow".to_string())
    };
    use crate::characters::cinematics::Release;
    let (release_us, provenance) = match binding {
        Release::PauseEnd { progress_us, montage } => (
            marker(progress_us)?,
            format!("Retrieved {montage} GamePause_NS end at {progress_us} montage microseconds"),
        ),
        Release::TimeStop => {
            state.mode_clock.start_pause(context, ModePauseKind::Cinematic, now).map_err(|e| e.to_string())?;
            state.timer_bindings.insert(actor, "Modeled connected pause: World's Tide commitment -> sourced EnterTimeStop -> actual finisher, expiry or defeat".into());
            return queue.sync(&state.mode_clock);
        }
        Release::Notify { progress_us, montage } => (
            marker(progress_us)?,
            format!("Retrieved {montage}: Common.EndAbilitySkill at {progress_us} montage microseconds; selected mode-timer release"),
        ),
        Release::BeforeRecoveryEnd { tail_us, montage } => (
            state.actors[actor].locked_until_us.checked_sub(tail_us)
                .ok_or("cinematic release precedes commitment")?,
            format!("Retrieved {montage}: Common.EndAbilitySkill {tail_us} microseconds before recovery"),
        ),
        Release::ActionCompletion => (
            {
                let completion = crate::characters::source_choices::completion_deadline(
                    &state.actors[actor],
                    now,
                    request.uses_source_timing(),
                );
                if completion > now { completion } else {
                    now.checked_add(crate::characters::cinematics::FALLBACK_ACTION_RECOVERY_US)
                        .ok_or("modeled owner completion overflow")?
                }
            },
            "Modeled owner action-completion fallback; no reliable Common.EndAbilitySkill release is bound".into(),
        ),
    };
    if release_us <= now {
        return Err(
            "supported Ultimate requires a positive owner cinematic release binding".into(),
        );
    }
    start_finite_cinematic(state, queue, sequence, context, release_us, provenance)
}

pub(crate) fn start_finite_cinematic(
    state: &mut GameSimulatorState,
    queue: &mut EventQueue,
    sequence: &mut u64,
    context: PauseOwner,
    release_us: u64,
    provenance: String,
) -> Result<(), String> {
    let actor = context.owner;
    let now = state.current_time_us;
    state
        .mode_clock
        .start_pause(context, ModePauseKind::Cinematic, now)
        .map_err(|e| e.to_string())?;
    state.timer_bindings.insert(actor, provenance);
    state.cinematic_casts.insert(
        actor,
        CinematicCast {
            context,
            release_us,
            completion_us: state.actors[actor].locked_until_us,
        },
    );
    schedule_release(queue, sequence, context, release_us)?;
    queue.sync(&state.mode_clock)
}

fn schedule_release(
    queue: &mut EventQueue,
    sequence: &mut u64,
    context: PauseOwner,
    time_us: u64,
) -> Result<(), String> {
    crate::runtime_api::increment_sequence(sequence)?;
    queue.push(ScheduledGameEvent {
        time_us,
        seq: *sequence,
        priority: crate::execution::CausalPriority::ModePause,
        data: GameEventData::CinematicRelease { context },
    });
    Ok(())
}

pub(crate) fn release_cinematic(
    state: &mut GameSimulatorState,
    queue: &mut EventQueue,
    sequence: &mut u64,
    context: PauseOwner,
) -> Result<(), String> {
    let Some(cast) = state
        .cinematic_casts
        .get(&context.owner)
        .filter(|cast| cast.context == context)
        .copied()
    else {
        return Ok(());
    };
    // Positive local montage delay already consumed by the owner moves its end
    // marker too. The owner's unchanged recovery profile remains authoritative.
    let delay = state.actors[context.owner]
        .locked_until_us
        .saturating_sub(cast.completion_us);
    let release = cast
        .release_us
        .checked_add(delay)
        .ok_or("cinematic release projection overflow")?;
    if state.actors[context.owner].hp > 0 && release > state.current_time_us {
        return schedule_release(queue, sequence, context, release);
    }
    cancel_cinematic(
        state,
        queue,
        context.owner,
        Some(context.generation as usize),
    )
}

/// Current checked projection of the live finite cinematic endpoint. Consumers
/// composing an existing local suspension count only its uncovered action tail.
pub(crate) fn cinematic_release_deadline(
    state: &GameSimulatorState,
    owner: usize,
) -> Result<Option<u64>, String> {
    state
        .cinematic_casts
        .get(&owner)
        .map(|cast| {
            cast.release_us
                .checked_add(
                    state.actors[owner]
                        .locked_until_us
                        .saturating_sub(cast.completion_us),
                )
                .ok_or_else(|| "cinematic release projection overflow".into())
        })
        .transpose()
}

pub(super) fn player_input_deadline(
    state: &GameSimulatorState,
    recovery_us: u64,
) -> Result<u64, String> {
    let mut deadline = recovery_us;
    for &owner in state.cinematic_casts.keys() {
        if let Some(release) = cinematic_release_deadline(state, owner)? {
            deadline = deadline.max(release);
        }
    }
    Ok(deadline)
}
