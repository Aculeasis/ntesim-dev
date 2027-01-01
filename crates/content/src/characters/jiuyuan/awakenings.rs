use super::parameters::PARAMETERS;
use crate::runtime_api::DamageContext;
use crate::simulation::ExactFraction;

pub(crate) fn general_modifiers(
    config: &crate::simulation::GameActorConfig,
    owned_status_count: impl FnOnce(&str) -> usize,
    mut value: crate::runtime_api::HitModifiers,
) -> Result<crate::runtime_api::HitModifiers, String> {
    // per 1055AwakenEffect.json / DT_KuharaEffectFigure.json Buff_Kuhara_Seed_AtkUp = 0.05
    if config.awakening.has_effect(1) {
        let bound_targets = owned_status_count(super::pact::STATUS);
        value = value.add_atk_percent(
            PARAMETERS
                .a1_atk_per_bound_target
                .mul(ExactFraction::new(bound_targets.min(3) as u128, 1)?)?,
        )?;
    }

    Ok(value)
}

fn rose_pact(
    buffs: &ntesim_core::buffs::dispatch::BuffManager,
    target: usize,
) -> Option<&ntesim_core::buffs::dispatch::ActiveBuffInstance> {
    buffs
        .target_instances(target)
        .find(|buff| buff.id == super::pact::STATUS)
}

pub(crate) fn observe_effects(
    ctx: &mut crate::runtime_api::inspection::EffectInspection<'_>,
) -> Result<(), String> {
    let a5 = ctx.config.awakening.has_effect(5);
    // The opening hit can commit the status before its Pact callback at the same time.
    for (index, target) in ctx.state.targets.iter().enumerate() {
        if target.hp_current == 0 || !ctx.state.buffs.may_have_target_index(index) {
            continue;
        }
        let Some(status) = rose_pact(&ctx.state.buffs, index) else {
            continue;
        };
        let deadline = crate::characters::inspection::status_deadline(ctx, index, status)?;
        if let Some(end) = deadline
            && status.owner_actor == ctx.slot
            && deadline != crate::runtime_api::inspection::buff_deadline(status)
        {
            ctx.shorten_status(status, end)?;
        }
        if a5 {
            ctx.against(
                "jiuyuan.a5",
                index,
                crate::simulation::GameTargetReason::RosePact,
                ("damage_bonus", PARAMETERS.a5_pact_damage_bonus),
                deadline,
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

    if actor_config.character_id != "character:1055" {
        return Ok(dmg_bonus);
    }

    dmg_bonus = general_modifiers(
        ctx.config,
        |id| ctx.owned_status_counts.get(id).copied().unwrap_or_default(),
        dmg_bonus,
    )?;

    // per 1055AwakenEffect.json / DT_KuharaEffectFigure.json Kuhara_DmgUp_L5 = 0.08
    if actor_config.awakening.has_effect(5) && rose_pact(ctx.buffs, ctx.target_index).is_some() {
        dmg_bonus = dmg_bonus.add_damage(PARAMETERS.a5_pact_damage_bonus)?;
    }

    Ok(dmg_bonus)
}
