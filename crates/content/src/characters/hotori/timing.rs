use crate::{HypothesisId, runtime_api::CastContext, simulation::state::ActorRuntime};
use serde::{Deserialize, Serialize};

pub const MAX_TIME_VALUE: u64 = 120;
pub const REGEN_PER_SEC: u64 = 6;
pub const CONSUME_PER_SEC: u64 = 10;
pub const SKILL_COST: u64 = 60;
pub const ULTRA_SKILL_COST: u64 = 120;
pub const COPY_EXTRA_COOLDOWN_US: u64 = 35_000_000;

#[derive(Clone, Debug)]
pub(crate) struct JumpGate {
    start_us: u64,
    opens_us: u64,
    model: HypothesisId,
}

pub(super) fn set_jump_gate(
    ctx: &mut CastContext<'_>,
    offset_us: u64,
    model: HypothesisId,
) -> Result<(), String> {
    let opens_us = ctx
        .time_us
        .checked_add(offset_us)
        .ok_or("Hotori Jump gate overflow")?;
    ctx.actor.character.hotori_mut()?.jump_gate = Some(JumpGate {
        start_us: ctx.time_us,
        opens_us,
        model,
    });
    Ok(())
}

pub(crate) fn jump_gate(actor: &ActorRuntime, ability_id: &str) -> Option<(u64, HypothesisId)> {
    if ability_id != "jump" {
        return None;
    }
    if actor.single_support_start_us == Some(actor.last_action_start_us) {
        // Jin_QTE opens Jump and AnySkill at the same montage coordinate.
        return Some((actor.locked_until_us, super::SUPPORT.entry.dispatch_model));
    }
    let crate::characters::RuntimeState::Hotori(state) = &actor.character else {
        return None;
    };
    let gate = state.jump_gate.as_ref()?;
    (gate.start_us == actor.last_action_start_us).then_some((gate.opens_us, gate.model))
}

pub(crate) fn clear_followups(actor: &mut ActorRuntime) -> Result<(), String> {
    let state = actor.character.hotori_mut()?;
    state.normal_stage = 0;
    state.normal_started_us = None;
    state.jump_gate = None;
    state.timepiece.katana_next_input_us = None;
    actor.single_support_start_us = None;
    Ok(())
}

#[derive(Clone, Debug, PartialEq, Eq, Deserialize, Serialize)]
pub struct TimeModel {
    pub max_time_value: u64,
    pub regen_per_sec: u64,
    pub consume_per_sec: u64,
    pub skill_cost: u64,
    pub ultra_skill_cost: u64,
}

impl Default for TimeModel {
    fn default() -> Self {
        Self {
            max_time_value: MAX_TIME_VALUE,
            regen_per_sec: REGEN_PER_SEC,
            consume_per_sec: CONSUME_PER_SEC,
            skill_cost: SKILL_COST,
            ultra_skill_cost: ULTRA_SKILL_COST,
        }
    }
}

impl TimeModel {
    /// Native bytecode distinguishes the real player from a clone/copy.
    pub fn additional_skill_cooldown_us(is_real_player: Option<bool>) -> Result<u64, &'static str> {
        match is_real_player {
            Some(true) => Ok(0),
            Some(false) => Ok(COPY_EXTRA_COOLDOWN_US),
            None => Err("unsupported blueprint: is_real_player identity missing"),
        }
    }
}
