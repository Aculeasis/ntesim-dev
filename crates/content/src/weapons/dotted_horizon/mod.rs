pub(crate) mod projection;

use crate::HypothesisId;
use crate::callbacks::ContentEvent;
use crate::characters::packet_semantics::SUMMON_DAMAGE_TAG;
use crate::gear::validation::{ConfigContext, ProcValidation};
use crate::runtime_api::{CallbackContext, CastContext, DamageContext, HitModifiers};
use crate::simulation::events::{GameEventData, ScheduledGameEvent};
use crate::simulation::metadata::{DamageElement, PacketMetadata};
use crate::simulation::state::{GameSimulatorState, TimedBuffDeclaration};
use crate::simulation::{ExactFraction, GameEventPayload, GameEventReceipt, GearProcConfig};
use ntesim_core::buffs::dispatch::{BuffRecipient, BuffStackingScope, DecayPolicy, RefreshPolicy};
use ntesim_core::execution::CausalPriority;

pub(crate) const WEAPON_ID: &str = "weapon:fork_exe";
pub(crate) const HYPOTHESIS_ID: HypothesisId = HypothesisId::WeaponsDottedHorizonV1;
const BUFF_ID: &str = "dotted_horizon.ethereal_bond";
const SUMMON_DAMAGE: &str = "dotted_horizon_summon_damage";
const MAX_STACKS: u32 = 10;

pub(crate) fn validate_config(
    proc: &GearProcConfig,
    ctx: &ConfigContext<'_>,
) -> Result<ProcValidation, String> {
    let GearProcConfig::DottedHorizon {
        crit_damage_bonus,
        atk_bonus,
        summon_damage_per_stack,
        duration_us,
    } = proc
    else {
        return Err("Dotted Horizon validator received the wrong proc kind".into());
    };
    if !ctx.actor.weapon_id.eq_ignore_ascii_case(WEAPON_ID) {
        return Err(format!(
            "actor {} Dotted Horizon proc requires equipped {WEAPON_ID}",
            ctx.actor_index
        ));
    }
    for value in [crit_damage_bonus, atk_bonus, summon_damage_per_stack] {
        let value = ExactFraction::from_ratio(*value)?;
        if value.is_zero() || value.numerator > value.denominator {
            return Err("Dotted Horizon requires positive ratios <= 1".into());
        }
    }
    if *duration_us == 0 {
        return Err("Dotted Horizon requires a positive duration".into());
    }
    Ok(ProcValidation {
        kind: "dotted_horizon",
        duration_us: *duration_us,
    })
}

pub(crate) fn damage_bonus(
    ctx: &DamageContext<'_>,
    packet: &PacketMetadata,
    mut modifiers: HitModifiers,
) -> Result<HitModifiers, String> {
    let Some(GearProcConfig::DottedHorizon {
        crit_damage_bonus, ..
    }) = ctx
        .config
        .gear_procs
        .iter()
        .find(|proc| matches!(proc, GearProcConfig::DottedHorizon { .. }))
    else {
        return Ok(modifiers);
    };
    modifiers = modifiers.add_crit_damage(ExactFraction::from_ratio(*crit_damage_bonus)?)?;
    if packet.semantic_tags.contains(SUMMON_DAMAGE_TAG)
        && let Some(bonus) = ctx.buff_stats.get(SUMMON_DAMAGE)
    {
        modifiers = modifiers.add_damage(ExactFraction::from_ratio(*bonus)?)?;
    }
    Ok(modifiers)
}

pub(crate) fn on_hp_loss_hit(ctx: &mut CastContext<'_>) -> Result<(), String> {
    if ctx.packet_metadata.is_some_and(|packet| {
        packet.element == Some(DamageElement::Chaos) && packet.packet_kind.is_standard()
    }) && ctx
        .config
        .gear_procs
        .iter()
        .any(|proc| matches!(proc, GearProcConfig::DottedHorizon { .. }))
    {
        crate::runtime_api::increment_sequence(ctx.sequence)?;
        ctx.queue.push(ScheduledGameEvent {
            time_us: ctx.time_us,
            priority: CausalPriority::ProcCallback,
            seq: *ctx.sequence,
            data: GameEventData::Content(ContentEvent::DottedHorizonStack {
                actor_index: ctx.actor_index,
            }),
        });
    }
    Ok(())
}

pub(crate) fn apply_stack(ctx: &mut CallbackContext<'_>, actor_index: usize) -> Result<(), String> {
    let state = &mut *ctx.state;
    if state.actors[actor_index].hp == 0 {
        return Ok(());
    }
    let Some(GearProcConfig::DottedHorizon {
        summon_damage_per_stack,
        duration_us,
        ..
    }) = ctx.request.actors[actor_index]
        .gear_procs
        .iter()
        .find(|proc| matches!(proc, GearProcConfig::DottedHorizon { .. }))
    else {
        return Err("Dotted Horizon stack is missing its gear proc".into());
    };
    let deadline = state
        .current_time_us
        .checked_add(*duration_us)
        .ok_or("Dotted Horizon expiry overflow")?;
    state.apply_buff(
        actor_index,
        TimedBuffDeclaration {
            id: BUFF_ID.into(),
            source: WEAPON_ID.into(),
            recipient: BuffRecipient::SelfActor,
            duration_us: *duration_us,
            stacking_scope: BuffStackingScope::PerSource,
            refresh_policy: RefreshPolicy::Reset,
            max_stacks: MAX_STACKS,
            decay_policy: DecayPolicy::AllAtOnce,
            stat_modifiers: std::collections::BTreeMap::from([(
                SUMMON_DAMAGE.into(),
                ExactFraction::from_ratio(*summon_damage_per_stack)?,
            )]),
        },
    )?;
    state.max_proc_depth_reached = state.max_proc_depth_reached.max(1);
    if deadline <= ctx.request.absolute_limit_us {
        crate::runtime_api::increment_sequence(ctx.sequence)?;
        ctx.queue.push(ScheduledGameEvent {
            time_us: deadline,
            priority: CausalPriority::BuffTickOrExpiry,
            seq: *ctx.sequence,
            data: GameEventData::Content(ContentEvent::BuffLifecycleExpiry),
        });
    }
    let stacks = state
        .buffs
        .instances()
        .iter()
        .find(|buff| buff.id == BUFF_ID && buff.owner_actor == actor_index)
        .map_or(0, |buff| buff.stacks);
    ctx.trace.push(GameEventReceipt {
        time_us: state.current_time_us,
        phase: "ProcCallback".into(),
        event_kind: "dotted_horizon_stack".into(),
        active_actor: state.active_actor_index,
        hit_index: None,
        from_actor: Some(actor_index),
        to_actor: Some(actor_index),
        energy_change: None,
        energy_fanout: None,
        data: Some(GameEventPayload {
            stacks: Some(stacks),
            expires_at_us: Some(deadline),
            ..Default::default()
        }),
    });
    Ok(())
}

pub(crate) fn on_defeat(state: &mut GameSimulatorState, actor_index: usize) {
    state
        .buffs
        .remove_owned_buff(BUFF_ID, WEAPON_ID, actor_index);
}
