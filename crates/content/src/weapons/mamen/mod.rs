mod config;
pub(crate) use config::{validate_config, validate_fons};
pub(crate) mod projection;
use crate::runtime_api::{DamageContext, HitModifiers};
use crate::simulation::metadata::{DamageElement, PacketMetadata};
use crate::simulation::{ExactFraction, GearProcConfig};
use ntesim_core::formula::Ratio;

pub(crate) const WEAPON_ID: &str = "weapon:fork_mamen";

pub(crate) fn damage_bonus(
    ctx: &DamageContext<'_>,
    packet: &PacketMetadata,
    mut modifiers: HitModifiers,
) -> Result<HitModifiers, String> {
    for proc in &ctx.config.gear_procs {
        let GearProcConfig::MamenFons {
            fons,
            cosmos_bonus_per_stack,
            fons_per_stack,
            max_stacks,
        } = proc
        else {
            continue;
        };
        let fons_held = fons.ok_or(
            "Contemplative Cat requires an explicit weapon fons value when its passive is reached",
        )?;
        if packet.element == Some(DamageElement::Cosmos) {
            modifiers = modifiers.add_damage(cosmos_bonus(
                fons_held,
                *fons_per_stack,
                *max_stacks,
                *cosmos_bonus_per_stack,
            )?)?;
        }
    }
    Ok(modifiers)
}

pub(crate) fn cosmos_bonus(
    fons: u64,
    fons_per_stack: u64,
    max_stacks: u32,
    per_stack: Ratio,
) -> Result<ExactFraction, String> {
    let stacks = fons
        .checked_div(fons_per_stack)
        .ok_or("Contemplative Cat requires a positive fons_per_stack")?
        .min(u64::from(max_stacks));
    ExactFraction::from_ratio(per_stack)?.mul(ExactFraction::new(stacks.into(), 1)?)
}
