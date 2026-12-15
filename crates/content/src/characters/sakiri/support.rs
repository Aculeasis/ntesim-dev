use crate::runtime_api::CastContext;
use crate::runtime_api::SupportEntry;

pub(crate) const ENTRY: SupportEntry = SupportEntry {
    ability_id: "GA_Sagiri_QTE",
    damage_effect_id: "GE_Player_Sagiri_QTE1_Damage",
    hit_delay_us: 100_000,
    recovery_us: 600_000,
    extra_damage_effects: &[],
};
pub(crate) const SOURCE_ENTRY: SupportEntry = SupportEntry {
    hit_delay_us: 1_249_921,
    recovery_us: super::timing::QTE_RECOVERY_US,
    ..ENTRY
};

pub(crate) fn direct_packet_energy(
    ability: &str,
    effect: &str,
) -> Option<crate::runtime_api::DirectPacketEnergyPolicy> {
    (ability == ENTRY.ability_id && effect == ENTRY.damage_effect_id).then_some(
        crate::runtime_api::DirectPacketEnergyPolicy {
            trigger: crate::runtime_api::PacketEnergyTrigger::AppliedHpLoss,
            event_kind: "sakiri_support_packet_energy_grant",
        },
    )
}

pub(crate) fn on_cast(ctx: &mut CastContext<'_>) -> Result<(), String> {
    if ctx
        .packet_metadata
        .map(|packet| packet.damage_effect_id.as_str())
        != Some(ENTRY.damage_effect_id)
    {
        return Err("Sakiri Support requires QTE1 as its admitted primary packet".into());
    }
    super::timing::qte(ctx)?;
    ctx.scope_primary_capped_aoe_group(ENTRY.damage_effect_id, super::MAX_TARGETS)?;
    Ok(())
}
