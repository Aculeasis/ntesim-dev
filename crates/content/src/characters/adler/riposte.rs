use crate::HypothesisId;
use crate::runtime_api::{
    ActorHitContext, CastContext, DirectPacketEnergyPolicy, NormalActionOverride,
};
use crate::simulation::{metadata::InputActionRole, state::ActorRuntime};
use ntesim_core::kernel::timing::ClockDomain;

pub(crate) const HYPOTHESIS_ID: HypothesisId = HypothesisId::AdlerRiposteV1;
pub(crate) const PACKET: &str = "GE_Player_Adler_PerfectEvadeAttack_Damage";
const CONTACT_US: u64 = 349_299;
const RECOVERY_US: u64 = 1_054_915;
const CONNECTED_DELAY_US: u64 = 297_000; // Lost progress during 0.3 seconds at 1% speed.

pub(crate) fn accepted(request: &crate::simulation::GameScenarioRequest) -> bool {
    request
        .model_assumptions
        .get(HYPOTHESIS_ID.as_str())
        .map(String::as_str)
        == Some(HYPOTHESIS_ID.description())
}

pub(crate) fn replacement(actor: &ActorRuntime) -> Option<NormalActionOverride> {
    matches!(&actor.character, super::super::RuntimeState::Adler(state) if state.riposte_ready)
        .then_some(NormalActionOverride {
            packet: PACKET,
            role: Some(InputActionRole::CriticalRiposte),
            model: HYPOTHESIS_ID,
            timing: Some((RECOVERY_US + 300_000, CONTACT_US)),
        })
}

pub(crate) fn validate(actor: &ActorRuntime, ability: &str, packet: &str) -> Result<(), String> {
    if packet == PACKET && (ability != "GA_Adler_Melee" || replacement(actor).is_none()) {
        return Err(
            "Adler Critical Riposte requires one paid successful Critical Dodge opportunity".into(),
        );
    }
    Ok(())
}

pub(crate) fn on_cast(ctx: &mut CastContext<'_>) -> Result<bool, String> {
    if ctx
        .packet_metadata
        .is_none_or(|packet| packet.damage_effect_id != PACKET)
    {
        return Ok(false);
    }
    ctx.record_hypothesis(HYPOTHESIS_ID)?;
    let state = ctx.actor.character.adler_mut()?;
    state.riposte_ready = false;
    state.normal_stage = 0;
    state.normal_started_us = None;
    if super::timing::selected(ctx.request) {
        state.riposte_pause_pending = Some(ctx.command_index);
        ctx.record_hypothesis(super::timing::MODEL)?;
        ctx.set_primary_timing(CONTACT_US, RECOVERY_US)?;
    }
    ctx.scope_primary_aoe(PACKET)?;
    Ok(true)
}

pub(super) fn on_hit(ctx: &mut ActorHitContext<'_>) -> Result<(), String> {
    if ctx.actor_index != ctx.active_actor_index
        || !matches!(ctx.actor.action_clock, Some(ClockDomain::Action { context, .. })
            if context.generation == ctx.command_index as u64)
    {
        return Ok(());
    }
    let state = ctx.actor.character.adler_mut()?;
    if state.riposte_pause_pending == Some(ctx.command_index) {
        state.riposte_pause_pending = None;
        ctx.actor.locked_until_us = ctx
            .actor
            .locked_until_us
            .checked_add(CONNECTED_DELAY_US)
            .ok_or("Adler Riposte recovery overflow")?;
    }
    Ok(())
}

pub(crate) fn direct_packet_energy(
    ability: &str,
    packet: &str,
) -> Option<DirectPacketEnergyPolicy> {
    (ability == "GA_Adler_Melee" && packet == PACKET).then_some(DirectPacketEnergyPolicy {
        trigger: crate::runtime_api::PacketEnergyTrigger::AppliedHpLoss,
        hypothesis_id: HYPOTHESIS_ID,
        event_kind: "adler_riposte_energy_grant",
    })
}
