use crate::runtime_api::CallbackContext;
use crate::simulation::{GameActionCommand, GameScenarioRequest, PlayerInput, state::ActorRuntime};

use super::skill::{CHAIN_HYPOTHESIS_ID, State};

struct NormalTiming {
    combo: Option<(u64, u64)>,
    any_skill_us: u64,
}

// Coordinates in the default grounded sections of Skia_Melee_001..005.
// The combo opens at BP_JumpSection's marker plus nFrame at 60 fps.
const NORMAL_TIMING: [NormalTiming; 5] = [
    NormalTiming {
        combo: Some((299_696, 1_023_111)),
        any_skill_us: 1_017_045,
    },
    NormalTiming {
        combo: Some((665_497, 1_276_853)),
        any_skill_us: 1_266_681,
    },
    NormalTiming {
        combo: Some((846_395, 1_335_521)),
        any_skill_us: 1_333_000,
    },
    NormalTiming {
        combo: Some((867_857, 1_504_608)),
        any_skill_us: 1_499_692,
    },
    NormalTiming {
        combo: None,
        any_skill_us: 998_486,
    },
];

fn last_normal(state: &State) -> &NormalTiming {
    let stage = (state.normal_stage + NORMAL_TIMING.len() - 1) % NORMAL_TIMING.len();
    &NORMAL_TIMING[stage]
}

pub(super) fn set_normal_recovery(
    actor: &mut ActorRuntime,
    stage: usize,
    start: u64,
) -> Result<(), String> {
    let fallback = actor.locked_until_us;
    actor.character.skia_mut()?.normal_unbound_input_deadline_us = Some(fallback);
    actor.locked_until_us = start
        .checked_add(NORMAL_TIMING[stage].any_skill_us)
        .ok_or("Skia Normal recovery overflow")?;
    Ok(())
}

pub(crate) fn next_normal(state: &State, now: u64) -> usize {
    if let Some(start) = state.normal_started_us
        && state.normal_unbound_input_deadline_us.is_some()
        && let Some((_, end)) = last_normal(state).combo
        && now.saturating_sub(start) >= end
    {
        return 0;
    }
    crate::characters::normal::after_gap(state.normal_stage, state.normal_started_us, now)
}

pub(crate) fn recovery(
    request: &GameScenarioRequest,
    actor: &ActorRuntime,
    ability: &str,
    now: u64,
) -> Option<(u64, crate::HypothesisId)> {
    let crate::characters::RuntimeState::Skia(state) = &actor.character else {
        return None;
    };
    if ability == "GA_Skia_Skill"
        && super::entry_state::accepted(request)
        && let Some(start) = state.ordinary_dash_started_us
        && start == actor.last_action_start_us
    {
        return Some((start, super::entry_state::HYPOTHESIS_ID));
    }
    let start = state.normal_started_us?;
    let fallback = state.normal_unbound_input_deadline_us?;
    if start != actor.last_action_start_us {
        return None;
    }
    let normal = last_normal(state);
    let accepted = match ability {
        "GA_Skia_Melee" => normal
            .combo
            .filter(|&(_, end)| now.saturating_sub(start) < end)
            .map_or(normal.any_skill_us, |(open, _)| open),
        "GA_Skia_Skill" | "GA_Skia_UltraSkill" => normal.any_skill_us,
        // These inputs have no independent gate established for these sections.
        "switch_actor" | "dash" => return Some((fallback, CHAIN_HYPOTHESIS_ID)),
        _ => return None,
    };
    start
        .checked_add(accepted)
        .map(|time| (time, CHAIN_HYPOTHESIS_ID))
}

pub(crate) fn committed_dash(
    ctx: &mut CallbackContext<'_>,
    actor_index: usize,
    command_index: usize,
) -> Result<(), String> {
    if !ctx.request.uses_source_timing() {
        return Ok(());
    }
    let now = ctx.state.current_time_us;
    let actor = &mut ctx.state.actors[actor_index];
    let ordinary = !super::entry_state::is_sneaking(actor, now)
        && matches!(
            ctx.request.actions.get(command_index),
            Some(GameActionCommand::PlayerInput {
                input: PlayerInput::Dash,
                critical_success: false,
                ..
            })
        );
    let state = actor.character.skia_mut()?;
    state.normal_stage = 0;
    state.normal_started_us = None;
    state.normal_unbound_input_deadline_us = None;
    // Both ordinary Evade sections grant BreakSkill_Skill at frame zero.
    state.ordinary_dash_started_us = ordinary.then_some(now);
    Ok(())
}
