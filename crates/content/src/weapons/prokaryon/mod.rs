mod config;
pub(crate) use config::validate_config;
pub(crate) mod projection;
use crate::runtime_api::{CastContext, HitModifiers};
use crate::simulation::metadata::PacketMetadata;
use crate::simulation::{ExactFraction, GameActorConfig, GearProcConfig};

pub(crate) fn on_cast(_ctx: &mut CastContext<'_>) -> Result<(), String> {
    Ok(())
}

pub(crate) fn damage_bonus(
    config: &GameActorConfig,
    packet: &PacketMetadata,
    mut modifiers: HitModifiers,
) -> Result<HitModifiers, String> {
    for proc in &config.gear_procs {
        let GearProcConfig::ProkaryonDamage { damage_bonus } = proc else {
            continue;
        };
        if super::basic_attack_bonus_packet("Prokaryon", packet)? {
            modifiers = modifiers.add_damage(ExactFraction::from_ratio(*damage_bonus)?)?;
        }
    }
    Ok(modifiers)
}
