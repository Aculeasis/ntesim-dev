use crate::HypothesisId;
use crate::runtime_api::{CastContext, DirectPacketEnergyPolicy};

pub(crate) const HYPOTHESIS_ID: HypothesisId = HypothesisId::AdlerPlungeV1;
pub(crate) const PACKET: &str = "GE_Player_Adler_AirAttack_Damage";
const LANDING_CONTACT_US: u64 = 50_169;
const LANDING_RECOVERY_US: u64 = 195_412;

pub(crate) fn public_action() -> crate::build::PublicAction {
    crate::build::PublicAction {
        command: crate::simulation::GameActionCommand::InvokeAbility {
            timestamp_us: 0,
            actor_index: 0,
            ability_id: "GA_Adler_Melee".into(),
            damage_effect_id: PACKET.into(),
            array_index: 0,
            atk_rate: crate::formula::Ratio::one(),
            scaling_stat: Default::default(),
            energy_cost: 0,
            recovery_us: LANDING_RECOVERY_US,
            cooldown_us: 0,
            hit_delay_us: LANDING_CONTACT_US,
        },
        advance_us: LANDING_RECOVERY_US,
        model_assumptions: [(HYPOTHESIS_ID.into(), HYPOTHESIS_ID.description().into())].into(),
    }
}

pub(crate) fn validate_input(
    ctx: &crate::runtime_api::PlungeInputContext<'_>,
) -> Result<(), String> {
    if ctx.metadata.action.ability_id != "GA_Adler_Melee"
        || ctx.metadata.packet.damage_effect_id != PACKET
    {
        return Err("no supported Adler plunge binding".into());
    }
    ctx.timestamp_us
        .checked_add(ctx.input.landing_delay_us)
        .and_then(|time| time.checked_add(LANDING_RECOVERY_US))
        .ok_or("Adler plunge deadline overflow")?;
    Ok(())
}

pub(crate) fn is_plunge_packet(packet: &str) -> bool {
    packet == PACKET
}

pub(crate) fn on_cast(ctx: &mut CastContext<'_>) -> Result<(), String> {
    ctx.record_hypothesis(HYPOTHESIS_ID)?;
    if let Some(input) = ctx.request.plunge_inputs.get(&ctx.command_index) {
        use crate::simulation::ExactFraction;
        let landing = input.landing_delay_us;
        let factor =
            ExactFraction::from_ratio(input.height_bonus)?.add(ExactFraction::new(1, 1)?)?;
        ctx.scale_primary_coefficient(PACKET, factor)?;
        let impact = landing
            .checked_add(LANDING_CONTACT_US)
            .ok_or("Adler plunge impact overflow")?;
        let recovery = landing
            .checked_add(LANDING_RECOVERY_US)
            .ok_or("Adler plunge recovery overflow")?;
        ctx.set_primary_timing(impact, recovery)?;
    }
    ctx.scope_primary_aoe(PACKET)
}

pub(crate) fn direct_packet_energy(
    ability: &str,
    packet: &str,
) -> Option<DirectPacketEnergyPolicy> {
    ((ability == "GA_Adler_Melee" || ability == "GA_Adler_AirAttack") && packet == PACKET)
        .then_some(DirectPacketEnergyPolicy {
            trigger: crate::runtime_api::PacketEnergyTrigger::AppliedHpLoss,
            hypothesis_id: HYPOTHESIS_ID,
            event_kind: "adler_plunge_energy_grant",
        })
}
