//! Armed 046 player montage notify coordinates from the October Global export.
use crate::runtime_api::{CallbackContext, CastContext};
use crate::simulation::{
    GameActionCommand, GameDashDirection, GameScenarioRequest, PlayerInput, events::GameEventData,
    state::ActorRuntime, timer_queue::EventQueue,
};

use super::{awakenings::State, secondary, skill, support};

pub(super) const NORMAL_HITS: &[&[u64]] = &[
    &[216_710],
    &[183_794, 448_747],
    &[225_518, 627_435, 683_472],
    &[266_853, 460_393],
    &[524_522],
];
pub(super) const SKILL_HITS: [u64; 4] = [147_581, 265_589, 382_343, 1_131_924];
pub(super) const BURST_HITS: [u64; 7] = [
    2_168_246, 2_322_894, 2_454_433, 2_609_182, 2_745_711, 2_854_089, 3_749_027,
];
pub(super) const SKILL_RECOVERY: u64 = 1_640_747;
const SKILL_SWAP: u64 = 500_000;
pub(super) const BURST_RECOVERY: u64 = 4_169_685;
pub(super) const NORMAL_RECOVERY: u64 = 800_000;
pub(super) const NORMAL_END_RECOVERY: u64 = 916_762;
const NORMAL_ANY_SKILL: [u64; 5] = [
    998_012,
    1_500_388,
    1_750_381,
    2_497_885,
    NORMAL_END_RECOVERY,
];
const NORMAL_JUMP: [u64; 5] = [281_968, 215_478, 716_334, 634_539, 566_360];
// BP_JumpSection's opening marker plus nFrame at 60 fps, and its exclusive end.
const NEXT_NORMAL: [(u64, u64); 4] = [
    (282_772, 1_010_043),
    (482_540, 1_516_840),
    (764_884, 1_761_917),
    (750_262, 2_510_935),
];
const BURST_SWITCH: u64 = 4_169_965;

pub(crate) fn skill_swap_deadline(actor: &ActorRuntime) -> Option<u64> {
    actor
        .locked_until_us
        .checked_sub(SKILL_RECOVERY.saturating_sub(SKILL_SWAP))
}

#[derive(Clone, Copy, Debug)]
pub(super) enum Kind {
    Normal(usize),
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

pub(crate) fn normal_stage(state: &State, now: u64) -> usize {
    if let Some(Action {
        kind: Kind::Normal(stage),
        start_us,
        ..
    }) = state.action
    {
        if NEXT_NORMAL
            .get(stage)
            .is_some_and(|&(_, end)| now.saturating_sub(start_us) < end)
        {
            return state.normal_stage;
        }
        return 0;
    }
    crate::characters::normal::after_gap(state.normal_stage, state.normal_started_us, now)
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
) -> Option<(u64, crate::HypothesisId)> {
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
    let model = match action.kind {
        Kind::Normal(_) => skill::CHAIN_HYPOTHESIS_ID,
        Kind::Burst => skill::BURST_PACKETS_HYPOTHESIS_ID,
        Kind::Support => support::HYPOTHESIS_ID,
        Kind::Riposte | Kind::Dodge { .. } => secondary::MODEL,
    };
    let offset = match (action.kind, ability) {
        (Kind::Normal(stage), secondary::MELEE) => NEXT_NORMAL
            .get(stage)
            .filter(|&&(_, end)| now.saturating_sub(action.start_us) < end)
            .map_or(NORMAL_ANY_SKILL[stage], |&(open, _)| open),
        (Kind::Normal(stage), "GA_Female046_Skill" | "GA_Female046_UltraSkill") => {
            NORMAL_ANY_SKILL[stage]
        }
        (Kind::Normal(stage), "jump") => NORMAL_JUMP[stage],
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
        ) => 333_716,
        (
            Kind::Dodge {
                critical: true,
                back: true,
            },
            "GA_Female046_Skill",
        ) => 333_252,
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
        ) => 383_099,
        (
            Kind::Dodge {
                critical: false,
                back: true,
            },
            "GA_Female046_UltraSkill",
        ) => 382_701,
        (
            Kind::Dodge {
                critical: true,
                back: false,
            },
            "GA_Female046_UltraSkill",
        ) => 1_002_075,
        (
            Kind::Dodge {
                critical: true,
                back: true,
            },
            "GA_Female046_UltraSkill",
        ) => 1_001_267,
        _ => return None,
    };
    action
        .start_us
        .checked_add(offset)
        .map(|time| (time, model))
}

fn cancel_unissued(queue: &mut EventQueue, action: Option<Action>, owner: usize, now: u64) {
    let Some(action) = action else {
        return;
    };
    let packet = match action.kind {
        Kind::Normal(1) => "GE_Player_Female046_Melee2_Damage",
        Kind::Riposte => secondary::RIPOSTE,
        _ => return,
    };
    // Both are direct requests from a future montage notify. An already due
    // contact retains its scheduled causal order, even in a caller replay.
    queue.retain_raw(|time, event| {
        time <= now
            || !matches!(&event.data, GameEventData::HitDelivery {
                command_index, actor_index, damage_effect_id, ..
            } if *command_index == action.command && *actor_index == owner && damage_effect_id == packet)
    });
}

pub(super) fn replace_cast(ctx: &mut CastContext<'_>) -> Result<(), String> {
    if ctx.request.uses_source_timing() && ctx.actor_index == ctx.active_actor_index {
        let previous = ctx.actor.character.zero_mut()?.action;
        cancel_unissued(ctx.queue, previous, ctx.actor_index, ctx.time_us);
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
    if !ctx.request.uses_source_timing() {
        return Ok(());
    }
    let now = ctx.state.current_time_us;
    let actor = &mut ctx.state.actors[owner];
    let state = actor.character.zero_mut()?;
    let previous = state.action.take();
    if input == PlayerInput::Jump {
        cancel_unissued(ctx.queue, previous, owner, now);
    }
    state.normal_stage = 0;
    state.normal_started_us = None;
    if input == PlayerInput::Dash {
        state.action = Some(Action {
            kind: Kind::Dodge {
                back: ctx.request.dash_directions.get(&command) == Some(&GameDashDirection::Back),
                critical: matches!(
                    ctx.request.actions.get(command),
                    Some(GameActionCommand::PlayerInput {
                        critical_success: true,
                        ..
                    })
                ),
            },
            start_us: now,
            command,
        });
    }
    Ok(())
}
