use super::profile;
use crate::runtime_api::CastContext;
const SOURCE_CONTACTS: [u64; 2] = [633_333, 883_333];
const SOURCE_RECOVERY: u64 = 1_033_333;
pub(super) const SWITCH_US: u64 = 950_000;

pub(crate) fn direct_packet_energy(
    ability: &str,
    effect: &str,
) -> Option<crate::runtime_api::DirectPacketEnergyPolicy> {
    (ability == "GA_Female046_QTE"
        && [&profile::MALE, &profile::FEMALE]
            .iter()
            .any(|entry| entry.owns(ability, effect)))
    .then_some(crate::runtime_api::DirectPacketEnergyPolicy {
        trigger: crate::runtime_api::PacketEnergyTrigger::AppliedHpLoss,
        event_kind: "zero_support_packet_energy_grant",
    })
}

pub(crate) fn on_cast(ctx: &mut CastContext<'_>) -> Result<(), String> {
    let entry = &profile::build(ctx.config).support;
    if ctx
        .packet_metadata
        .map(|packet| packet.damage_effect_id.as_str())
        != Some(entry.damage_effect_id)
    {
        return Err("Zero Support requires QTE1 as its admitted primary packet".into());
    }
    let follow_up_delay = if ctx.request.uses_source_timing() {
        ctx.set_primary_timing(SOURCE_CONTACTS[0], SOURCE_RECOVERY)?;
        SOURCE_CONTACTS[1] - SOURCE_CONTACTS[0]
    } else {
        250_000
    };
    ctx.scope_primary_capped_aoe_group(entry.damage_effect_id, super::TARGET_CAP)?;
    let follow_up_time = ctx
        .hit_time_us
        .checked_add(follow_up_delay)
        .ok_or("Zero Support follow-up deadline overflow")?;
    ctx.schedule_native_capped_aoe_packet(
        entry.extra_damage_effects[0],
        follow_up_time,
        super::TARGET_CAP,
    )?;
    Ok(())
}
