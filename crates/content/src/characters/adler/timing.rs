//! Rate-one contact and recovery markers from Adler's client montages.
use crate::runtime_api::CastContext;
use crate::{
    HypothesisId,
    simulation::{GameActionCommand, GameScenarioRequest},
};
use ntesim_core::kernel::timing::ClockDomain;

pub(crate) const MODEL: HypothesisId = HypothesisId::AdlerActionTimingV1;
pub(super) const AIM: &str = "GE_Player_Adler_Aim_Damage";
pub(super) const NORMAL_RECOVERY: [u64; 5] = [1_080_578, 867_303, 1_384_166, 1_397_777, 1_002_205];
pub(crate) const SCHEDULED_NORMAL_ADVANCE: u64 = NORMAL_RECOVERY[3];
pub(super) const NORMAL_CONTACTS: [&[u64]; 5] = [
    &[157_023],
    &[92_509],
    &[
        117_474, 191_021, 264_569, 338_117, 411_664, 485_212, 558_760,
    ],
    &[236_220, 481_731, 734_005],
    &[599_557],
];
pub(super) const MELEE_TARGET_CAP: usize = 12;
pub(super) const SKILL_TARGET_CAP: usize = 20;
pub(super) const SKILL_COOLDOWN_MARKER: u64 = 49_439;
pub(super) const SKILL_COOLDOWN: u64 = 16_000_000;
pub(super) const SKILL_KARMA: u64 = 66_641;
pub(super) const SKILL_FIRST_CONTACT: u64 = 84_078;
pub(super) const SKILL_SECOND_CONTACT: u64 = 333_907;
pub(super) const SKILL_BLESSING: u64 = 574_703;
pub(super) const SKILL_ARRIVAL: u64 = 683_512;
pub(super) const SKILL_RECOVERY: u64 = 851_610;
const SKILL_SWAP: u64 = 108_602;
pub(super) const BURST_LAUNCH: u64 = 2_185_103;
pub(super) const BURST_REBOUND: u64 = 2_343_074;
pub(super) const BURST_SWAP: u64 = 3_034_063;
pub(super) const BURST_RECOVERY: u64 = 3_082_138;
const NEXT_NORMAL: [u64; 4] = [298_851, 217_282, 750_448, 915_867];

pub(crate) fn skill_swap_deadline(actor: &crate::simulation::state::ActorRuntime) -> Option<u64> {
    actor
        .locked_until_us
        .checked_sub(SKILL_RECOVERY.saturating_sub(SKILL_SWAP))
}

pub(crate) fn continuation(
    request: &GameScenarioRequest,
    actor: &crate::simulation::state::ActorRuntime,
    ability: &str,
) -> Option<(u64, HypothesisId)> {
    if !selected(request) {
        return None;
    }
    if ability == "switch_actor" {
        let ClockDomain::Action { context, .. } = actor.action_clock? else {
            return None;
        };
        let command = request
            .actions
            .get(usize::try_from(context.generation).ok()?)?;
        return (matches!(command, GameActionCommand::InvokeAbility { ability_id, .. }
            if ability_id == "GA_Adler_UltraSkill")
            && actor.last_action_start_us < actor.switch_action_locked_until_us)
            .then_some((actor.switch_action_locked_until_us, MODEL));
    }
    if ability != "GA_Adler_Melee" || !request.uses_source_timing() || actor.aiming {
        return None;
    }
    let crate::characters::RuntimeState::Adler(state) = &actor.character else {
        return None;
    };
    let start = state.normal_started_us?;
    let offset = NEXT_NORMAL.get(state.normal_stage.checked_sub(1)?)?;
    (actor.last_action_start_us == start && !state.riposte_ready)
        .then(|| start.checked_add(*offset))
        .flatten()
        .map(|deadline| (deadline, MODEL))
}

pub(crate) fn public_timing(kind: &str) -> Option<(u64, u64, u64)> {
    match kind {
        "attack" => Some((NORMAL_RECOVERY[0], 0, NORMAL_CONTACTS[0][0])),
        "skill" => Some((SKILL_RECOVERY, 0, SKILL_ARRIVAL)),
        "burst" => Some((BURST_RECOVERY, 20_000_000, BURST_LAUNCH)),
        _ => None,
    }
}

pub(super) fn selected(request: &GameScenarioRequest) -> bool {
    request.model_assumptions.contains_key(MODEL.as_str())
}

pub(super) fn arrival(ctx: &CastContext<'_>, offset: u64) -> Result<u64, String> {
    ctx.time_us
        .checked_add(offset)
        .ok_or("Adler action time overflow".into())
}
