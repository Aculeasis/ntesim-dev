use crate::runtime_api::CastContext;

pub(crate) fn is_direct_packet(ability: &str, packet: &str) -> bool {
    ability == "GA_Hathor_Melee" && matches!(packet, super::branch::PACKET | super::air::PACKET)
}

pub(crate) fn on_cast(ctx: &mut CastContext<'_>) -> Result<(), String> {
    if !ctx.request.uses_source_timing()
        && ctx
            .packet_metadata
            .is_some_and(|p| is_direct_packet(ctx.ability_id, &p.damage_effect_id))
        && !ctx.request.plunge_inputs.contains_key(&ctx.command_index)
        && !ctx.request.branch_inputs.contains_key(&ctx.command_index)
    {
        return Ok(());
    }
    super::clock::cast(ctx)
}
