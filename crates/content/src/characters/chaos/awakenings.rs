use super::parameters::PARAMETERS;
use crate::runtime_api::{DamageContext, DamageSourceContext};
use crate::simulation::ExactFraction;

pub(crate) fn damage_bonus(
    ctx: &DamageContext<'_>,
    mut dmg_bonus: crate::runtime_api::HitModifiers,
) -> Result<crate::runtime_api::HitModifiers, String> {
    let actor_config = ctx.config;

    if actor_config.character_id != "character:1071" {
        return Ok(dmg_bonus);
    }
    dmg_bonus = super::remora::damage_bonus(ctx, dmg_bonus)?;

    let has_warrant = ctx.has_status("chaos.warrant");

    // per DT_ChaosEffectFigure.json Chaos_HuntMarkDamageUp = 0.20
    if has_warrant {
        let cached = match &ctx.actor.character {
            crate::characters::RuntimeState::Chaos(state) => state.warrant_bonus,
            _ => None,
        };
        let bonus = match cached {
            Some(bonus) => bonus,
            None => super::parameters::warrant_bonus(actor_config)?,
        };
        dmg_bonus = dmg_bonus.add_damage(bonus)?;
    }

    // per 1071AwakenEffect.json / DT_ChaosEffectFigure.json Chaos_Star5DamageUp = 0.20
    if actor_config.awakening.has_effect(5)
        && has_warrant
        && ctx.owned_status_counts.get("chaos.warrant") == Some(&1)
    {
        dmg_bonus = dmg_bonus.add_damage(PARAMETERS.a5_single_target_damage_bonus)?;
    }

    Ok(dmg_bonus)
}

/// per 1071AwakenEffect.json / DT_ChaosEffectFigure.json Chaos_Star2DefIgnore = 0.20.
pub(crate) fn defense_ignore(ctx: &DamageSourceContext<'_>) -> Result<ExactFraction, String> {
    if ctx.config.character_id != "character:1071" {
        return ExactFraction::new(0, 1);
    }

    if ctx.config.awakening.has_effect(2) && ctx.has_status("chaos.warrant") {
        Ok(PARAMETERS.a2_defense_ignore)
    } else {
        ExactFraction::new(0, 1)
    }
}

pub(crate) fn observe_effects(
    ctx: &mut crate::runtime_api::inspection::EffectInspection<'_>,
) -> Result<(), String> {
    if !ctx
        .state
        .buffs
        .instances()
        .iter()
        .any(|buff| buff.owner_actor == ctx.slot && buff.id == "chaos.warrant")
    {
        return Ok(());
    }
    let single =
        crate::simulation::state::owned_status_ids(&ctx.state.buffs, &ctx.state.targets, ctx.slot)
            .filter(|&id| id == "chaos.warrant")
            .count()
            == 1;
    let a5 = ctx.config.awakening.has_effect(5) && single;
    let mut damage = super::parameters::warrant_bonus(ctx.config)?;
    if a5 {
        damage = damage.add(PARAMETERS.a5_single_target_damage_bonus)?;
    }
    let ignore = if ctx.config.awakening.has_effect(2) {
        PARAMETERS.a2_defense_ignore
    } else {
        ExactFraction::new(0, 1)?
    };
    for buff in ctx.state.buffs.instances() {
        if buff.owner_actor == ctx.slot && buff.id == "chaos.warrant" {
            ctx.supplement(
                buff,
                &[("damage_bonus", damage), ("defense_ignore", ignore)],
                Some(if a5 {
                    crate::simulation::GameEffectCondition::WarrantSingle
                } else {
                    crate::simulation::GameEffectCondition::WarrantOwner
                }),
            )?;
        }
    }
    Ok(())
}
