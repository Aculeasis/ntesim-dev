use super::skill::{BURST, BURST_RELEASE_US, FINISHER, FINISHER_A2, NORMAL, SKILL};
use crate::runtime_api::{ActorHitContext, CallbackContext, CastContext};
use crate::simulation::{
    GameScenarioRequest, PlayerInput, events::GameEventData, state::ActorRuntime,
    timer_queue::EventQueue,
};
use ntesim_core::kernel::timing::{HitlagTracker, HitlagWindow};

struct NormalGates {
    jump: u64,
    skill: u64,
    burst: u64,
    combo: Option<u64>,
}

// Combo starts use BP_JumpSection's marker and frame delay.
pub(super) const NORMAL_FOUR_COMBO_US: u64 = 1_580_369;
const NORMAL_GATES: [NormalGates; 5] = [
    NormalGates {
        jump: 231_121,
        skill: 1_017_394,
        burst: 1_017_394,
        combo: Some(332_579),
    },
    NormalGates {
        jump: 166_090,
        skill: 934_875,
        burst: 934_875,
        combo: Some(682_873),
    },
    NormalGates {
        jump: 168_689,
        skill: 1_018_190,
        burst: 1_018_190,
        combo: Some(350_593),
    },
    NormalGates {
        jump: 135_418,
        skill: 1_497_751,
        burst: 2_400_811,
        combo: Some(NORMAL_FOUR_COMBO_US),
    },
    NormalGates {
        jump: 591_212,
        skill: 754_457,
        burst: 754_457,
        combo: None,
    },
];

#[derive(Clone, Copy, Debug)]
pub(super) enum Kind {
    Normal(usize),
    Branch(u64),
    Barrage,
    Xiaozhen,
    Burst(u64),
    Riposte,
}

#[derive(Clone, Debug)]
pub(super) struct Action {
    kind: Kind,
    owner: usize,
    command: usize,
    started_us: u64,
    lag: HitlagTracker,
    pause_started: bool,
}

impl Action {
    fn new(kind: Kind, owner: usize, command: usize, started_us: u64) -> Self {
        Self {
            kind,
            owner,
            command,
            started_us,
            lag: HitlagTracker::default(),
            pause_started: false,
        }
    }

    fn deadline(&self, progress: u64) -> Result<u64, String> {
        self.lag
            .resolve_real_deadline(self.owner, self.started_us, progress)
            .map_err(|error| format!("Linko input deadline: {error:?}"))
    }
}

pub(super) fn bind(ctx: &mut CastContext<'_>, kind: Kind) -> Result<(), String> {
    if ctx.request.uses_source_timing() {
        ctx.actor.character.linko_mut()?.action = Some(Action::new(
            kind,
            ctx.actor_index,
            ctx.command_index,
            ctx.time_us,
        ));
    }
    Ok(())
}

pub(super) fn bind_xiaozhen(
    ctx: &mut CallbackContext<'_>,
    owner: usize,
    origin: usize,
) -> Result<(), String> {
    if ctx.request.uses_source_timing() {
        ctx.state.actors[owner].character.linko_mut()?.action = Some(Action::new(
            Kind::Xiaozhen,
            owner,
            origin,
            ctx.state.current_time_us,
        ));
    }
    Ok(())
}

pub(crate) fn recovery(
    request: &GameScenarioRequest,
    actor: &ActorRuntime,
    input: &str,
) -> Option<u64> {
    let state = actor.character.linko().ok()?;
    if input == "jump" && state.airborne {
        return None;
    }
    let action = state
        .action
        .as_ref()
        .filter(|action| action.started_us == actor.last_action_start_us);
    let gate = if request.uses_source_timing() {
        action.and_then(|action| deadline(action, input))
    } else {
        None
    };
    gate.or_else(|| (input == "jump").then_some(actor.locked_until_us))
}

pub(crate) fn held_normal_recovery(
    request: &GameScenarioRequest,
    actor: &ActorRuntime,
    input: &str,
    hold: crate::simulation::GameHoldInput,
) -> Option<u64> {
    (request.uses_source_timing()
        && input == NORMAL
        && hold.duration_us > 0
        && !actor.character.linko().ok()?.riposte_ready)
        .then_some(actor.locked_until_us)
}

fn deadline(action: &Action, input: &str) -> Option<u64> {
    let progress = match (action.kind, input) {
        (Kind::Normal(stage), "jump") => NORMAL_GATES[stage].jump,
        (Kind::Normal(stage), SKILL) => NORMAL_GATES[stage].skill,
        (Kind::Normal(stage), BURST) => NORMAL_GATES[stage].burst,
        (Kind::Normal(stage), NORMAL) => NORMAL_GATES[stage].combo?,
        (Kind::Branch(hold_us), "jump") => hold_us.checked_add(398_500)?,
        (Kind::Barrage, "jump") => 178_339,
        // The finisher's montage prohibition ends at 2_509_208. Its
        // separate switch-blocking effect clears at Common.EndAbilitySkill.
        (Kind::Burst(finisher_start), "switch_actor") => {
            finisher_start.checked_add(BURST_RELEASE_US)?
        }
        (Kind::Riposte, "jump" | SKILL) => 0,
        _ => return None,
    };
    action.deadline(progress).ok()
}

pub(super) fn contact(ctx: &mut ActorHitContext<'_>) -> Result<(), String> {
    let state = ctx.actor.character.linko_mut()?;
    let Some(action) = &mut state.action else {
        return Ok(());
    };
    if action.command != ctx.command_index || action.pause_started {
        return Ok(());
    }
    if ctx.damage_effect_id == super::skill::RIPOSTE_PACKET {
        // Every remaining request lies beyond this 60 ms window at rate 0.05.
        // The modulation contact is recorded after the pause, once per request.
        if state.modulation_contact == Some((ctx.command_index, ctx.time_us)) {
            return Ok(());
        }
        let now = ctx.time_us;
        let owner = ctx.actor_index;
        let command = ctx.command_index;
        crate::simulation::timer_state::future(&mut ctx.actor.locked_until_us, now, 57_000)?;
        return ctx.queue.update_events_in_place(
            |event| {
                matches!(
                    &event.data,
                    GameEventData::HitDelivery { actor_index, command_index, .. }
                        if *actor_index == owner && *command_index == command
                )
            },
            |mut time, _| {
                crate::simulation::timer_state::future(&mut time, now, 57_000)?;
                Ok(Some(time))
            },
        );
    }
    let (onset_us, duration_real_us, dilated_rate_ppm) = match ctx.damage_effect_id {
        "GE_Player_Radio072_Melee1_Damage" => (0, 60_000, 10_000),
        "GE_Player_Radio072_Melee3_Damage" => (16_700, 200_000, 150_000),
        "GE_Player_Radio072_Melee4_Damage" => (16_700, 70_000, 10_000),
        "GE_Player_Radio072_Melee5_Damage" => (16_700, 100_000, 10_000),
        "GE_Player_Radio072_Branch_Damage" => (16_700, 150_000, 50_000),
        super::synced::XIAOZHEN_FINISH => (16_700, 150_000, 10_000),
        FINISHER | FINISHER_A2 => (16_700, 350_000, 200_000),
        _ => return Ok(()),
    };
    action
        .lag
        .add_window(HitlagWindow {
            actor_index: ctx.actor_index,
            start_real_us: ctx
                .time_us
                .checked_add(onset_us)
                .ok_or("Linko contact pause onset overflow")?,
            duration_real_us,
            dilated_rate_ppm,
        })
        .map_err(|error| format!("Linko contact pause: {error:?}"))?;
    action.pause_started = true;
    // These contacts are each the final hit of their own montage. Recovery
    // and input gates can move while settled hits keep their timestamps.
    let recovery = ctx.actor.locked_until_us.saturating_sub(action.started_us);
    ctx.actor.locked_until_us = action.deadline(recovery)?;
    Ok(())
}

pub(crate) fn leave_field(actor: &mut ActorRuntime) -> Result<(), String> {
    let state = actor.character.linko_mut()?;
    state.action = None;
    Ok(())
}

pub(super) fn retire(
    actor: &mut ActorRuntime,
    queue: &mut EventQueue,
    owner: usize,
) -> Result<(), String> {
    let state = actor.character.linko_mut()?;
    let Some(action) = state.action.take() else {
        return Ok(());
    };
    if matches!(action.kind, Kind::Normal(_) | Kind::Barrage | Kind::Riposte) {
        queue.retain(|event| {
            !matches!(
                &event.data,
                GameEventData::HitDelivery { actor_index, command_index, .. }
                    | GameEventData::Content(crate::callbacks::ContentEvent::LinkoSync {
                        actor_index,
                        command_index,
                        from_skill: true,
                        ..
                    })
                    if *actor_index == owner && *command_index == action.command
            )
        });
    }
    Ok(())
}

pub(crate) fn committed_input(
    ctx: &mut CallbackContext<'_>,
    owner: usize,
    input: PlayerInput,
) -> Result<(), String> {
    if ctx.request.uses_source_timing() && matches!(input, PlayerInput::Jump | PlayerInput::Dash) {
        let actor = &mut ctx.state.actors[owner];
        retire(actor, ctx.queue, owner)?;
        // Player input has already established the airborne state for Jump.
        let state = actor.character.linko_mut()?;
        state.normal_stage = 0;
        state.normal_started_us = None;
    }
    Ok(())
}
