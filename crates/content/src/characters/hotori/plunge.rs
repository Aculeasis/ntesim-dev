use crate::runtime_api::{CastContext, NormalActionOverride, PlungeInputContext};
use crate::simulation::{ExactFraction, GamePlungeInput, state::ActorRuntime};

pub(crate) const MODEL: crate::HypothesisId = crate::HypothesisId::HotoriPlungeV1;
pub(crate) const NORMAL: &str = "GE_Player_Jin_AirAttack_Damage";
pub(crate) const TIME_STOP: &str = "GE_Player_Jin_UltraAirAttack_Damage";
const LANDING_HIT_US: u64 = 32_851;
const NORMAL_RECOVERY_US: u64 = 340_649;
const TIME_STOP_RECOVERY_US: u64 = 343_912;
const NORMAL_JUMP_US: u64 = 149_206 + 59_400;

pub(crate) fn is_packet(packet: &str) -> bool {
    matches!(packet, NORMAL | TIME_STOP)
}

pub(crate) fn validate(ctx: &PlungeInputContext<'_>) -> Result<(), String> {
    if ctx.metadata.action.ability_id != "GA_Jin_Melee"
        || ctx.metadata.packet.damage_effect_id != NORMAL
    {
        return Err("Hotori plunge requires the normal airborne input descriptor".into());
    }
    ctx.timestamp_us
        .checked_add(ctx.input.landing_delay_us)
        .and_then(|time| time.checked_add(TIME_STOP_RECOVERY_US))
        .ok_or("Hotori plunge deadline overflow")?;
    Ok(())
}

pub(crate) fn replacement(
    actor: &ActorRuntime,
    input: GamePlungeInput,
    now: u64,
) -> Result<NormalActionOverride, String> {
    let active = actor
        .timepiece()
        .is_some_and(|timepiece| timepiece.mode_active(now));
    let (packet, recovery) = if active {
        (TIME_STOP, TIME_STOP_RECOVERY_US)
    } else {
        (NORMAL, NORMAL_RECOVERY_US)
    };
    let after_landing = |offset| {
        input
            .landing_delay_us
            .checked_add(offset)
            .ok_or("Hotori plunge timing overflow")
    };
    Ok(NormalActionOverride {
        packet,
        role: None,
        model: MODEL,
        timing: Some((after_landing(recovery)?, after_landing(LANDING_HIT_US)?)),
    })
}

pub(crate) fn cast(ctx: &mut CastContext<'_>, packet: &str) -> Result<(), String> {
    let input = ctx
        .request
        .plunge_inputs
        .get(&ctx.command_index)
        .copied()
        .ok_or("Hotori plunge requires airtime and height_bonus%")?;
    ctx.record_hypothesis(MODEL)?;
    if ctx.targets.len() > 1 {
        ctx.record_hypothesis(super::skill::ALL_IN_RANGE_HYPOTHESIS_ID)?;
    }
    ctx.scale_primary_coefficient(
        packet,
        ExactFraction::new(1, 1)?.add(ExactFraction::from_ratio(input.height_bonus)?)?,
    )?;
    ctx.scope_primary_aoe(packet)?;
    let jump_us = input
        .landing_delay_us
        .checked_add(if packet == TIME_STOP {
            TIME_STOP_RECOVERY_US
        } else {
            NORMAL_JUMP_US
        })
        .ok_or("Hotori plunge Jump gate overflow")?;
    super::timing::set_jump_gate(ctx, jump_us, MODEL)?;
    let state = ctx.actor.character.hotori_mut()?;
    state.normal_stage = 0;
    state.normal_started_us = None;
    state.timepiece.katana_next_input_us = None;
    Ok(())
}
