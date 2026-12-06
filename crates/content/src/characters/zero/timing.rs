//! Armed 046 player montage notify coordinates from the October Global export.
use crate::simulation::{GameScenarioRequest, state::ActorRuntime};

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
pub(super) const BURST_RECOVERY: u64 = 4_169_685;
pub(super) const NORMAL_RECOVERY: u64 = 800_000;
pub(super) const NORMAL_END_RECOVERY: u64 = 916_762;
const NEXT_NORMAL: [u64; 4] = [282_772, 482_540, 764_884, 750_262];

pub(crate) fn continuation(
    request: &GameScenarioRequest,
    actor: &ActorRuntime,
    ability: &str,
) -> Option<(u64, crate::HypothesisId)> {
    if ability != "GA_Female046_Melee" || !request.uses_source_timing() {
        return None;
    }
    let crate::characters::RuntimeState::Zero(state) = &actor.character else {
        return None;
    };
    let stage = state.normal_stage.checked_sub(1)?;
    let start = state.normal_started_us?;
    (start == actor.last_action_start_us)
        .then(|| start.checked_add(NEXT_NORMAL[stage]))
        .flatten()
        .map(|deadline| (deadline, super::skill::CHAIN_HYPOTHESIS_ID))
}
