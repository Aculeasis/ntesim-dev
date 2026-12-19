pub(crate) fn validate_deadline(
    ctx: &crate::gear::validation::DeadlineContext<'_>,
    duration_us: &u64,
) -> Result<(), String> {
    let action = ctx.action;
    let t = ctx.time_us;
    let hit_delay_us = ctx.hit_delay_us;
    let i = ctx.action_index;
    if action.input_role == Some(crate::simulation::metadata::InputActionRole::Qte) {
        t.checked_add(hit_delay_us)
            .and_then(|hit_t| hit_t.checked_add(*duration_us))
            .ok_or_else(|| format!("action {i} gear proc deadline overflow"))?;
    }
    Ok(())
}
pub(crate) mod projection;
use crate::callbacks::ContentEvent;
use crate::runtime_api::{CallbackContext, CastContext, DamageContext, HitModifiers};
use crate::simulation::events::{GameEventData, ScheduledGameEvent};
use crate::simulation::metadata::{ActionMetadata, InputActionRole, PacketMetadata};
use crate::simulation::{ExactFraction, GameEventReceipt, GearProcConfig};
use ntesim_core::execution::CausalPriority;
use ntesim_core::formula::Ratio;

pub(crate) const BUFF_ID: &str = "gold_record.ultimate_crit_damage";
pub(crate) const SOURCE: &str = "weapon:fork_GoldRecord";

pub(crate) fn hit_modifiers(
    ctx: &DamageContext<'_>,
    packet: &PacketMetadata,
    mut modifiers: HitModifiers,
) -> Result<HitModifiers, String> {
    for proc in &ctx.config.gear_procs {
        if let GearProcConfig::GoldRecord {
            qte_crit_damage_bonus,
            ..
        } = proc
        {
            // The refinement buff also checks Ability.Player.Linko.XiaozhenDamage.
            let linko_synced_strike = ctx.config.character_id == "character:1072"
                && crate::characters::linko::synced::is_strike(&packet.damage_effect_id);
            if matches_role(ctx.action_metadata, packet, InputActionRole::Qte, "H")
                || linko_synced_strike
            {
                modifiers = modifiers
                    .add_crit_damage(ExactFraction::from_ratio(*qte_crit_damage_bonus)?)?;
            }
            if matches_role(ctx.action_metadata, packet, InputActionRole::Ultimate, "Q")
                && let Some(ratio) = ctx.buff_stats.get("gold_record_ult_crit")
            {
                modifiers = modifiers.add_crit_damage(ExactFraction::from_ratio(*ratio)?)?;
            }
        }
    }
    Ok(modifiers)
}

pub(crate) fn on_hit(ctx: &mut CastContext<'_>) -> Result<(), String> {
    if !ctx
        .packet_metadata
        .is_some_and(|packet| matches_role(ctx.action_metadata, packet, InputActionRole::Qte, "H"))
    {
        return Ok(());
    }
    for proc in &ctx.config.gear_procs {
        if let GearProcConfig::GoldRecord {
            ult_crit_damage_per_stack,
            duration_us,
            ..
        } = proc
        {
            crate::runtime_api::increment_sequence(ctx.sequence)?;
            ctx.queue.push(ScheduledGameEvent {
                time_us: ctx.time_us,
                priority: CausalPriority::ProcCallback,
                seq: *ctx.sequence,
                data: GameEventData::Content(ContentEvent::GoldRecordUltCritStack {
                    actor_index: ctx.actor_index,
                    stack_amount: *ult_crit_damage_per_stack,
                    duration_us: *duration_us,
                }),
            });
        }
    }
    Ok(())
}

fn matches_role(
    action: &ActionMetadata,
    packet: &PacketMetadata,
    role: InputActionRole,
    category: &str,
) -> bool {
    action.input_role == Some(role)
        && packet
            .native_damage_source_category
            .as_deref()
            .is_none_or(|native| {
                native.strip_prefix("EExecutionDamageSourceCategory::DAMAGE_SOURCE_CATEGORY_")
                    == Some(category)
            })
}

pub(crate) fn apply(
    ctx: &mut CallbackContext<'_>,
    actor_index: usize,
    stack_amount: Ratio,
    duration_us: u64,
) -> Result<(), String> {
    let buff = super::settlement::StackBuff {
        id: BUFF_ID,
        source: SOURCE,
        cap: 3,
        stat: "gold_record_ult_crit",
        overflow: "Voice of the Voyager expiry overflow",
    };
    let (fraction, _) = buff.apply(ctx, actor_index, stack_amount, duration_us)?;
    let state = &*ctx.state;
    ctx.trace.detail(|| GameEventReceipt {
        time_us: state.current_time_us,
        phase: "ProcCallback".into(),
        event_kind: "gold_record_stack".into(),
        active_actor: state.active_actor_index,
        hit_index: None,
        from_actor: Some(actor_index),
        to_actor: Some(actor_index),
        energy_change: None,
        energy_fanout: None,
        data: Some(crate::simulation::GameEventPayload {
            crit_damage_bonus: Some(fraction),
            duration_us: Some(duration_us),
            ..Default::default()
        }),
    });
    Ok(())
}
