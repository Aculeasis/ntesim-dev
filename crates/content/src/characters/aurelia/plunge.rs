use crate::HypothesisId;
use crate::runtime_api::{CastContext, PlungeInputContext};
use crate::simulation::ExactFraction;

pub(crate) const HYPOTHESIS_ID: HypothesisId = HypothesisId::AureliaPlungeV1;
pub(crate) const PACKET: &str = "GE_Player_Mitsuki_AirAttack_Damage";
pub(crate) const CONTACT_US: u64 = 50_169;
pub(crate) const RECOVERY_US: u64 = 215_212;

pub(crate) fn accepted(request: &crate::simulation::GameScenarioRequest) -> bool {
    request
        .model_assumptions
        .get(HYPOTHESIS_ID.as_str())
        .map(String::as_str)
        == Some(HYPOTHESIS_ID.description())
}

pub(crate) fn validate_input(ctx: &PlungeInputContext<'_>) -> Result<(), String> {
    if ctx.metadata.action.ability_id != "GA_Mitsuki_Melee"
        || ctx.metadata.packet.damage_effect_id != PACKET
    {
        return Err("unsupported Aurelia plunge packet".into());
    }
    ctx.timestamp_us
        .checked_add(ctx.input.landing_delay_us)
        .and_then(|time| time.checked_add(RECOVERY_US))
        .ok_or("Aurelia plunge deadline overflow")?;
    Ok(())
}

pub(crate) fn on_cast(ctx: &mut CastContext<'_>) -> Result<bool, String> {
    if !accepted(ctx.request) {
        return Ok(false);
    }
    if ctx
        .packet_metadata
        .is_none_or(|packet| packet.damage_effect_id != PACKET)
    {
        return Ok(false);
    }
    ctx.record_hypothesis(HYPOTHESIS_ID)?;
    let state = ctx.actor.character.aurelia_mut()?;
    state.normal_stage = 0;
    state.normal_started_us = None;
    state.riposte_ready = false;
    if let Some(input) = ctx.request.plunge_inputs.get(&ctx.command_index) {
        let landing = input.landing_delay_us;
        let impact = landing
            .checked_add(CONTACT_US)
            .ok_or("Aurelia plunge impact overflow")?;
        let recovery = landing
            .checked_add(RECOVERY_US)
            .ok_or("Aurelia plunge recovery overflow")?;
        let factor =
            ExactFraction::from_ratio(input.height_bonus)?.add(ExactFraction::new(1, 1)?)?;
        ctx.scale_primary_coefficient(PACKET, factor)?;
        ctx.set_primary_timing(impact, recovery)?;
    }
    ctx.scope_primary_aoe(PACKET)?;
    Ok(true)
}
