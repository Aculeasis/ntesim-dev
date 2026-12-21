//! Zero's paid Critical Dodge response and authored plunge landing.
use crate::runtime_api::{
    ActorHitContext, CastContext, DirectPacketEnergyPolicy, NormalActionOverride,
    PlungeInputContext,
};
use crate::simulation::{
    ExactFraction, GameActionCommand, GameAdmissionReason, GameScenarioRequest, PlayerInput,
    metadata::InputActionRole, rejection::AdmissionFailure, state::ActorRuntime,
};

use super::profile::{self, FEMALE, MALE};
pub(crate) const RIPOSTE: &str = MALE.riposte;
pub(crate) const FEMALE_RIPOSTE: &str = FEMALE.riposte;
pub(crate) const PLUNGE: &str = MALE.plunge;
pub(super) const MELEE: &str = "GA_Female046_Melee";

// Rate-one coordinates shared by the armed montages.
const RIPOSTE_RECOVERY_US: u64 = 1_026_147;
const PLUNGE_IMPACT_US: u64 = 66_275;
// AttackDilationTime × (1 − AttackDilationRate), once per connected cast.
pub(super) const RIPOSTE_HITSTOP_US: u64 = 297_000;
const PLUNGE_HITSTOP_US: u64 = 59_400;

fn is_riposte(packet: &str) -> bool {
    packet == RIPOSTE || packet == FEMALE_RIPOSTE
}

fn is_plunge(packet: &str) -> bool {
    packet == PLUNGE || packet == FEMALE.plunge
}

pub(crate) fn replacement(actor: &ActorRuntime) -> Option<NormalActionOverride> {
    let profile = profile::runtime(actor);
    matches!(&actor.character, super::super::RuntimeState::Zero(state) if state.riposte_ready)
        .then_some(NormalActionOverride {
            packet: profile.riposte,
            role: Some(InputActionRole::CriticalRiposte),
            timing: Some((RIPOSTE_RECOVERY_US, profile.riposte_impact)),
        })
}

pub(crate) fn on_input(actor: &mut ActorRuntime, input: PlayerInput) -> Result<(), String> {
    let state = actor.character.zero_mut()?;
    state.riposte_ready = false;
    state.airborne = input == PlayerInput::Jump;
    Ok(())
}

pub(crate) fn jump_recovery(actor: &ActorRuntime, ability: &str) -> Option<u64> {
    (ability == "jump"
        && matches!(&actor.character, super::super::RuntimeState::Zero(state) if !state.airborne))
    .then_some(actor.locked_until_us)
}

pub(crate) fn validate_packet(
    actor: &ActorRuntime,
    ability: &str,
    packet: &str,
) -> Result<(), String> {
    match packet {
        p if is_riposte(p) && (ability != MELEE || replacement(actor).is_none()) => {
            Err("Zero Critical Riposte requires a paid successful Critical Dodge".into())
        }
        p if is_plunge(p) && ability != MELEE => {
            Err("Zero plunge requires its Normal-family action".into())
        }
        _ => Ok(()),
    }
}

pub(crate) fn plunge_admission_failure(
    request: &GameScenarioRequest,
    command_index: usize,
    actor: &ActorRuntime,
) -> Option<AdmissionFailure> {
    if !matches!(request.actions.get(command_index), Some(GameActionCommand::InvokeAbility { damage_effect_id, .. }) if is_plunge(damage_effect_id))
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
    if ctx.metadata.action.ability_id != MELEE || !is_plunge(&ctx.metadata.packet.damage_effect_id)
    {
        return Err("Zero plunge requires its native Normal-family landing packet".into());
    }
    let profile = if ctx.metadata.packet.damage_effect_id == PLUNGE {
        &MALE
    } else {
        &FEMALE
    };
    ctx.validate_recovery(
        profile.plunge_recovery + PLUNGE_HITSTOP_US,
        "Zero plunge recovery deadline overflow",
    )
}

pub(crate) fn on_cast(ctx: &mut CastContext<'_>) -> Result<bool, String> {
    let profile = profile::build(ctx.config);
    let packet = ctx
        .packet_metadata
        .map(|packet| packet.damage_effect_id.as_str());
    let (packet, impact, recovery) = match packet {
        Some(p) if p == profile.riposte => {
            (profile.riposte, profile.riposte_impact, RIPOSTE_RECOVERY_US)
        }
        Some(p) if p == profile.plunge => {
            let input = ctx
                .request
                .plunge_inputs
                .get(&ctx.command_index)
                .ok_or("Zero plunge requires declared airtime and height")?;
            let landing = input.landing_delay_us;
            let factor =
                ExactFraction::from_ratio(input.height_bonus)?.add(ExactFraction::new(1, 1)?)?;
            ctx.scale_primary_coefficient(profile.plunge, factor)?;
            let impact = landing
                .checked_add(PLUNGE_IMPACT_US)
                .ok_or("Zero plunge impact overflow")?;
            let recovery = landing
                .checked_add(profile.plunge_recovery)
                .ok_or("Zero plunge recovery overflow")?;
            (profile.plunge, impact, recovery)
        }
        _ => {
            let state = ctx.actor.character.zero_mut()?;
            state.riposte_ready = false;
            state.airborne = false;
            return Ok(false);
        }
    };
    ctx.actor.character.reset_normal_chain();
    ctx.set_primary_timing(impact, recovery)?;
    super::timing::track_cast(
        ctx,
        is_riposte(packet).then_some(super::timing::Kind::Riposte),
    )?;
    ctx.scope_primary_capped_aoe_group(packet, super::TARGET_CAP)?;
    Ok(true)
}

pub(crate) fn on_hit(ctx: &mut ActorHitContext<'_>) -> Result<(), String> {
    let pause = match ctx.damage_effect_id {
        p if is_riposte(p) => RIPOSTE_HITSTOP_US,
        p if is_plunge(p) => PLUNGE_HITSTOP_US,
        _ => return Ok(()),
    };
    if ctx.applied_hp_loss == 0 || ctx.actor_index != ctx.active_actor_index {
        return Ok(());
    }
    let state = ctx.actor.character.zero_mut()?;
    if ctx.request.uses_source_timing()
        && is_riposte(ctx.damage_effect_id)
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
    (ability == MELEE && (is_riposte(packet) || is_plunge(packet))).then_some(
        DirectPacketEnergyPolicy {
            trigger: crate::runtime_api::PacketEnergyTrigger::AppliedHpLoss,
            event_kind: "zero_secondary_packet_energy_grant",
        },
    )
}
