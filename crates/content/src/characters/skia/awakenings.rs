use super::parameters::PARAMETERS;
use crate::runtime_api::DamageContext;

fn mark_bonus(count: usize) -> crate::simulation::ExactFraction {
    if count == 1 {
        PARAMETERS.a3_single_mark_damage_bonus
    } else {
        PARAMETERS.a3_multiple_mark_damage_bonus
    }
}

pub(crate) fn observe_effects(
    ctx: &mut crate::runtime_api::inspection::EffectInspection<'_>,
) -> Result<(), String> {
    if !ctx.config.awakening.has_effect(3) {
        return Ok(());
    }
    let state = ctx.state;
    let count = crate::simulation::state::owned_status_ids(&state.buffs, &state.targets, ctx.slot)
        .filter(|&id| id == super::skill::FANG_LOCK)
        .count();
    if count == 0 {
        return Ok(());
    }
    for (index, target) in state.targets.iter().enumerate() {
        if target.hp_current > 0
            && let Some(mark) = state.buffs.target_instances(index).find(|buff| {
                buff.owner_actor == ctx.slot
                    && buff.source == ctx.config.character_id
                    && buff.id == super::skill::FANG_LOCK
            })
        {
            ctx.against(
                "skia.a3",
                index,
                crate::simulation::GameTargetReason::FangThrust {
                    marked: count,
                    single_damage_bonus: mark_bonus(1),
                },
                ("damage_bonus", mark_bonus(count)),
                crate::runtime_api::inspection::buff_deadline(mark),
                None,
            )?;
        }
    }
    Ok(())
}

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
        let count = ctx
            .owned_status_counts
            .get(super::skill::FANG_LOCK)
            .copied()
            .unwrap_or_default();
        dmg_bonus = dmg_bonus.add_damage(mark_bonus(count))?;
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
