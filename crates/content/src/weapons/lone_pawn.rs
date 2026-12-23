use crate::modifiers::BuffGrantBuilder;
use crate::runtime_api::{CastContext, HitModifiers};
use crate::simulation::metadata::{DamageElement, PacketMetadata};
use crate::simulation::{ExactFraction, GameActorConfig, GameEventPayload, GearProcConfig};
use ntesim_core::combat::DamageKind;
use ntesim_core::execution::CausalPriority;

pub(crate) const WEAPON_ID: &str = "weapon:fork_nitsa";
pub(crate) const BUFF_ID: &str = "lone_pawn.game_changer";

pub(crate) fn damage_bonus(
    config: &GameActorConfig,
    packet: &PacketMetadata,
    modifiers: HitModifiers,
) -> Result<HitModifiers, String> {
    for proc in &config.gear_procs {
        if let GearProcConfig::LonePawn {
            mental_bonus,
            psyche_bonus,
            ..
        } = proc
        {
            let bonus = match (packet.damage_kind, &packet.element) {
                (DamageKind::Mental, _) => mental_bonus,
                (DamageKind::Elemental, Some(DamageElement::Psyche)) => psyche_bonus,
                _ => continue,
            };
            return modifiers.add_damage(ExactFraction::from_ratio(*bonus)?);
        }
    }
    Ok(modifiers)
}

pub(crate) fn on_hit(ctx: &mut CastContext<'_>) -> Result<(), String> {
    if ctx.actor.hp == 0
        || !ctx
            .packet_metadata
            .is_some_and(|p| p.damage_kind == DamageKind::Mental)
    {
        return Ok(());
    }
    for proc in &ctx.config.gear_procs {
        if let GearProcConfig::LonePawn {
            crit_damage_bonus,
            duration_us,
            ..
        } = proc
        {
            let bonus = ExactFraction::from_ratio(*crit_damage_bonus)?;
            let mut grant = BuffGrantBuilder::new(ctx.actor_index, BUFF_ID, WEAPON_ID)
                .duration_us(*duration_us)
                .stat("crit_damage_bonus", bonus)
                .receipt(
                    "lone_pawn_game_changer",
                    GameEventPayload {
                        crit_damage_bonus: Some(bonus),
                        duration_us: Some(*duration_us),
                        ..Default::default()
                    },
                );
            grant.phase = CausalPriority::ProcCallback;
            ctx.enqueue_content(ctx.time_us, grant.phase, grant.into_event())?;
        }
    }
    Ok(())
}
