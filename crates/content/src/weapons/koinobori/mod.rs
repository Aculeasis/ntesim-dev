mod config;
pub(crate) use config::validate_config;
pub(crate) mod projection;
use crate::runtime_api::{CastContext, DamageContext, HitModifiers};

pub(crate) fn on_cast(_ctx: &mut CastContext<'_>) -> Result<(), String> {
    Ok(())
}

pub(crate) fn hit_modifiers(
    ctx: &DamageContext<'_>,
    modifiers: HitModifiers,
) -> Result<HitModifiers, String> {
    modifiers.add_def_percent(crate::gear::source_stats::def_percent(
        ctx.config,
        ctx.team_has_three_elements,
    )?)
}
