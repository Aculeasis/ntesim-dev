//! Settlement for the owner's true remaining-HP finish; never a second ordinary hit.
use super::*;
use crate::runtime_api::FinishDamage;
use crate::simulation::hit_history::{HitDetails, SettledHit};
use crate::simulation::metadata::*;
use crate::simulation::{GameAutonomousEventReceipt, GameCausalTrigger};

fn finish_metadata(finish: &FinishDamage, zero: ExactFraction) -> ActionPacketMetadata {
    let modeled = MetadataProvenance::Modeled;
    ActionPacketMetadata {
        action: ActionMetadata::modeled(
            finish.ability_id,
            ActionCategory::Other,
            InputActionRole::Other,
            Vec::new(),
        )
        .into(),
        packet: PacketMetadata {
            damage_effect_id: finish.damage_effect_id.into(),
            native_ga_name: None,
            native_damage_type_ex: "EExecutionDamageTypeEX::DAMAGE_TYPE_TRUE".into(),
            native_damage_source_category: None,
            damage_kind: ntesim_core::combat::DamageKind::True,
            element: None,
            fixed_crit_rate: Some(zero),
            fixed_crit_rate_provenance: Some(modeled.clone()),
            unbal_value: Some(zero),
            unbal_value_provenance: Some(modeled.clone()),
            semantic_tags: Default::default(),
            semantic_provenance: None,
            source_evidence: None,
            provenance: modeled.clone(),
            packet_kind: PacketClassification::Standard,
        }
        .into(),
        binding: ActionPacketBinding {
            retained_playback: false,
            energy_group_id: None,
            kind: ActionPacketBindingKind::OwnerChild,
            initiating_ability_id: finish.ability_id.into(),
            packet_ga_name: None,
            provenance: Some(modeled),
        },
    }
}

pub(super) fn after_hit(
    ctx: &mut EventContext<'_>,
    parent: &HitDelivery,
    trigger_hit_index: usize,
    hp_loss: u64,
) -> Result<(), String> {
    let target = parent.identity.target_index;
    let Some(finish) = crate::registry::finishing_damage(&crate::runtime_api::FinishHitContext {
        request: ctx.request,
        state: ctx.state,
        parent_actor: parent.identity.actor_index,
        parent_command: parent.identity.command_index,
        target_index: target,
        applied_hp_loss: hp_loss,
        metadata: &parent.metadata,
    })?
    else {
        return Ok(());
    };
    let owner = finish.owner;
    let origin = ctx.state.origins.register_from_hit(
        ctx.request,
        GameAutonomousEventReceipt {
            actor_index: owner,
            active_actor_index: ctx.state.active_actor_index,
            ability_id: finish.ability_id.into(),
            time_us: ctx.state.current_time_us,
            trigger: GameCausalTrigger::SettledHit {
                hit_index: trigger_hit_index,
            },
            recipient_healing: None,
        },
        ctx.hits,
    )?;
    let (report_command_index, autonomous_event_index) =
        ctx.state.origins.identify(ctx.request, origin)?;
    let remaining = ctx.state.targets[target].hp_current;
    let damage = ExactFraction::new(u128::from(remaining), 1)?;
    let zero = ExactFraction::new(0, 1)?;
    ctx.state.targets[target].hp_current = 0;
    ctx.state.add_rounded_damage(remaining)?;
    ctx.state.hits_settled = ctx
        .state
        .hits_settled
        .checked_add(1)
        .ok_or("execute hit count overflow")?;
    let metadata = finish_metadata(&finish, zero).into();
    let metadata_id = ctx.state.intern_action_packet_metadata(&metadata)?;
    let hit_index = ctx.hits.len();
    ctx.hits.push(
        SettledHit {
            parent_hit_index: None,
            autonomous_event_index,
            switch_origin: None,
            command_index: report_command_index,
            time_us: ctx.state.current_time_us,
            actor_index: owner,
            target_index: target,
            metadata_id,
            rounded_damage: remaining,
            applied_hp_loss: remaining,
        },
        &metadata,
        || None,
        || HitDetails {
            active_actor_index: ctx.state.active_actor_index,
            cast_instance: None,
            damage_base_override: None,
            control_applications: Vec::new(),
            break_contribution: None,
            scaling_stat: crate::simulation::NativeScalingStat::Atk,
            scaling_rate: crate::formula::Ratio::zero(),
            static_general_damage_bonus: zero,
            static_element_damage_bonus: zero,
            static_mental_damage_bonus: zero,
            non_crit_damage: damage,
            crit_damage: damage,
            crit_rate: crate::formula::Ratio::zero(),
            critical: false,
            damage,
            crit_sample: None,
        },
    );
    if ctx.state.record_detail {
        ctx.trace.detail(|| GameEventReceipt {
            time_us: ctx.state.current_time_us,
            phase: "SettlementAndDeath".into(),
            event_kind: "hp_finish".into(),
            active_actor: ctx.state.active_actor_index,
            hit_index: Some(hit_index),
            from_actor: Some(owner),
            to_actor: None,
            energy_change: None,
            energy_fanout: None,
            data: Some(GameEventPayload {
                target_index: Some(target),
                hp_before: Some(remaining),
                hp_after: Some(0),
                ..Default::default()
            }),
        });
    }
    crate::registry::on_finish_target_defeated(
        &mut crate::runtime_api::CallbackContext {
            state: ctx.state,
            request: ctx.request,
            queue: ctx.queue,
            sequence: ctx.sequence,
            trace: ctx.trace,
        },
        owner,
        target,
    )?;
    crate::simulation::reactions::clear_target_statuses(&mut ctx.state.buffs, target);
    Ok(())
}
