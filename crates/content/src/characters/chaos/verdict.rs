//! Neutral held Normal captures its row, but reads live Crime at stage1 completion.
use crate::runtime_api::{CallbackContext, CastContext, NormalActionOverride};
use crate::simulation::events::{GameEventData, ScheduledGameEvent};
use crate::simulation::{
    ExactFraction, GameActionCommand, GameHoldInput, GameScenarioRequest, state::ActorRuntime,
};
use std::collections::BTreeMap;

const ABILITY: &str = "GA_Chaos071_Melee";
const FIRST: &str = "GE_Player_Chaos_Branch1_Damage";
const FIRST_ULTRA: &str = "GE_Player_Chaos_Branch1_Damage_Ultra";
const FULL: &str = "GE_Player_Chaos_Branch2_Damage";
const FULL_ULTRA: &str = "GE_Player_Chaos_Branch2_Damage_Ultra";
pub(super) const NEUTRAL_HOLD_US: u64 = 1_000_000;

#[derive(Clone, Debug)]
pub(crate) struct Pending {
    command: usize,
    transformed: bool,
    coordinate: usize,
}

pub(crate) fn validate(
    request: &GameScenarioRequest,
    packets: &[Option<crate::simulation::metadata::ActionPacketMetadata>],
) -> Result<(), String> {
    for (index, command) in request.actions.iter().enumerate() {
        let GameActionCommand::InvokeAbility { actor_index, .. } = command else {
            continue;
        };
        if request.actors[*actor_index].character_id != "character:1071" {
            continue;
        }
        let Some(packet) = &packets[index] else {
            continue;
        };
        if matches!(
            packet.packet.damage_effect_id.as_str(),
            FIRST | FIRST_ULTRA | FULL | FULL_ULTRA
        ) {
            return Err("Chaos Verdict requires a held canonical Normal input, not a caller-selected branch row".into());
        }
    }
    Ok(())
}

pub(crate) fn validate_hold(
    ctx: &crate::runtime_api::HeldAbilityContext<'_>,
) -> Result<(), String> {
    let crate::runtime_api::HeldAbilityContext {
        request,
        command: index,
        input,
        metadata,
        timestamp_us,
        ..
    } = *ctx;
    let Some(packet) = metadata else {
        return Ok(());
    };
    if packet.action.ability_id != ABILITY
        || packet.packet.damage_effect_id != "GE_Player_Chaos_Melee1_Damage"
        || request.plunge_inputs.contains_key(&index)
        || input.moving
    {
        return Err(
            "Chaos neutral held input requires stationary canonical Normal without plunge".into(),
        );
    }
    if (1..100_000).contains(&input.duration_us) {
        return Err("Chaos held Normal requires a hold of at least 0.1s".into());
    }
    timestamp_us
        .checked_add(input.duration_us)
        .and_then(|time| time.checked_add(2_100_000))
        .ok_or("Chaos Verdict deadline overflow")?;
    Ok(())
}

pub(crate) fn replacement(
    actor: &ActorRuntime,
    input: GameHoldInput,
    now: u64,
) -> Result<Option<NormalActionOverride>, String> {
    if input.duration_us == 0 {
        return Ok(None);
    }
    let combo = super::clock::cancel::combo(actor, now, input.duration_us)?;
    let lead = if combo.is_some() {
        0
    } else {
        input.duration_us
    };
    if combo.is_none() && input.duration_us < NEUTRAL_HOLD_US {
        return Err("Chaos neutral Verdict requires at least 1s held lead-in".into());
    }
    let transformed = super::form::active(actor);
    Ok(Some(NormalActionOverride {
        packet: if transformed { FIRST_ULTRA } else { FIRST },
        role: None,
        timing: Some((
            lead.checked_add(if transformed { 899_451 } else { 898_334 })
                .ok_or("Chaos hold recovery overflow")?,
            lead.checked_add(if transformed { 167_196 } else { 166_691 })
                .ok_or("Chaos hold contact overflow")?,
        )),
    }))
}

pub(super) fn on_cast(ctx: &mut CastContext<'_>) -> Result<bool, String> {
    let Some(packet) = ctx
        .packet_metadata
        .map(|packet| packet.damage_effect_id.as_str())
    else {
        return Ok(false);
    };
    if !matches!(packet, FIRST | FIRST_ULTRA) {
        return Ok(false);
    }
    let input = ctx
        .request
        .hold_inputs
        .get(&ctx.command_index)
        .ok_or("Chaos Verdict hold missing")?;
    let transformed = packet == FIRST_ULTRA;
    let coordinate = crate::simulation::inputs::normal_coordinate(ctx.config, ABILITY)?;
    ctx.scope_primary_capped_aoe_group(packet, super::grouped::TARGET_CAP)?;
    ctx.schedule_native_capped_aoe_packet(packet, ctx.hit_time_us, super::grouped::TARGET_CAP)?;
    let state = ctx.actor.character.chaos_mut()?;
    state.normal_stage = 0;
    state.normal_started_us = None;
    state.entry_normal_ready = false;
    state.verdict = Some(Pending {
        command: ctx.command_index,
        transformed,
        coordinate,
    });
    let lead = if super::clock::cancel::combo(ctx.actor, ctx.time_us, input.duration_us)?.is_some()
    {
        0
    } else {
        input.duration_us
    };
    super::clock::verdict::start(ctx, transformed, lead)?;
    Ok(true)
}

pub(super) fn prepare_read(
    ctx: &mut CallbackContext<'_>,
    owner: usize,
    command: usize,
    progress: u64,
) -> Result<(), String> {
    if ctx.state.actors[owner].hp == 0
        || !ctx.state.actors[owner]
            .character
            .chaos_mut()?
            .verdict
            .as_ref()
            .is_some_and(|pending| pending.command == command)
    {
        return Ok(());
    }
    crate::runtime_api::defer_current_admissions(ctx.queue, ctx.state.current_time_us);
    crate::runtime_api::increment_sequence(ctx.sequence)?;
    ctx.queue.push(ScheduledGameEvent {
        time_us: ctx.state.current_time_us,
        priority: ntesim_core::execution::CausalPriority::ProcCallback,
        seq: *ctx.sequence,
        data: GameEventData::Content(crate::callbacks::ContentEvent::Chaos(
            super::events::Event::VerdictCommit {
                owner,
                command,
                progress,
            },
        )),
    });
    Ok(())
}

pub(super) fn read(
    ctx: &mut CallbackContext<'_>,
    owner: usize,
    command: usize,
) -> Result<(), String> {
    if ctx.state.actors[owner].hp == 0 {
        return Ok(());
    }
    let state = ctx.state.actors[owner].character.chaos_mut()?;
    let Some(pending) = state
        .verdict
        .as_ref()
        .filter(|pending| pending.command == command)
        .cloned()
    else {
        return Ok(());
    };
    let full = state
        .crime
        .as_ref()
        .ok_or("Chaos Verdict Crime missing")?
        .current()
        == ExactFraction::new(1000, 1)?;
    if full {
        launch(ctx, owner, pending)?;
    }
    ctx.state.actors[owner].character.chaos_mut()?.verdict = None;
    ctx.trace.detail(|| crate::simulation::GameEventReceipt {
        time_us: ctx.state.current_time_us,
        phase: "ProcCallback".into(),
        event_kind: "chaos_verdict_read".into(),
        active_actor: ctx.state.active_actor_index,
        hit_index: None,
        from_actor: Some(owner),
        to_actor: Some(owner),
        energy_change: None,
        energy_fanout: None,
        data: Some(crate::simulation::GameEventPayload {
            command_index: Some(command),
            full: Some(full),
            ..Default::default()
        }),
    });
    Ok(())
}

fn launch(ctx: &mut CallbackContext<'_>, owner: usize, pending: Pending) -> Result<(), String> {
    let effect = if pending.transformed {
        FULL_ULTRA
    } else {
        FULL
    };
    let config = &ctx.request.actors[owner];
    let (atk_rate, scaling_stat) = crate::simulation::inputs::coefficient(
        ctx.request,
        config,
        ABILITY,
        effect,
        pending.coordinate,
    )?;
    let base = crate::simulation::metadata::resolve_requested_action_packet(
        &ctx.request.content_id,
        ntesim_data::skill_levels::frozen::tables(),
        &config.character_id,
        ABILITY,
        effect,
        None,
    )?;
    let offsets = [
        65_847,
        if pending.transformed {
            431_182
        } else {
            466_857
        },
    ];
    let aimed = ctx.request.aim_target(pending.command);
    let recipients = std::iter::once(aimed)
        .chain((0..ctx.state.targets.len()).filter(|&index| index != aimed))
        .filter(|&index| ctx.state.targets[index].hp_current > 0)
        .take(super::grouped::TARGET_CAP);
    let mut groups = BTreeMap::new();
    let mut events = Vec::new();
    for offset in offsets {
        let time_us = ctx
            .state
            .current_time_us
            .checked_add(offset)
            .ok_or("Chaos full Verdict contact overflow")?;
        let group = crate::runtime_api::next_packet_group(owner, &mut ctx.state.actors[owner])?;
        groups.insert(group.clone(), offset);
        let mut metadata = base.clone();
        metadata.binding.energy_group_id = Some(group);
        for target_index in recipients.clone() {
            crate::runtime_api::increment_sequence(ctx.sequence)?;
            events.push(ScheduledGameEvent {
                time_us,
                priority: ntesim_core::execution::CausalPriority::HitDelivery,
                seq: *ctx.sequence,
                data: GameEventData::HitDelivery {
                    command_index: pending.command,
                    actor_index: owner,
                    target_index,
                    ability_id: ABILITY.into(),
                    damage_effect_id: effect.into(),
                    atk_rate,
                    scaling_stat,
                    metadata: std::sync::Arc::new(metadata.clone()),
                },
            });
        }
    }
    let pool = ctx.state.actors[owner]
        .character
        .chaos_mut()?
        .crime
        .as_mut()
        .ok_or("Chaos full Verdict Crime missing")?;
    pool.spend_up_to(ExactFraction::new(1000, 1)?)?;
    ctx.queue.extend(events);
    super::clock::verdict::launch(ctx, owner, pending.command, pending.transformed, groups)
}

pub(crate) fn recovery_override(
    actor: &ActorRuntime,
    input: crate::simulation::GameHoldInput,
    now: u64,
) -> Result<Option<u64>, String> {
    if input.duration_us == 0 {
        return Ok(None);
    }
    let combo = super::clock::cancel::combo(actor, now, input.duration_us)?;
    // A neutral Verdict needs ordinary recovery. Falling through to the
    // next tap's Normal gate would admit a hold before its lead-in can start.
    Ok(combo.or((input.duration_us >= NEUTRAL_HOLD_US).then_some(actor.locked_until_us)))
}
