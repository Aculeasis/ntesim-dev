use super::{
    EventContext, ExactFraction, REACTION_DAMAGE_TAG, REACTION_SOURCE, ReactionSnapshot, trace,
};
use crate::simulation::GameEventPayload;
use crate::simulation::hit_history::{HitDetails, SettledHit};
use crate::simulation::metadata::{ActionPacketMetadata, DamageElement, PacketMetadata};
use ntesim_core::buffs::dispatch::{
    BuffDefinition, BuffManager, BuffRecipient, BuffStackingScope, DecayPolicy, RefreshPolicy,
};
use ntesim_core::combat::DamageKind;
use std::collections::BTreeSet;

pub(super) const DURATION_US: u64 = 12_000_000;
pub(crate) const STATUS_TAG: &str = "ntesim.status.hexed";
pub(crate) const STATUS_ID: &str = "ntesim.reaction.hexed";
pub(crate) const NATIVE_STATUS_TAG: &str = "Ability.Player.Buff.Reaction.LingZhou";
pub(crate) const FOLLOWUP_EFFECT_ID: &str = "ntesim.reaction.hexed_followup";

pub(super) fn apply(ctx: &mut EventContext<'_>, snapshot: ReactionSnapshot) -> Result<(), String> {
    let target = ctx
        .state
        .origins
        .aim_target(ctx.request, snapshot.command_index);
    ctx.state
        .buffs
        .apply_buff(
            BuffDefinition {
                stacking_scope: BuffStackingScope::Shared,
                source_lifetime: Default::default(),
                source: REACTION_SOURCE.into(),
                recipient: BuffRecipient::SpecificTarget(target.into()),
                id: STATUS_ID.into(),
                duration_us: Some(DURATION_US),
                stat_modifiers: Default::default(),
                semantic_tags: BTreeSet::from([
                    STATUS_TAG.into(),
                    "ntesim.reaction.hexed".into(),
                    NATIVE_STATUS_TAG.into(),
                ]),
                max_stacks: 1,
                refresh_policy: RefreshPolicy::Reset,
                decay_policy: DecayPolicy::AllAtOnce,
            },
            snapshot.owner_index,
            ctx.state.mode_clock.relative_us(),
        )
        .map_err(|error| format!("Hexed status application failed: {error:?}"))?;
    trace(
        ctx,
        "reaction_hexed_applied",
        Some(snapshot.owner_index),
        || GameEventPayload {
            target_index: Some(target),
            duration_us: Some(DURATION_US),
            ..Default::default()
        },
    );
    Ok(())
}

pub(crate) fn clear_target(buffs: &mut BuffManager, target_index: usize) {
    buffs.remove_target_buff(STATUS_ID, REACTION_SOURCE, &target_index.to_string());
}

pub(crate) fn is_hexed_active(
    buffs: &BuffManager,
    target_index: usize,
    now_us: u64,
) -> Result<bool, String> {
    Ok(crate::simulation::state::target_tagged_status_stacks(
        buffs,
        target_index,
        STATUS_TAG,
        now_us,
    )? > 0)
}

/// Calculate Hexed follow-up multiplier h(CI) = 1.2 * (1 + 0.2 * CI / (CI + 180)) - 1.
pub(crate) fn hexed_factor(ci: ExactFraction) -> Result<ExactFraction, String> {
    hexed_factor_with_base(ci, ExactFraction::new(6, 5)?)
}

fn hexed_factor_with_base(ci: ExactFraction, base: ExactFraction) -> Result<ExactFraction, String> {
    let one = ExactFraction::new(1, 1)?;
    let efficiency = one.add(
        ci.mul(ExactFraction::new(1, 5)?)?
            .div(ci.add(ExactFraction::new(180, 1)?)?)?,
    )?;
    base.mul(efficiency)?.sub(one)
}

pub(crate) fn hexed_metadata(
    element: Option<DamageElement>,
) -> Result<ActionPacketMetadata, String> {
    let mut metadata = super::damage::reaction_metadata(
        FOLLOWUP_EFFECT_ID,
        DamageKind::Elemental,
        element,
        "EExecutionDamageTypeEX::DAMAGE_TYPE_REACTION",
    )?;
    std::sync::Arc::make_mut(&mut metadata.packet)
        .semantic_tags
        .extend([
            "hexed_followup".into(),
            crate::characters::packet_semantics::FOLLOW_UP_DAMAGE_TAG.into(),
        ]);
    Ok(metadata)
}

pub(in crate::simulation) fn on_hp_damage(
    ctx: &mut EventContext<'_>,
    target_index: usize,
    actor_index: usize,
    command_index: usize,
    applied_hp_loss: u64,
    packet: &PacketMetadata,
    parent_hit_index: usize,
) -> Result<(), String> {
    if applied_hp_loss == 0 {
        return Ok(());
    }
    // The Hexed copy predicate checks the reaction damage tag before the element.
    if packet.semantic_tags.contains(REACTION_DAMAGE_TAG) {
        return Ok(());
    }
    if !matches!(
        packet.element,
        Some(DamageElement::Nature | DamageElement::Incantation)
    ) {
        return Ok(());
    }
    let now_us = ctx.state.current_time_us;
    if !is_hexed_active(
        &ctx.state.buffs,
        target_index,
        ctx.state.mode_clock.relative_us(),
    )? {
        return Ok(());
    }
    if target_index >= ctx.state.targets.len() || ctx.state.targets[target_index].hp_current == 0 {
        return Ok(());
    }
    let ci = super::cycle_intensity(ctx, actor_index)?;
    let h_ci = if let Some(hexed) = crate::registry::hexed_modifiers(ctx.request, ctx.state) {
        hexed_factor_with_base(ci, hexed.base_multiplier)?
            .mul(ExactFraction::new(1, 1)?.add(hexed.followup_damage_bonus)?)?
    } else {
        hexed_factor(ci)?
    };
    let damage_exact = ExactFraction::new(u128::from(applied_hp_loss), 1)?.mul(h_ci)?;
    let rounded = damage_exact.round_u64()?;
    if rounded == 0 {
        // Another lane could emit a nonzero follow-up here.
        ctx.hits.group = None;
        return Ok(());
    }
    let target = &ctx.state.targets[target_index];
    let mut vitals = ntesim_core::state::VitalState::new(
        target.hp_current,
        target.hp_max,
        ntesim_core::state::ShieldOrder::OldestFirst,
    )
    .map_err(|error| format!("Hexed follow-up target vitals: {error:?}"))?;
    let outcome = vitals
        .damage(rounded)
        .map_err(|error| format!("Hexed follow-up HP settlement: {error:?}"))?;
    ctx.state.targets[target_index].hp_current = vitals.hp();
    ctx.state.hits_settled = ctx
        .state
        .hits_settled
        .checked_add(1)
        .ok_or("hit count overflow")?;
    ctx.state.add_rounded_damage(rounded)?;
    let metadata = std::sync::Arc::new(hexed_metadata(packet.element.clone())?);
    let (report_command_index, autonomous_event_index) =
        ctx.state.origins.identify(ctx.request, command_index)?;
    let zero = ExactFraction::new(0, 1)?;
    let switch_origin = ctx
        .hits
        .get(parent_hit_index)
        .ok_or("Hexed damage parent receipt missing")?
        .switch_origin
        .clone();
    let metadata_id = ctx.state.intern_action_packet_metadata(&metadata)?;
    ctx.hits.push(
        SettledHit {
            parent_hit_index: Some(parent_hit_index),
            autonomous_event_index,
            switch_origin,
            command_index: report_command_index,
            time_us: now_us,
            actor_index,
            target_index,
            metadata_id,
            rounded_damage: rounded,
            applied_hp_loss: outcome.hp_lost,
        },
        &metadata,
        || Some(crate::simulation::hit_history::DamageRoll::Hexed { factor: h_ci }),
        || HitDetails {
            active_actor_index: ctx.state.active_actor_index,
            damage_base_override: None,
            control_applications: Vec::new(),
            // Follow the damage parent, including Support/Cycle participants;
            // the Hexed status applier does not replace this causal ownership.
            break_contribution: None,
            scaling_stat: super::super::NativeScalingStat::Atk,
            scaling_rate: crate::formula::Ratio::zero(),
            static_general_damage_bonus: zero,
            static_element_damage_bonus: zero,
            static_mental_damage_bonus: zero,
            non_crit_damage: damage_exact,
            crit_damage: damage_exact,
            crit_rate: crate::formula::Ratio::zero(),
            critical: false,
            damage: damage_exact,
            crit_sample: None,
        },
    );
    crate::registry::observe_applied_hp(
        ctx.request,
        ctx.state,
        command_index,
        &metadata,
        ctx.hits,
    )?;
    super::damage::trace_damage(
        ctx,
        ctx.hits.len() - 1,
        actor_index,
        Some(GameEventPayload {
            target_index: Some(target_index),
            parent_hit_index: Some(parent_hit_index),
            ..Default::default()
        }),
    );
    if outcome.hp_lost > 0 {
        crate::registry::observe_cycle_hit(
            &mut crate::runtime_api::CallbackContext {
                request: ctx.request,
                state: ctx.state,
                queue: ctx.queue,
                sequence: ctx.sequence,
                trace: ctx.trace,
            },
            ctx.hits.len() - 1,
            ctx.hits,
        )?;
    }
    if vitals.hp() == 0 {
        crate::registry::on_finish_target_defeated(
            &mut crate::runtime_api::CallbackContext {
                state: ctx.state,
                request: ctx.request,
                queue: ctx.queue,
                sequence: ctx.sequence,
                trace: ctx.trace,
            },
            actor_index,
            target_index,
        )?;
        super::clear_target_statuses(&mut ctx.state.buffs, target_index);
    }
    Ok(())
}
