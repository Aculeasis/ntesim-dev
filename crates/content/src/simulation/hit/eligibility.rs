use super::*;
use std::borrow::Cow;

pub(super) fn can_deliver(
    ctx: &mut EventContext<'_>,
    delivery: &HitDelivery,
) -> Result<bool, String> {
    let HitIdentity {
        actor_index,
        target_index,
        ..
    } = delivery.identity;
    let ability_id = &delivery.ability_id;
    let damage_effect_id = &delivery.damage_effect_id;
    let scaling_stat = delivery.scaling_stat;
    let metadata = &delivery.metadata;
    if metadata.action.ability_id != *ability_id
        || metadata.packet.damage_effect_id != *damage_effect_id
    {
        return Err("hit metadata identity does not match the delivered action and packet".into());
    }
    let owner = &ctx.state.actors[actor_index];
    if owner.hp == 0
        && !(crate::registry::autonomous_hit_survives_defeat(owner, ability_id, damage_effect_id)
            && ctx
                .state
                .origins
                .identify(ctx.request, delivery.identity.command_index)?
                .1
                .is_some())
    {
        if metadata.binding.kind
            != crate::simulation::metadata::ActionPacketBindingKind::NativeDirect
            && !crate::registry::cancel_owned_packet_after_defeat(
                &ctx.request.actors[actor_index],
                damage_effect_id,
            )
            && !metadata.packet.is_arc_chain()
        {
            return Err(format!(
                "unsupported postmortem packet owner semantics for {} ({ability_id})",
                metadata.packet.damage_effect_id
            ));
        }
        ctx.trace.detail(|| GameEventReceipt {
            time_us: ctx.state.current_time_us,
            phase: "HitDelivery".into(),
            event_kind: "hit_owner_unavailable".into(),
            active_actor: ctx.state.active_actor_index,
            hit_index: None,
            from_actor: Some(actor_index),
            to_actor: None,
            energy_change: None,
            energy_fanout: None,
            data: Some(GameEventPayload {
                ability_id: Some(ability_id.clone()),
                damage_effect_id: Some(damage_effect_id.clone()),
                target_index: Some(target_index),
                ..Default::default()
            }),
        });
        return Ok(false);
    }
    if scaling_stat.uses_hp()
        && !crate::build::supports_hp_packet(
            &ctx.request.actors[actor_index].character_id,
            ability_id,
            damage_effect_id,
        )
    {
        return Err("HP scaling is unsupported for this native owner/action/packet".into());
    }

    let target = &ctx.state.targets[target_index];
    let target_was_alive = target.hp_current > 0;
    if !target_was_alive {
        ctx.trace.detail(|| GameEventReceipt {
            time_us: ctx.state.current_time_us,
            phase: "HitDelivery".into(),
            event_kind: "hit_target_unavailable".into(),
            active_actor: ctx.state.active_actor_index,
            hit_index: None,
            from_actor: Some(actor_index),
            to_actor: None,
            energy_change: None,
            energy_fanout: None,
            data: Some(GameEventPayload {
                ability_id: Some(ability_id.clone()),
                damage_effect_id: Some(damage_effect_id.clone()),
                target_index: Some(target_index),
                ..Default::default()
            }),
        });
        return Ok(false);
    }
    Ok(true)
}

pub(super) fn prepare(
    ctx: &mut EventContext<'_>,
    delivery: &HitDelivery,
) -> Result<Option<ntesim_core::buffs::dispatch::BuffManager>, String> {
    let HitIdentity {
        actor_index,
        target_index,
        ..
    } = delivery.identity;
    let ability_id = &delivery.ability_id;
    let damage_effect_id = &delivery.damage_effect_id;
    let atk_rate = delivery.atk_rate;
    let metadata = &delivery.metadata;
    let request = ctx.request;
    let state = &mut *ctx.state;
    let actor_config = &request.actors[actor_index];
    let scorch_stacks = crate::simulation::state::target_tagged_status_stacks(
        &state.buffs,
        target_index,
        crate::characters::packet_semantics::SCORCH_STATUS_TAG,
        state.mode_clock.relative_us(),
    )?;
    if scorch_stacks > 0
        && metadata
            .packet
            .semantic_tags
            .contains(crate::characters::packet_semantics::DOT_DAMAGE_TAG)
        && !state
            .reactions
            .supports_dot_replacement(target_index, state.current_time_us)
    {
        for (source_config, source_actor) in request.actors.iter().zip(&state.actors) {
            crate::registry::validate_unmodeled_scorch_dot_delivery(source_config, source_actor)?;
        }
    }
    let speculative_buffs = if atk_rate.numerator != 0
        && let Some(before_hit) = crate::registry::before_hit_handler(&actor_config.character_id)
    {
        let mut hit_context = crate::runtime_api::HitContext {
            config: actor_config,
            actor_index,
            ability_id,
            damage_effect_id,
            world_time_us: state.mode_clock.relative_us(),

            target_index,
            buffs: Cow::Borrowed(&state.buffs),
        };
        before_hit(&mut hit_context)?;
        match hit_context.buffs {
            Cow::Borrowed(_) => None,
            Cow::Owned(buffs) => Some(buffs),
        }
    } else {
        None
    };
    Ok(speculative_buffs)
}
