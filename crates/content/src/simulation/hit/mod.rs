use crate::simulation::context::EventContext;
use crate::simulation::{ExactFraction, GameEventPayload, GameEventReceipt};

mod calculation;
mod effects;
mod eligibility;
mod execute;
mod scaling;

pub(crate) use calculation::PreparedDamageBonuses;
pub(crate) use calculation::live_buff_stats;

pub(crate) use scaling::{MISSING_BASE_DEF, projected_def};

#[derive(Clone, Copy)]
pub(super) struct HitIdentity {
    pub parent_hit_index: Option<usize>,
    pub command_index: usize,
    pub actor_index: usize,
    pub target_index: usize,
    pub resource_multiplier: u32,
}

struct HitDelivery {
    identity: HitIdentity,
    original_support: Option<usize>,
    playback: bool,
    ability_id: String,
    damage_effect_id: String,
    atk_rate: crate::formula::Ratio,
    scaling_stat: crate::simulation::NativeScalingStat,
    metadata: std::sync::Arc<crate::simulation::metadata::ActionPacketMetadata>,
}

pub(super) fn settle(
    ctx: &mut EventContext<'_>,
    identity: HitIdentity,
    ability_id: String,
    damage_effect_id: String,
    atk_rate: crate::formula::Ratio,
    scaling_stat: crate::simulation::NativeScalingStat,
    mut metadata: std::sync::Arc<crate::simulation::metadata::ActionPacketMetadata>,
) -> Result<(), String> {
    crate::registry::classify_party_support(
        ctx.request,
        ctx.state,
        identity.actor_index,
        &mut metadata,
    );
    let playback = ctx
        .queue
        .cast_id(identity.actor_index, identity.command_index)
        .playback;
    let original_support =
        (metadata.action.input_role == Some(super::metadata::InputActionRole::Qte) && !playback)
            .then_some(identity.command_index);
    let delivery = HitDelivery {
        identity,
        original_support,
        playback,
        ability_id,
        damage_effect_id,
        atk_rate,
        scaling_stat,
        metadata,
    };
    if !eligibility::can_deliver(ctx, &delivery)? {
        return Ok(());
    }
    let mut preview = eligibility::prepare(ctx, &delivery)?;
    let trigger_hit_index = ctx.hits.len();
    let impact = calculate_impact(ctx, &delivery).and_then(|(calculated, rolled)| {
        effects::apply_damage(ctx, &delivery, &mut preview, &calculated, rolled)
    });
    // Calculation or HP settlement can fail before the contact decision.
    if let Some(preview) = preview {
        preview.restore(&mut ctx.state.buffs);
    }
    let outcome = impact?;
    crate::registry::observe_applied_hp(
        ctx.request,
        ctx.state,
        original_support,
        &delivery.metadata,
        ctx.hits,
    )?;
    super::cycle::on_packet(
        ctx,
        identity.command_index,
        identity.actor_index,
        identity.target_index,
        outcome.applied_hp_loss,
        identity.resource_multiplier,
        &delivery.metadata,
    )?;
    if outcome.connected && !playback {
        super::reactions::on_support_contact(
            ctx,
            identity.command_index,
            identity.actor_index,
            identity.target_index,
            original_support.is_some(),
        )?;
    }
    effects::after_damage(ctx, &delivery, &outcome)?;
    if !outcome.connected {
        crate::registry::on_zero_periodic_delivery(
            &mut crate::runtime_api::CallbackContext {
                state: ctx.state,
                request: ctx.request,
                queue: ctx.queue,
                sequence: ctx.sequence,
                trace: ctx.trace,
            },
            identity.actor_index,
            identity.target_index,
            &delivery.damage_effect_id,
        )?;
    }
    if outcome.connected {
        super::reactions::on_dot_delivery(ctx, trigger_hit_index)?;
    }
    execute::after_hit(ctx, &delivery, trigger_hit_index, outcome.applied_hp_loss)?;
    if outcome.applied_hp_loss > 0 {
        if ctx.state.targets[identity.target_index].hp_current > 0
            && let Some((partner, reaction)) = crate::registry::hit_reaction(
                ctx.request,
                ctx.state,
                identity.actor_index,
                identity.command_index,
                &delivery.damage_effect_id,
            )?
        {
            super::reactions::execute_hit_anima_reaction(
                ctx,
                identity.command_index,
                identity.actor_index,
                partner,
                reaction,
            )?;
        }
        super::reactions::hexed_on_hp_damage(
            ctx,
            identity.target_index,
            identity.actor_index,
            identity.command_index,
            original_support,
            outcome.applied_hp_loss,
            &delivery.metadata.packet,
            trigger_hit_index,
        )?;
        crate::registry::observe_party_hit(
            &mut crate::runtime_api::CallbackContext {
                state: ctx.state,
                request: ctx.request,
                queue: ctx.queue,
                sequence: ctx.sequence,
                trace: ctx.trace,
            },
            trigger_hit_index,
            ctx.hits,
            delivery.metadata.binding.energy_group_id.as_deref(),
        )?;
    }
    Ok(())
}

fn calculate_impact(
    ctx: &mut EventContext<'_>,
    delivery: &HitDelivery,
) -> Result<(calculation::CalculatedHit, calculation::RolledHit), String> {
    let identity = delivery.identity;
    // Preview the wearer's ignore only for this impact. The normal contact
    // path below still owns consumption, team effects and the persistent window.
    let mut impact = std::borrow::Cow::Borrowed(&ctx.state.buffs);
    if delivery.original_support.is_some()
        && let Some(reaction) = super::reactions::support_reaction(
            ctx,
            identity.command_index,
            identity.actor_index,
            identity.target_index,
            true,
        )
    {
        crate::gear::apply_participant_effects(
            ctx.request,
            identity.actor_index,
            ctx.state.mode_clock.relative_us(),
            &reaction,
            &mut impact,
        )?;
    }
    let calculated = calculation::evaluate(ctx.request, ctx.state, delivery, &impact, ctx.hits)?;
    super::reactions::validate_dot_replacement(
        ctx,
        identity.target_index,
        &delivery.metadata.packet,
    )?;
    let rolled = calculation::roll(ctx, delivery, &calculated)?;
    Ok((calculated, rolled))
}
