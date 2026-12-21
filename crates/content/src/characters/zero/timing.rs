//! Armed Zero montage offsets in microseconds before hit pauses.
use crate::runtime_api::{CallbackContext, CastContext};
use crate::simulation::{
    GameScenarioRequest, PlayerInput, events::GameEventData, state::ActorRuntime,
    timer_queue::EventQueue,
};

use super::{awakenings::State, secondary, support};

pub(super) const BURST_HITS: [u64; 7] = [
    2_168_246, 2_322_894, 2_454_433, 2_609_182, 2_745_711, 2_854_089, 3_749_027,
];
pub(super) const BURST_RECOVERY: u64 = 4_169_685;
pub(super) const NORMAL_RECOVERY: u64 = 800_000;
const BURST_SWITCH: u64 = 4_169_965;

#[derive(Clone, Copy, Debug)]
pub(super) enum Kind {
    Normal(usize),
    Skill,
    Burst,
    Support,
    Riposte,
    Dodge { back: bool, critical: bool },
}

#[derive(Clone, Copy, Debug)]
pub(super) struct Action {
    kind: Kind,
    start_us: u64,
    pub(super) command: usize,
}

fn riposte_normal(state: &State) -> Option<std::ops::Range<u64>> {
    let action = state.action?;
    if !matches!(action.kind, Kind::Riposte) {
        return None;
    }
    let pause = if state.secondary_pause_command == Some(action.command) {
        secondary::RIPOSTE_HITSTOP_US
    } else {
        0
    };
    let start = action.start_us.checked_add(pause)?;
    Some(start.checked_add(321_307)?..start.checked_add(976_638)?)
}

pub(crate) fn normal_stage(state: &State, now: u64) -> usize {
    if let Some(window) = riposte_normal(state) {
        return usize::from(
            state.gender == crate::simulation::ZeroGender::Female && window.contains(&now),
        );
    }
    if let Some(Action {
        kind: Kind::Normal(stage),
        start_us,
        ..
    }) = state.action
    {
        if super::profile::profile(state.gender).normals[stage]
            .next
            .is_some_and(|(_, end)| now.saturating_sub(start_us) < end)
        {
            return state.normal_stage;
        }
        return 0;
    }
    crate::characters::normal::after_gap(state.normal_stage, state.normal_started_us, now)
}

/// The two female Melee3 contacts belong to one actor launched by N2.
/// Its second tick neither blocks the next input nor depends on the montage.
pub(super) fn producer_release(actor: &ActorRuntime) -> Option<u64> {
    let crate::characters::RuntimeState::Zero(state) = &actor.character else {
        return None;
    };
    let action = state.action?;
    if state.gender != crate::simulation::ZeroGender::Female
        || !matches!(action.kind, Kind::Normal(1))
    {
        return None;
    }
    action
        .start_us
        .checked_add(super::profile::FEMALE.normals[1].hits[1].1)
}

pub(crate) fn clear(actor: &mut ActorRuntime) {
    if let crate::characters::RuntimeState::Zero(state) = &mut actor.character {
        state.action = None;
    }
}

pub(crate) fn recovery(
    request: &GameScenarioRequest,
    actor: &ActorRuntime,
    ability: &str,
    now: u64,
) -> Option<u64> {
    if !request.uses_source_timing() {
        return None;
    }
    let crate::characters::RuntimeState::Zero(state) = &actor.character else {
        return None;
    };
    let action = state.action?;
    if action.start_us != actor.last_action_start_us {
        return None;
    }
    let profile = super::profile::profile(state.gender);
    if ability == secondary::MELEE
        && let Some(window) = riposte_normal(state)
        && now < window.end
    {
        return Some(window.start);
    }
    let variant = |male, female| {
        if state.gender == crate::simulation::ZeroGender::Female {
            female
        } else {
            male
        }
    };
    let offset = match (action.kind, ability) {
        (Kind::Normal(stage), secondary::MELEE) => {
            let normal = &profile.normals[stage];
            normal
                .next
                .filter(|&(_, end)| now.saturating_sub(action.start_us) < end)
                .map_or(normal.any_skill, |(open, _)| open)
        }
        (Kind::Normal(stage), "GA_Female046_Skill" | "GA_Female046_UltraSkill") => {
            profile.normals[stage].any_skill
        }
        (Kind::Normal(stage), "jump") => profile.normals[stage].jump,
        (Kind::Skill, "jump") => profile.skill_jump,
        (Kind::Burst, "switch_actor") => BURST_SWITCH,
        (Kind::Support, "switch_actor") => support::SWITCH_US,
        (Kind::Riposte, "GA_Female046_Skill" | "jump") => 0,
        (
            Kind::Dodge {
                critical: false, ..
            },
            "GA_Female046_Skill",
        ) => 0,
        (
            Kind::Dodge {
                critical: true,
                back: false,
            },
            "GA_Female046_Skill",
        ) => variant(333_716, 312_665),
        (
            Kind::Dodge {
                critical: true,
                back: true,
            },
            "GA_Female046_Skill",
        ) => variant(333_252, 681_412),
        (
            Kind::Dodge {
                critical: true,
                back: true,
            },
            "jump",
        ) => 0,
        (Kind::Dodge { back: false, .. }, "jump") => 82_544,
        (
            Kind::Dodge {
                critical: false,
                back: true,
            },
            "jump",
        ) => 164_091,
        (
            Kind::Dodge {
                critical: false,
                back: false,
            },
            "GA_Female046_UltraSkill",
        ) => variant(383_099, 383_711),
        (
            Kind::Dodge {
                critical: false,
                back: true,
            },
            "GA_Female046_UltraSkill",
        ) => variant(382_701, 383_179),
        (
            Kind::Dodge {
                critical: true,
                back: false,
            },
            "GA_Female046_UltraSkill",
        ) => variant(1_002_075, 998_284),
        (
            Kind::Dodge {
                critical: true,
                back: true,
            },
            "GA_Female046_UltraSkill",
        ) => variant(1_001_267, 1_009_692),
        _ => return None,
    };
    action.start_us.checked_add(offset)
}

fn cancel_unissued(
    queue: &mut EventQueue,
    state: &State,
    action: Option<Action>,
    owner: usize,
    now: u64,
) {
    let Some(action) = action else {
        return;
    };
    let profile = super::profile::profile(state.gender);
    let packet = match action.kind {
        Kind::Normal(1) => {
            let (packet, issued) = profile.normals[1].hits[1];
            // Female N2 spawns once. Both contacts survive after the request,
            // even if the second tick falls inside the following section.
            if now.saturating_sub(action.start_us) >= issued {
                return;
            }
            packet
        }
        Kind::Riposte => profile.riposte,
        _ => return,
    };
    queue.retain_raw(|time, event| {
        time <= now
            || !matches!(&event.data, GameEventData::HitDelivery {
                command_index, actor_index, damage_effect_id, ..
            } if *command_index == action.command && *actor_index == owner && damage_effect_id == packet)
    });
}

pub(super) fn replace_cast(ctx: &mut CastContext<'_>) -> Result<(), String> {
    if ctx.actor_index == ctx.active_actor_index {
        let state = ctx.actor.character.zero_mut()?;
        if ctx.request.uses_source_timing() {
            cancel_unissued(ctx.queue, state, state.action, ctx.actor_index, ctx.time_us);
        }
    }
    Ok(())
}

pub(super) fn track_cast(ctx: &mut CastContext<'_>, kind: Option<Kind>) -> Result<(), String> {
    if ctx.request.uses_source_timing() && ctx.actor_index == ctx.active_actor_index {
        ctx.actor.character.zero_mut()?.action = kind.map(|kind| Action {
            kind,
            start_us: ctx.time_us,
            command: ctx.command_index,
        });
    }
    Ok(())
}

pub(crate) fn committed_input(
    ctx: &mut CallbackContext<'_>,
    owner: usize,
    command: usize,
    input: PlayerInput,
) -> Result<(), String> {
    let actor = &mut ctx.state.actors[owner];
    let state = actor.character.zero_mut()?;
    if !ctx.request.uses_source_timing() {
        return Ok(());
    }
    let now = ctx.state.current_time_us;
    let previous = state.action.take();
    if input == PlayerInput::Jump {
        cancel_unissued(ctx.queue, state, previous, owner, now);
    }
    state.normal_stage = 0;
    state.normal_started_us = None;
    if input == PlayerInput::Dash {
        state.action = Some(Action {
            kind: Kind::Dodge {
                back: ctx.request.is_back_dash(command),
                critical: ctx.request.is_critical_dash(command),
            },
            start_us: now,
            command,
        });
    }
    Ok(())
}
