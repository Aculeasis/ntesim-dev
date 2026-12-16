use crate::callbacks::ContentEvent;
use crate::runtime_api::{CallbackContext, CastContext};
use crate::simulation::events::{GameEventData, ScheduledGameEvent};
use crate::simulation::metadata::InputActionRole;
use crate::simulation::{ExactFraction, GameEventPayload, GameEventReceipt, GearProcConfig};
use ntesim_core::execution::CausalPriority;
use ntesim_core::formula::Ratio;

pub(crate) mod projection;

#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct StackGrant {
    pub(crate) actor_index: usize,
    pub(crate) mental_bonus_per_stack: Ratio,
    pub(crate) duration_us: u64,
    pub(crate) max_stacks: u32,
}

pub(crate) fn on_hit(ctx: &mut CastContext<'_>) -> Result<(), String> {
    if ctx.action_metadata.input_role != Some(InputActionRole::Normal)
        || ctx
            .packet_metadata
            .is_some_and(|packet| !packet.packet_kind.is_standard())
    {
        return Ok(());
    }
    for proc in &ctx.config.gear_procs {
        if let GearProcConfig::QuietManorMental {
            mental_bonus_per_stack,
            duration_us,
            max_stacks,
        } = proc
            // Spectral Rush shares Linko's Normal metadata but has no Normal input.
            && let (Some(command), _) = ctx.origins.identify(ctx.request, ctx.command_index)?
            && ctx
                .actor
                .equipment
                .quiet_manor_attacks
                .insert(command)
        {
            crate::runtime_api::increment_sequence(ctx.sequence)?;
            ctx.queue.push(ScheduledGameEvent {
                time_us: ctx.time_us,
                priority: CausalPriority::ProcCallback,
                seq: *ctx.sequence,
                data: GameEventData::Content(ContentEvent::QuietManorMentalStack(StackGrant {
                    actor_index: ctx.actor_index,
                    mental_bonus_per_stack: *mental_bonus_per_stack,
                    duration_us: *duration_us,
                    max_stacks: *max_stacks,
                })),
            });
        }
    }
    Ok(())
}

pub(crate) fn apply(ctx: &mut CallbackContext<'_>, grant: StackGrant) -> Result<(), String> {
    let StackGrant {
        actor_index,
        mental_bonus_per_stack,
        duration_us,
        max_stacks,
    } = grant;
    let stacks = super::stacks::IndependentStacks {
        id: "quiet_manor.mental_damage",
        source: "set:Suit12",
        stat: "mental_damage_bonus",
        overflow: "Quiet Manor expiry overflow",
    }
    .grant(
        ctx,
        actor_index,
        mental_bonus_per_stack,
        duration_us,
        max_stacks,
        1,
    )?;
    let state = &*ctx.state;
    ctx.trace.detail(|| GameEventReceipt {
        time_us: state.current_time_us,
        phase: "ProcCallback".into(),
        event_kind: "quiet_manor_mental_stack".into(),
        active_actor: state.active_actor_index,
        hit_index: None,
        from_actor: Some(actor_index),
        to_actor: Some(actor_index),
        energy_change: None,
        energy_fanout: None,
        data: Some(GameEventPayload {
            stacks: Some(stacks),
            max_stacks: Some(max_stacks),
            ..Default::default()
        }),
    });
    Ok(())
}

pub(crate) fn validate_config(
    proc: &GearProcConfig,
    ctx: &crate::gear::validation::ConfigContext<'_>,
) -> Result<crate::gear::validation::ProcValidation, String> {
    let GearProcConfig::QuietManorMental {
        mental_bonus_per_stack,
        duration_us,
        max_stacks,
    } = proc
    else {
        return Err("equipment validator received the wrong proc kind".into());
    };
    if ctx.actor.set_id.as_deref() != Some("set:Suit12") {
        return Err(format!(
            "actor {} Quiet Manor requires equipped set:Suit12",
            ctx.actor_index
        ));
    }
    ExactFraction::from_ratio(*mental_bonus_per_stack)?;
    if *duration_us == 0 || !(1..=64).contains(max_stacks) {
        return Err("Quiet Manor requires positive duration and 1..=64 stacks".into());
    }
    Ok(crate::gear::validation::ProcValidation {
        kind: "quiet_manor",
        duration_us: *duration_us,
    })
}

pub(crate) fn validate_deadline(
    ctx: &crate::gear::validation::DeadlineContext<'_>,
    duration_us: &u64,
) -> Result<(), String> {
    if ctx.action.input_role == Some(InputActionRole::Normal) {
        ctx.time_us
            .checked_add(ctx.hit_delay_us)
            .and_then(|hit_time| hit_time.checked_add(*duration_us))
            .ok_or_else(|| format!("action {} Quiet Manor deadline overflow", ctx.action_index))?;
    }
    Ok(())
}
