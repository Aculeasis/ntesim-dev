use crate::runtime_api::{CastContext, DirectPacketEnergyPolicy};

pub(crate) const PACKET: &str = "GE_Player_Oneiroi_AirAttack_Damage";
pub(super) const HIT: u64 = 117_335;
pub(super) const JUMP: u64 = 133_479;
pub(super) const ANY: u64 = 249_879;
pub(super) const MOVE: u64 = 581_056;

pub(crate) fn is_plunge_packet(packet: &str) -> bool {
    packet == PACKET
}

pub(crate) fn on_cast(ctx: &mut CastContext<'_>) -> Result<(), String> {
    ctx.scope_primary_capped_aoe_group(PACKET, 12).map(|_| ())
}

pub(crate) fn validate_plunge(
    ctx: &crate::runtime_api::PlungeInputContext<'_>,
) -> Result<(), String> {
    ctx.validate_landing(PACKET, "Iroi")?;
    ctx.validate_recovery(MOVE, "Iroi plunge recovery overflow")
}

pub(crate) fn direct_packet_energy(
    ability: &str,
    packet: &str,
) -> Option<DirectPacketEnergyPolicy> {
    (ability == "GA_Oneiroi_Melee" && packet == PACKET).then_some(DirectPacketEnergyPolicy {
        trigger: crate::runtime_api::PacketEnergyTrigger::AppliedHpLoss,
        event_kind: "iroi_plunge_energy_grant",
    })
}
