use super::parameters::PARAMETERS;
use crate::runtime_api::ActorHitContext;
use ntesim_core::buffs::dispatch::{
    BuffDefinition, BuffRecipient, BuffStackingScope, DecayPolicy, RefreshPolicy,
};

pub(super) const FLOAT_PACKET: &str = "GE_Player_Sagiri_Skill4_Damage";

pub(super) fn preflight(impact_us: u64) -> Result<(), String> {
    impact_us
        .checked_add(PARAMETERS.control_def_down_us)
        .ok_or("Sakiri control DEF deadline overflow")?;
    Ok(())
}

fn apply_impish_trick_def(ctx: &mut ActorHitContext<'_>) -> Result<(), String> {
    if !super::passive::passive2_unlocked(ctx.config)? {
        return Ok(());
    }
    ctx.buffs
        .apply_buff(
            BuffDefinition {
                id: "sakiri.impish_trick_def".into(),
                source: ctx.config.character_id.clone(),
                recipient: BuffRecipient::SpecificTarget(ctx.target_index.into()),
                stacking_scope: BuffStackingScope::Shared,
                source_lifetime: Default::default(),
                semantic_tags: std::collections::BTreeSet::from([
                    "ntesim.status.defense_down".into()
                ]),
                duration_us: Some(PARAMETERS.control_def_down_us),
                refresh_policy: RefreshPolicy::Reset,
                max_stacks: 1,
                decay_policy: DecayPolicy::AllAtOnce,
                stat_modifiers: std::collections::BTreeMap::from([(
                    "def_percent_reduction".into(),
                    PARAMETERS.control_def_down,
                )]),
            },
            ctx.actor_index,
            ctx.world_time_us,
        )
        .map_err(|e| format!("Sakiri control DEF application failed: {e:?}"))
}

pub(super) fn floating_hit(ctx: &ActorHitContext<'_>) -> bool {
    ctx.ability_id == "GA_Sagiri_Skill"
        && ctx.damage_effect_id == FLOAT_PACKET
        && ctx.target_alive
        && ctx.actor.hp > 0
        && !ctx.request.targets[ctx.target_index].control_immune
}

pub(crate) fn on_hit(ctx: &mut ActorHitContext<'_>) -> Result<(), String> {
    if ctx.ability_id == "GA_Sagiri_Skill" {
        if floating_hit(ctx) {
            apply_impish_trick_def(ctx)?;
        }
        return Ok(());
    }
    if ctx.ability_id != "GA_Sagiri_UltraSkill" {
        return Ok(());
    }
    if !ctx
        .actor
        .character
        .sakiri_mut()?
        .suppression_inputs
        .insert((ctx.command_index, ctx.target_index))
    {
        return Ok(());
    }
    let duration_us = if ctx.config.awakening.has_effect(1) {
        PARAMETERS.a1_suppress_us
    } else {
        PARAMETERS.suppress_us
    };
    if !ctx.apply_control(crate::simulation::GameControlKind::Suppress, duration_us)? {
        return Ok(());
    }
    apply_impish_trick_def(ctx)
}
