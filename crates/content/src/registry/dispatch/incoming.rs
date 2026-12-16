use super::*;
pub(crate) use crate::characters::iroi::regression::body_present;

pub(crate) fn settle_incoming_hp(
    mut ctx: crate::runtime_api::IncomingHpContext<'_>,
    vitals: &mut ntesim_core::state::VitalState,
) -> Result<crate::runtime_api::IncomingHpSettlement, String> {
    if ctx.residual >= ctx.hp_before
        && let Some(kit) = lookup_kit(&ctx.request.actors[ctx.actor_index].character_id)
        && kit.intercept_fatal_hit(&mut ctx, vitals)?
    {
        return Ok(crate::runtime_api::IncomingHpSettlement {
            actual_hp_loss: ctx.hp_before.saturating_sub(1),
            overflow: 0,
            defeated: false,
        });
    }
    let (actual_hp_loss, overflow, defeated) = vitals
        .settle_hp_damage(ctx.residual)
        .map_err(|error| format!("incoming HP settlement failed: {error:?}"))?;
    Ok(crate::runtime_api::IncomingHpSettlement {
        actual_hp_loss,
        overflow,
        defeated,
    })
}

pub(crate) fn incoming_damage_plan(
    ctx: &mut crate::runtime_api::CallbackContext<'_>,
    actor: usize,
    damage: u64,
) -> Result<crate::runtime_api::IncomingDamagePlan, String> {
    crate::characters::fadia::incoming::plan(ctx, actor, damage)
}

/// Regression keeps party membership after the last actual body falls.
pub(crate) fn party_defeated(state: &GameSimulatorState) -> bool {
    let mut has_proxy = false;
    for (index, actor) in state.actors.iter().enumerate() {
        if !body_present(state, index) {
            has_proxy = true;
        } else if actor.hp > 0 {
            return false;
        }
    }
    has_proxy
}

pub(crate) fn finishing_damage(
    ctx: &crate::runtime_api::FinishHitContext<'_>,
) -> Result<Option<crate::runtime_api::FinishDamage>, String> {
    for (owner, config) in ctx.request.actors.iter().enumerate() {
        if let Some(kit) = lookup_kit(&config.character_id)
            && let Some(finish) = kit.finishing_damage(ctx, owner)?
        {
            return Ok(Some(finish));
        }
    }
    Ok(None)
}

pub(crate) fn on_finish_target_defeated(
    ctx: &mut crate::runtime_api::CallbackContext<'_>,
    owner: usize,
    target: usize,
) -> Result<(), String> {
    if let Some(kit) = lookup_kit(&ctx.request.actors[owner].character_id) {
        kit.on_finish(ctx, owner, target)?;
    }
    on_party_target_defeated(ctx, owner, target)?;
    crate::characters::team::on_target_defeated(ctx.request, ctx.state, target, ctx.trace)?;
    for (config, actor) in ctx.request.actors.iter().zip(&mut ctx.state.actors) {
        on_target_defeated(config, actor, ctx.state.current_time_us)?;
    }
    crate::gear::on_target_defeated(ctx, owner, target)
}

pub(crate) fn on_party_target_defeated(
    ctx: &mut crate::runtime_api::CallbackContext<'_>,
    owner: usize,
    target: usize,
) -> Result<(), String> {
    crate::simulation::reactions::cancel_target_remora(ctx, target)?;
    crate::characters::jiuyuan::pact::on_target_defeated(ctx, target);
    crate::characters::hathor::gaze::target_defeated(ctx, target)?;
    crate::characters::hathor::power::on_target_defeated(ctx, owner, target)?;
    crate::characters::chaos::warrant::on_party_defeat(ctx, owner, target)?;
    crate::characters::zankou::skill::on_scorch_target_defeated(ctx, owner, target)
}

pub(crate) struct ShieldBreakOverflow {
    pub(crate) owner: usize,
    pub(crate) effect_id: &'static str,
    kit: &'static dyn CharacterKit,
}

impl ShieldBreakOverflow {
    pub(crate) fn cap(
        &self,
        request: &GameScenarioRequest,
        state: &crate::simulation::state::GameSimulatorState,
    ) -> Result<Option<u64>, String> {
        self.kit
            .shield_break_overflow_cap(request, state, self.owner)
    }
}

pub(crate) fn shield_break_overflow(
    request: &GameScenarioRequest,
    shield: &str,
) -> Option<ShieldBreakOverflow> {
    request
        .actors
        .iter()
        .enumerate()
        .find_map(|(owner, config)| {
            let kit = lookup_kit(&config.character_id)?;
            let effect_id = kit.shield_break_overflow_effect(config, owner, shield)?;
            Some(ShieldBreakOverflow {
                owner,
                effect_id,
                kit,
            })
        })
}
