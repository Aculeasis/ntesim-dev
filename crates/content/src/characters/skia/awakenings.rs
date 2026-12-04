use super::parameters::PARAMETERS;
use crate::runtime_api::DamageContext;

pub(crate) fn damage_bonus(
    ctx: &DamageContext<'_>,
    mut dmg_bonus: crate::runtime_api::HitModifiers,
) -> Result<crate::runtime_api::HitModifiers, String> {
    let actor_config = ctx.config;

    if actor_config.character_id != "character:1008" {
        return Ok(dmg_bonus);
    }

    // per 1008AwakenEffect.json / DT_SkiaEffectFigure.json Skia_Leve3DamageUpGeneralBase1/2 = 0.04
    if actor_config.awakening.has_effect(3) && ctx.has_status(super::skill::FANG_LOCK) {
        dmg_bonus = dmg_bonus.add_damage(
            if ctx.owned_status_counts.get(super::skill::FANG_LOCK) == Some(&1) {
                PARAMETERS.a3_single_mark_damage_bonus
            } else {
                PARAMETERS.a3_multiple_mark_damage_bonus
            },
        )?;
    }

    if ctx.damage_effect_id == super::skill::GNAW_PACKET {
        if actor_config.awakening.has_effect(6) {
            dmg_bonus = dmg_bonus.add_ratio(PARAMETERS.a6_gnaw_ratio_add)?;
        }
        if matches!(&ctx.actor.character, crate::characters::RuntimeState::Skia(state)
            if ctx.world_time_us < state.pack_until_us)
        {
            dmg_bonus = dmg_bonus.add_damage(PARAMETERS.pack_fang_bonus)?;
            if super::skill::passive_unlocked(actor_config, 4)? {
                dmg_bonus = dmg_bonus.add_damage(PARAMETERS.apprehension_bonus)?;
            }
        }
    }

    Ok(dmg_bonus)
}
