//! Canonical held Normal and paid Displaced Edge retain the owner montage.
use super::clock::{self, Kind};
use crate::runtime_api::NormalActionOverride;
use crate::simulation::{GameScenarioRequest, state::ActorRuntime};

pub(crate) const PRIMARY: &str = "GE_Player_Daffodill_Branch5_Damage";

pub(crate) fn validate_hold(
    ctx: &crate::runtime_api::HeldAbilityContext<'_>,
) -> Result<(), String> {
    let crate::runtime_api::HeldAbilityContext {
        request: req,
        command,
        input: hold,
        ability_id,
        damage_effect_id,
        ..
    } = *ctx;
    if ability_id != "GA_Daffodill_Melee"
        || damage_effect_id != "GE_Player_Daffodill_Melee1_Damage"
        || hold.moving
        || hold.reserved_stocks.is_some()
        || req.plunge_inputs.contains_key(&command)
    {
        return Err("Daffodil held Normal requires its canonical Normal without moving, reserved stocks or plunge".into());
    }
    Ok(())
}

pub(crate) fn replacement(
    _req: &GameScenarioRequest,
    _actor: &ActorRuntime,
    _now: u64,
) -> Result<Option<NormalActionOverride>, String> {
    Ok(Some(NormalActionOverride {
        packet: PRIMARY,
        role: None,
        timing: Some((1_433_323, 104_054)),
    }))
}
pub(crate) fn recovery(_req: &GameScenarioRequest, actor: &ActorRuntime, now: u64) -> Option<u64> {
    clock::normal_jump_gate(actor, now)
}
/// Observe the same combo gate as actual held-Normal admission.
pub(crate) fn input_window(
    _req: &GameScenarioRequest,
    actor: &ActorRuntime,
    now: u64,
) -> Result<u64, String> {
    Ok(clock::normal_jump_gate(actor, now).unwrap_or(actor.locked_until_us))
}
pub(crate) fn selected(ctx: &crate::runtime_api::CastContext<'_>) -> bool {
    ctx.request.hold_inputs.contains_key(&ctx.command_index)
        && ctx
            .packet_metadata
            .is_some_and(|p| p.damage_effect_id == PRIMARY)
}
pub(super) const HITS: &[clock::profile::Hit] = &[
    (PRIMARY, 104_054),
    ("GE_Player_Daffodill_Branch4_Damage", 400_088),
    ("GE_Player_Daffodill_Branch1_Damage", 400_780),
    ("GE_Player_Daffodill_Branch2_Damage", 784_106),
    ("GE_Player_Daffodill_Branch6_Damage", 833_130),
    ("GE_Player_Daffodill_Branch6_Damage", 892_724),
    ("GE_Player_Daffodill_Branch7_Damage", 935_062),
    ("GE_Player_Daffodill_Branch7_Damage", 1_007_713),
    ("GE_Player_Daffodill_Branch3_Damage", 1_208_015),
];
pub(crate) fn kind(
    ctx: &mut crate::runtime_api::CastContext<'_>,
) -> Result<Option<(Kind, &'static [clock::profile::Hit], u64)>, String> {
    if !selected(ctx) {
        return Ok(None);
    }
    ctx.actor.character.daffodil_mut()?.riposte_ready = false;
    Ok(Some((Kind::Branch, HITS, 0)))
}
