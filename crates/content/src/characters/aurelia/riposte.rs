use crate::HypothesisId;
use crate::runtime_api::{CastContext, DirectPacketEnergyPolicy, NormalActionOverride};
use crate::simulation::{metadata::InputActionRole, state::ActorRuntime};

pub(crate) const HYPOTHESIS_ID: HypothesisId = HypothesisId::AureliaRiposteV1;
pub(crate) const PACKET: &str = "GE_Player_Mitsuki_PerfectEvadeAtk_Damage";
// Atk's Melee.1 notify requests PlayerMitsukiQTE, with a 50 ms actor trigger delay.
const HIT_US: u64 = 406_143;
const HIT_PAUSE_US: u64 = 297_000;
const RECOVERY_US: u64 = 1_313_207 + HIT_PAUSE_US;
// Atk's Melee3 JumpSection, projected at 60 fps with its explicit trigger delay.
const NORMAL_OPEN_US: u64 = 832_515 + HIT_PAUSE_US;
const NORMAL_CLOSE_US: u64 = 1_266_551 + HIT_PAUSE_US;

pub(crate) fn accepted(request: &crate::simulation::GameScenarioRequest) -> bool {
    request
        .model_assumptions
        .get(HYPOTHESIS_ID.as_str())
        .map(String::as_str)
        == Some(HYPOTHESIS_ID.description())
}

pub(crate) fn replacement(actor: &ActorRuntime) -> Option<NormalActionOverride> {
    matches!(&actor.character, super::super::RuntimeState::Aurelia(state) if state.riposte_ready)
        .then_some(NormalActionOverride {
            packet: PACKET,
            role: Some(InputActionRole::CriticalRiposte),
            model: HYPOTHESIS_ID,
            timing: Some((RECOVERY_US, HIT_US)),
        })
}

pub(crate) fn validate(actor: &ActorRuntime, ability: &str, packet: &str) -> Result<(), String> {
    if packet == PACKET && (ability != "GA_Mitsuki_Melee" || replacement(actor).is_none()) {
        return Err(
            "Aurelia Critical Riposte requires one paid successful Critical Dodge opportunity"
                .into(),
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
    let normal_window = if ctx.request.uses_source_timing() {
        Some(super::timing::at(ctx, NORMAL_OPEN_US)?..super::timing::at(ctx, NORMAL_CLOSE_US)?)
    } else {
        None
    };
    let state = ctx.actor.character.aurelia_mut()?;
    state.riposte_ready = false;
    state.riposte_normal_window = normal_window;
    state.normal_stage = 0;
    state.normal_started_us = None;
    ctx.scope_primary_aoe(PACKET)?;
    Ok(true)
}

pub(crate) fn direct_packet_energy(
    ability: &str,
    packet: &str,
) -> Option<DirectPacketEnergyPolicy> {
    (ability == "GA_Mitsuki_Melee" && packet == PACKET).then_some(DirectPacketEnergyPolicy {
        trigger: crate::runtime_api::PacketEnergyTrigger::AppliedHpLoss,
        hypothesis_id: HYPOTHESIS_ID,
        event_kind: "aurelia_riposte_energy_grant",
    })
}
