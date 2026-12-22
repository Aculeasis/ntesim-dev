use crate::runtime_api::CastContext;

pub(crate) fn on_cast(ctx: &mut CastContext<'_>) -> Result<(), String> {
    let actor_config = ctx.config;
    let ability_id = ctx.ability_id;

    if actor_config.character_id != "character:1073" {
        return Ok(());
    }
    super::secondary::prepare(ctx)?;
    if super::barren::on_cast(ctx)? {
        return Ok(());
    }
    if super::secondary::on_cast(ctx)? {
        return Ok(());
    }

    if ability_id == "GA_Chiichan073_Skill" {
        return super::pressed::on_cast(ctx);
    }
    super::pressed::reset(ctx.actor)?;
    if ability_id == "GA_Chiichan073_Melee" {
        return super::clock::on_cast(ctx);
    }
    super::clock::stop(ctx.actor, ctx.queue, ctx.time_us)?;
    let state = ctx.actor.character.chiz_mut()?;
    state.normal_stage = 0;
    state.normal_started_us = None;

    // per DT_ChiichanEffectFigure.json UltraSkill_Dur_Show = 7.0
    if ability_id == "GA_Chiichan073_UltraSkill" {
        return super::market::on_cast(ctx);
    }

    Ok(())
}

pub(crate) fn on_hit(ctx: &mut crate::runtime_api::ActorHitContext<'_>) -> Result<(), String> {
    super::pressed::on_hit(ctx)?;
    super::clock::on_hit(ctx)?;
    if ctx.applied_hp_loss > 0 {
        super::resource::grant_normal(
            ctx.config,
            ctx.actor,
            ctx.damage_effect_id,
            ctx.command_index,
        )?;
        super::finance::after_hit(ctx)?;
    }
    Ok(())
}

pub(crate) fn before_hit(
    ctx: &mut crate::runtime_api::HitContext<'_>,
) -> Result<Option<ntesim_core::buffs::dispatch::BuffPreview>, String> {
    if !ctx.config.awakening.has_resonance_6() {
        return Ok(None);
    }
    ctx.preview_status(
        "chiz.homecoming",
        super::parameters::PARAMETERS.homecoming_duration_us,
        [(
            "ECharacterElementType::CHARACTER_ELEMENT_TYPE_COSMOS",
            super::parameters::PARAMETERS.homecoming_resistance_reduction,
        )],
        ntesim_core::buffs::dispatch::RefreshPolicy::Disallow,
    )
}
