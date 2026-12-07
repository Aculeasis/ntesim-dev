use crate::HypothesisId;
use crate::runtime_api::CastContext;

pub(crate) const MODEL: HypothesisId = HypothesisId::AureliaActionTimingV1;

// Client montage markers at rate one with elapsed hitstop estimates.
pub(super) const NORMAL_CONTACTS: [&[u64]; 4] = [
    &[195_857],
    &[171_300],
    &[151_628, 290_798, 461_245],
    &[289_210, 389_010, 488_810, 588_610],
];
pub(super) const NORMAL_RECOVERY: [u64; 4] = [1_006_006, 599_307, 1_815_171, 820_717];
pub(crate) const SCHEDULED_NORMAL_ADVANCE: u64 = NORMAL_RECOVERY[2];
pub(super) const SKILL_CADENZA: u64 = 828_678;
pub(super) const SKILL_CONTACT: u64 = 834_835;
pub(super) const SKILL_RECOVERY: u64 = 1_128_081;
pub(super) const BURST_CONTACTS: [u64; 6] = [
    2_491_249, 2_747_718, 2_997_487, 3_173_966, 3_338_998, 3_934_946,
];
pub(super) const BURST_RECOVERY: u64 = 4_560_442;
pub(super) const BURST_SWAP: u64 = 4_810_458;
const COOLDOWN: u64 = 15_000_000;
// Confirmed JumpSection / Skill notify plus the pause estimates used above.
const NEXT_NORMAL: [u64; 3] = [524_831, 402_200, 1_018_408];
const NEXT_SKILL: [u64; 4] = [641_012, 599_307, 1_460_255, 820_717];

pub(crate) fn continuation(
    request: &crate::simulation::GameScenarioRequest,
    actor: &crate::simulation::state::ActorRuntime,
    ability: &str,
    now_us: u64,
) -> Option<(u64, HypothesisId)> {
    let crate::characters::RuntimeState::Aurelia(state) = &actor.character else {
        return None;
    };
    if ability == "GA_Mitsuki_Melee"
        && let Some(window) = &state.riposte_normal_window
        && now_us < window.end
    {
        return Some((window.start, super::riposte::HYPOTHESIS_ID));
    }
    if !request.model_assumptions.contains_key(MODEL.as_str()) {
        return None;
    }
    let stage = state.normal_stage.checked_sub(1)?;
    let start = actor.last_action_start_us;
    if state.normal_started_us != start.checked_add(NORMAL_RECOVERY[stage]) {
        return None;
    }
    let offset = match ability {
        "GA_Mitsuki_Melee" => NEXT_NORMAL.get(stage)?,
        "GA_Mitsuki_Skill" => NEXT_SKILL.get(stage)?,
        _ => return None,
    };
    start.checked_add(*offset).map(|deadline| (deadline, MODEL))
}

pub(crate) fn public(kind: &str) -> Option<(u64, u64, u64)> {
    match kind {
        "attack" => Some((NORMAL_RECOVERY[0], 0, NORMAL_CONTACTS[0][0])),
        "skill" => Some((SKILL_RECOVERY, SKILL_CONTACT + COOLDOWN, SKILL_CONTACT)),
        "burst" => Some((BURST_RECOVERY, COOLDOWN, BURST_CONTACTS[0])),
        _ => None,
    }
}

pub(super) fn selected(ctx: &CastContext<'_>) -> bool {
    ctx.request.model_assumptions.contains_key(MODEL.as_str())
}

pub(super) fn at(ctx: &CastContext<'_>, offset: u64) -> Result<u64, String> {
    ctx.time_us
        .checked_add(offset)
        .ok_or_else(|| "Aurelia action time overflow".into())
}
