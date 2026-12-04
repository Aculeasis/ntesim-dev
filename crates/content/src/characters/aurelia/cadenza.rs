use super::parameters::PARAMETERS;
use crate::HypothesisId;
use crate::runtime_api::{CallbackContext, CastContext};
use crate::simulation::{ExactFraction, state::TimedBuffDeclaration};
use ntesim_core::buffs::dispatch::{BuffRecipient, BuffStackingScope};
use std::collections::BTreeMap;

pub(crate) const A2_HYPOTHESIS_ID: HypothesisId = HypothesisId::AureliaA2CadenzaV1;
pub(crate) const R6_HYPOTHESIS_ID: HypothesisId = HypothesisId::AureliaR6PsycheV1;
const R6_BUFF: &str = "aurelia.res6_psyche_damage";

fn psyche_modifier() -> BTreeMap<String, ExactFraction> {
    BTreeMap::from([(
        "damage_bonus:ECharacterElementType::CHARACTER_ELEMENT_TYPE_PSYCHE".into(),
        PARAMETERS.resonance_psyche_damage_bonus,
    )])
}

pub(super) fn skill_deadline(now_us: u64) -> Result<u64, String> {
    now_us
        .checked_add(PARAMETERS.cadenza_duration_us)
        .ok_or_else(|| "Aurelia Cadenza deadline overflow".into())
}

pub(crate) fn handle_a2_trigger(ctx: &mut CastContext<'_>) -> Result<(), String> {
    if !ctx.config.awakening.has_effect(2) {
        return Ok(());
    }
    if !ctx
        .request
        .model_assumptions
        .contains_key(A2_HYPOTHESIS_ID.as_str())
    {
        return Ok(());
    }
    ctx.record_hypothesis(A2_HYPOTHESIS_ID)?;

    let now_us = ctx.time_us;
    let aurelia = ctx.actor.character.aurelia_mut()?;
    let previous_until = aurelia.cadenza_until_us;

    let remaining = previous_until.saturating_sub(now_us);
    let duration = remaining
        .saturating_add(PARAMETERS.a2_extension_us)
        .min(PARAMETERS.cadenza_duration_us);
    let updated_until = now_us
        .checked_add(duration)
        .ok_or("Aurelia Cadenza extension overflow")?;

    aurelia.cadenza_until_us = updated_until;

    if updated_until > previous_until {
        trigger_r6_if_eligible(ctx)?;
    }

    Ok(())
}

pub(crate) fn trigger_r6_if_eligible(ctx: &mut CastContext<'_>) -> Result<(), String> {
    if ctx.config.awakening.has_resonance_6() {
        if ctx
            .request
            .model_assumptions
            .contains_key(R6_HYPOTHESIS_ID.as_str())
        {
            ctx.record_hypothesis(R6_HYPOTHESIS_ID)?;
        }
        ctx.refresh_buff(
            R6_BUFF,
            BuffRecipient::TeamAll,
            PARAMETERS.resonance_duration_us,
            psyche_modifier(),
        )?;
    }
    Ok(())
}

pub(crate) fn apply_skill_marker(
    ctx: &mut CallbackContext<'_>,
    actor_index: usize,
) -> Result<(), String> {
    let actor = &mut ctx.state.actors[actor_index];
    if actor.hp == 0 || ctx.state.active_actor_index != actor_index {
        return Ok(());
    }
    actor.character.aurelia_mut()?.cadenza_until_us = skill_deadline(ctx.state.current_time_us)?;
    let config = &ctx.request.actors[actor_index];
    if config.awakening.has_resonance_6() {
        crate::runtime_api::record_hypothesis_id(
            ctx.request,
            &mut ctx.state.execution_model_assumptions,
            R6_HYPOTHESIS_ID,
        )?;
        crate::simulation::state::apply_timed_buff(
            &mut ctx.state.buffs,
            TimedBuffDeclaration::reset(
                R6_BUFF,
                &config.character_id,
                BuffRecipient::TeamAll,
                PARAMETERS.resonance_duration_us,
                BuffStackingScope::PerSource,
                psyche_modifier(),
            ),
            actor_index,
            ctx.state.mode_clock.relative_us(),
        )?;
    }
    Ok(())
}
