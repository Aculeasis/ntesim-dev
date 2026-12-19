pub(crate) mod arc;
pub(crate) const PARAMETERS: &[(&str, bool)] = &[
    ("buff_PoliceRat_AtkUp", true),
    ("buff_PoliceRat_Up", true),
    ("buff_PoliceRat_SkillDamage", true),
    ("buff_Rat_CD", false),
];
use crate::runtime_api::{DamageContext, HitModifiers};
use crate::simulation::metadata::PacketMetadata;
use crate::simulation::{ExactFraction, GearProcConfig};
pub(crate) use arc::State;

pub(crate) fn damage_bonus(
    ctx: &DamageContext<'_>,
    _packet: &PacketMetadata,
    mut modifiers: HitModifiers,
) -> Result<HitModifiers, String> {
    for proc in &ctx.config.gear_procs {
        let GearProcConfig::PoliceRatBoss {
            boss_damage_bonus, ..
        } = proc
        else {
            continue;
        };
        if ctx.target.is_boss {
            modifiers = modifiers.add_damage(ExactFraction::from_ratio(*boss_damage_bonus)?)?;
        }
    }
    Ok(modifiers)
}
