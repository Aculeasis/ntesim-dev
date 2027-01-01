use super::parameters::PARAMETERS;
use crate::runtime_api::{DamageContext, DamageSourceContext};
use crate::simulation::ExactFraction;

pub(crate) fn damage_bonus(
    ctx: &DamageContext<'_>,
    mut dmg_bonus: crate::runtime_api::HitModifiers,
) -> Result<crate::runtime_api::HitModifiers, String> {
    let actor_config = ctx.config;

    if actor_config.character_id != "character:1004" {
        return Ok(dmg_bonus);
    }

    let unsupported = match ctx.damage_effect_id {
        super::dot::BLOOD_DAMAGE_PACKET | super::dot::A1_BLOOD_DAMAGE_PACKET
            if actor_config.awakening.has_effect(5) =>
        {
            Some("unsupported reached Lacrimosa A5 Nightmare MaxHP reduction and healing")
        }
        "GE_Player_Lacrimosa_Melee5_Damage" | "GE_Player_Lacrimosa_B_Melee8_Damage"
            if actor_config.awakening.has_effect(3) =>
        {
            Some("unsupported reached Lacrimosa A3 Nightmare settlement")
        }
        _ => None,
    };
    // Diagnose before hit settlement so a halted run retains a replayable prefix.
    if let Some(message) = unsupported
        && ctx.target.hp_current > 0
        && super::dot::attached_dot_stacks(ctx.actor, ctx.target_index, ctx.time_us) > 0
    {
        return Err(message.into());
    }

    // Nightmare stack coefficient in the coefficient-addition zone
    // (k = k_native + sum(delta_k)): the tick carries the native per-stack
    // ratio and the live stack count adds ratio * clamp(count - 1, 0, 20).
    if matches!(
        ctx.damage_effect_id,
        super::dot::BLOOD_DAMAGE_PACKET | super::dot::A1_BLOOD_DAMAGE_PACKET
    ) && let crate::characters::RuntimeState::Lacrimosa(state) = &ctx.actor.character
    {
        let add = super::dot::stack_ratio_add(&state.nightmare, ctx.target_index, ctx.time_us)?;
        if !add.is_zero() {
            dmg_bonus = dmg_bonus.add_ratio(add)?;
        }
    }

    Ok(dmg_bonus)
}

/// Resonance earned by owning six awakenings, independent of selected effects.
pub(crate) fn defense_ignore(ctx: &DamageSourceContext<'_>) -> Result<ExactFraction, String> {
    Ok(passive_defense_ignore(ctx.config))
}

pub(crate) fn passive_defense_ignore(config: &crate::simulation::GameActorConfig) -> ExactFraction {
    if config.awakening.has_resonance_6() {
        PARAMETERS.resonance_defense_ignore
    } else {
        ExactFraction::default()
    }
}
