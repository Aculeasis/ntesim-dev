use super::parameters::PARAMETERS;
use crate::runtime_api::DamageContext;
use crate::simulation::ExactFraction;

pub(crate) fn general_modifiers(
    config: &crate::simulation::GameActorConfig,
    owned_status_counts: &std::collections::BTreeMap<String, usize>,
    mut value: crate::runtime_api::HitModifiers,
) -> Result<crate::runtime_api::HitModifiers, String> {
    // per 1055AwakenEffect.json / DT_KuharaEffectFigure.json Buff_Kuhara_Seed_AtkUp = 0.05
    if config.awakening.has_effect(1) {
        let bound_targets = owned_status_counts
            .get(super::pact::STATUS)
            .copied()
            .unwrap_or(0);
        value = value.add_atk_percent(
            PARAMETERS
                .a1_atk_per_bound_target
                .mul(ExactFraction::new(bound_targets.min(3) as u128, 1)?)?,
        )?;
    }

    Ok(value)
}

pub(crate) fn damage_bonus(
    ctx: &DamageContext<'_>,
    mut dmg_bonus: crate::runtime_api::HitModifiers,
) -> Result<crate::runtime_api::HitModifiers, String> {
    let actor_config = ctx.config;

    if actor_config.character_id != "character:1055" {
        return Ok(dmg_bonus);
    }

    dmg_bonus = general_modifiers(ctx.config, ctx.owned_status_counts, dmg_bonus)?;

    // per 1055AwakenEffect.json / DT_KuharaEffectFigure.json Kuhara_DmgUp_L5 = 0.08
    if actor_config.awakening.has_effect(5)
        && ctx.buffs.instances().iter().any(|buff| {
            buff.id == super::pact::STATUS && buff.recipient.matches_target_index(ctx.target_index)
        })
    {
        dmg_bonus = dmg_bonus.add_damage(PARAMETERS.a5_pact_damage_bonus)?;
    }

    Ok(dmg_bonus)
}
