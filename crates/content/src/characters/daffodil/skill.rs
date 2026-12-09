use crate::runtime_api::CastContext;
use crate::simulation::GameActionCommand;

pub(crate) fn is_direct_packet(ability: &str, packet: &str) -> bool {
    ability == "GA_Daffodill_Melee"
        && matches!(
            packet,
            "GE_Player_Daffodill_Branch1_Damage"
                | "GE_Player_Daffodill_Branch2_Damage"
                | "GE_Player_Daffodill_Branch3_Damage"
                | "GE_Player_Daffodill_Branch4_Damage"
                | "GE_Player_Daffodill_Branch5_Damage"
                | "GE_Player_Daffodill_Branch6_Damage"
                | "GE_Player_Daffodill_Branch7_Damage"
                | "GE_Player_Daffodill_EntryAttack1_Damage"
                | "GE_Player_Daffodill_EntryAttack2_Damage"
                | "GE_Player_Daffodill_EntryAttack4_Damage"
        )
}

pub(crate) fn on_cast(ctx: &mut CastContext<'_>) -> Result<(), String> {
    // A held Normal or an engine-selected entry runs its montage even on replay.
    if matches!(
        ctx.request.actions.get(ctx.command_index),
        Some(GameActionCommand::InvokeAbility { ability_id, damage_effect_id, .. })
            if is_direct_packet(ability_id, damage_effect_id)
    ) {
        return Ok(());
    }
    super::clock::cast(ctx)
}
