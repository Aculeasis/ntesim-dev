use crate::runtime_api::CastContext;
use crate::runtime_api::SupportEntry;

pub(crate) const HYPOTHESIS_ID: crate::HypothesisId = crate::HypothesisId::ZeroSupportPacketsV1;
const FOLLOW_UP: &str = "GE_Player_Female046_QTE2_Damage";
const SOURCE_CONTACTS: [u64; 2] = [633_333, 883_333];
const SOURCE_RECOVERY: u64 = 1_033_333;
pub(super) const SWITCH_US: u64 = 950_000;

/// Explicit packet model. Source casts retime the same admitted packets.
pub(crate) const ENTRY: SupportEntry = SupportEntry {
    ability_id: "GA_Female046_QTE",
    damage_effect_id: "GE_Player_Female046_QTE1_Damage",
    hit_delay_us: 100_000,
    recovery_us: 600_000,
    dispatch_model: HYPOTHESIS_ID,
    packet_model: Some(HYPOTHESIS_ID),
    extra_damage_effects: &[FOLLOW_UP],
};

pub(crate) fn direct_packet_energy(
    ability: &str,
    effect: &str,
) -> Option<crate::runtime_api::DirectPacketEnergyPolicy> {
    (ability == ENTRY.ability_id && (effect == ENTRY.damage_effect_id || effect == FOLLOW_UP))
        .then_some(crate::runtime_api::DirectPacketEnergyPolicy {
            trigger: crate::runtime_api::PacketEnergyTrigger::AppliedHpLoss,
            hypothesis_id: HYPOTHESIS_ID,
            event_kind: "zero_support_packet_energy_grant",
        })
}

pub(crate) fn on_cast(ctx: &mut CastContext<'_>) -> Result<(), String> {
    if ctx
        .packet_metadata
        .map(|packet| packet.damage_effect_id.as_str())
        != Some(ENTRY.damage_effect_id)
    {
        return Err("Zero Support requires QTE1 as its admitted primary packet".into());
    }
    ctx.record_hypothesis(HYPOTHESIS_ID)?;
    let follow_up_delay = if ctx.request.uses_source_timing() {
        ctx.set_primary_timing(SOURCE_CONTACTS[0], SOURCE_RECOVERY)?;
        SOURCE_CONTACTS[1] - SOURCE_CONTACTS[0]
    } else {
        250_000
    };
    ctx.scope_primary_aoe(ENTRY.damage_effect_id)?;
    let follow_up_time = ctx
        .hit_time_us
        .checked_add(follow_up_delay)
        .ok_or("Zero Support follow-up deadline overflow")?;
    ctx.schedule_native_aoe_packet(FOLLOW_UP, follow_up_time)
}
