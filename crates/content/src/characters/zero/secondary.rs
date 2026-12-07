//! Zero's paid Critical Dodge response and authored plunge landing.
use crate::runtime_api::{
    ActorHitContext, CastContext, DirectPacketEnergyPolicy, NormalActionOverride,
    PlungeInputContext,
};
use crate::simulation::{
    ExactFraction, GameActionCommand, GameAdmissionReason, GameScenarioRequest, PlayerInput,
    metadata::InputActionRole, rejection::AdmissionFailure, state::ActorRuntime,
};

pub(crate) const MODEL: crate::HypothesisId = crate::HypothesisId::ZeroSecondaryActionsV1;
pub(crate) const RIPOSTE: &str = "GE_Player_Female046_PerfectEvadeAttack_Damage";
pub(crate) const PLUNGE: &str = "GE_Player_Female046_AirAttack_Damage";
pub(super) const MELEE: &str = "GA_Female046_Melee";

// Rate-one gameplay contact and AnySkill coordinates from the 046 montages.
const RIPOSTE_IMPACT_US: u64 = 217_569;
const RIPOSTE_RECOVERY_US: u64 = 1_026_147;
const PLUNGE_IMPACT_US: u64 = 66_275;
const PLUNGE_RECOVERY_US: u64 = 216_592;
// AttackDilationTime × (1 − AttackDilationRate), once per connected cast.
const RIPOSTE_HITSTOP_US: u64 = 297_000;
const PLUNGE_HITSTOP_US: u64 = 59_400;

pub(crate) fn replacement(actor: &ActorRuntime) -> Option<NormalActionOverride> {
    matches!(&actor.character, super::super::RuntimeState::Zero(state) if state.riposte_ready)
        .then_some(NormalActionOverride {
            packet: RIPOSTE,
            role: Some(InputActionRole::CriticalRiposte),
            model: MODEL,
            timing: Some((RIPOSTE_RECOVERY_US, RIPOSTE_IMPACT_US)),
        })
}

pub(crate) fn on_input(actor: &mut ActorRuntime, input: PlayerInput) -> Result<(), String> {
    let state = actor.character.zero_mut()?;
    state.riposte_ready = false;
    state.airborne = input == PlayerInput::Jump;
    Ok(())
}

pub(crate) fn jump_recovery(
    actor: &ActorRuntime,
    ability: &str,
) -> Option<(u64, crate::HypothesisId)> {
    (ability == "jump"
        && matches!(&actor.character, super::super::RuntimeState::Zero(state) if !state.airborne))
    .then_some((actor.locked_until_us, MODEL))
}

pub(crate) fn validate_packet(
    actor: &ActorRuntime,
    ability: &str,
    packet: &str,
) -> Result<(), String> {
    match packet {
        RIPOSTE if ability != MELEE || replacement(actor).is_none() => {
            Err("Zero Critical Riposte requires a paid successful Critical Dodge".into())
        }
        PLUNGE if ability != MELEE => Err("Zero plunge requires its Normal-family action".into()),
        _ => Ok(()),
    }
}

pub(crate) fn plunge_admission_failure(
    request: &GameScenarioRequest,
    command_index: usize,
    actor: &ActorRuntime,
) -> Option<AdmissionFailure> {
    if !matches!(request.actions.get(command_index), Some(GameActionCommand::InvokeAbility { damage_effect_id, .. }) if damage_effect_id == PLUNGE)
    {
        return None;
    }
    let message = if !request.plunge_inputs.contains_key(&command_index) {
        "Zero plunge requires declared airtime and height"
    } else if !matches!(&actor.character, super::super::RuntimeState::Zero(state) if state.airborne)
    {
        "Zero plunge requires a newly admitted Jump"
    } else {
        return None;
    };
    Some(AdmissionFailure {
        reason: GameAdmissionReason::Other {
            message: message.into(),
        },
        message: message.into(),
    })
}

pub(crate) fn validate_plunge(ctx: &PlungeInputContext<'_>) -> Result<(), String> {
    if ctx.metadata.action.ability_id != MELEE || ctx.metadata.packet.damage_effect_id != PLUNGE {
        return Err("Zero plunge requires its native Normal-family landing packet".into());
    }
    ctx.timestamp_us
        .checked_add(ctx.input.landing_delay_us)
        .and_then(|time| time.checked_add(PLUNGE_RECOVERY_US + PLUNGE_HITSTOP_US))
        .ok_or("Zero plunge recovery deadline overflow")?;
    Ok(())
}

pub(crate) fn on_cast(ctx: &mut CastContext<'_>) -> Result<bool, String> {
    let packet = ctx
        .packet_metadata
        .map(|packet| packet.damage_effect_id.as_str());
    let (packet, impact, recovery) = match packet {
        Some(RIPOSTE) => (RIPOSTE, RIPOSTE_IMPACT_US, RIPOSTE_RECOVERY_US),
        Some(PLUNGE) => {
            let input = ctx
                .request
                .plunge_inputs
                .get(&ctx.command_index)
                .ok_or("Zero plunge requires declared airtime and height")?;
            let landing = input.landing_delay_us;
            let factor =
                ExactFraction::from_ratio(input.height_bonus)?.add(ExactFraction::new(1, 1)?)?;
            ctx.scale_primary_coefficient(PLUNGE, factor)?;
            let impact = landing
                .checked_add(PLUNGE_IMPACT_US)
                .ok_or("Zero plunge impact overflow")?;
            let recovery = landing
                .checked_add(PLUNGE_RECOVERY_US)
                .ok_or("Zero plunge recovery overflow")?;
            (PLUNGE, impact, recovery)
        }
        _ => {
            let state = ctx.actor.character.zero_mut()?;
            state.riposte_ready = false;
            state.airborne = false;
            return Ok(false);
        }
    };
    ctx.record_hypothesis(MODEL)?;
    ctx.actor.character.reset_normal_chain();
    ctx.set_primary_timing(impact, recovery)?;
    super::timing::track_cast(
        ctx,
        (packet == RIPOSTE).then_some(super::timing::Kind::Riposte),
    )?;
    ctx.scope_primary_aoe(packet)?;
    Ok(true)
}

pub(crate) fn on_hit(ctx: &mut ActorHitContext<'_>) -> Result<(), String> {
    let pause = match ctx.damage_effect_id {
        RIPOSTE => RIPOSTE_HITSTOP_US,
        PLUNGE => PLUNGE_HITSTOP_US,
        _ => return Ok(()),
    };
    if ctx.applied_hp_loss == 0 || ctx.actor_index != ctx.active_actor_index {
        return Ok(());
    }
    let state = ctx.actor.character.zero_mut()?;
    if ctx.request.uses_source_timing()
        && ctx.damage_effect_id == RIPOSTE
        && state
            .action
            .is_none_or(|action| action.command != ctx.command_index)
    {
        return Ok(());
    }
    if state.secondary_pause_command != Some(ctx.command_index) {
        ctx.actor.locked_until_us = ctx
            .actor
            .locked_until_us
            .checked_add(pause)
            .ok_or("Zero secondary attack hitstop deadline overflow")?;
        state.secondary_pause_command = Some(ctx.command_index);
    }
    Ok(())
}

pub(crate) fn energy(ability: &str, packet: &str) -> Option<DirectPacketEnergyPolicy> {
    (ability == MELEE && matches!(packet, RIPOSTE | PLUNGE)).then_some(DirectPacketEnergyPolicy {
        trigger: crate::runtime_api::PacketEnergyTrigger::AppliedHpLoss,
        hypothesis_id: MODEL,
        event_kind: "zero_secondary_packet_energy_grant",
    })
}
