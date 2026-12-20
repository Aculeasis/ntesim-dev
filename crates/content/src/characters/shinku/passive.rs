use super::events::Event;
use super::parameters::PARAMETERS;
use super::timing::Montage;
use crate::callbacks::ContentEvent;
use crate::runtime_api::{ActorHitContext, CallbackContext, CastContext};
use crate::simulation::energy::EnergySnapshot;
use crate::simulation::events::{GameEventData, HitPacket, ScheduledGameEvent};
use crate::simulation::metadata::{
    ActionCategory, ActionMetadata, ActionPacketBindingKind, InputActionRole, MetadataProvenance,
    PrimaryActionSlot,
};
use crate::simulation::state::TimedBuffDeclaration;
use crate::simulation::{ExactFraction, GameEnergySource, GameEventPayload, GameEventReceipt};
use ntesim_core::buffs::dispatch::{
    BuffManager, BuffRecipient, BuffStackingScope, DecayPolicy, RefreshPolicy,
};
use ntesim_core::execution::CausalPriority;
use std::collections::{BTreeMap, BTreeSet};

pub(crate) const LONE_STRIDE_ATK_BUFF_ID: &str = "shinku.lone_stride_atk";
pub(crate) const A5_DEF_BUFF_ID: &str = "shinku.a5_def";

#[cfg(test)]
fn passive1_unlocked(config: &crate::simulation::GameActorConfig) -> Result<bool, String> {
    let tier = ntesim_data::skill_levels::breakthrough(
        &config.character_id,
        config.character_level,
        config.character_max_level,
    )?;
    Ok(tier >= u32::from(PARAMETERS.passive1_min_breakthrough))
}

fn watch_stack_cap(config: &crate::simulation::GameActorConfig) -> u32 {
    if config.awakening.has_effect(4) {
        PARAMETERS.watch_a4_max_stacks
    } else {
        PARAMETERS.watch_max_stacks
    }
}

pub(crate) fn set_menacing_gaze(
    config: &crate::simulation::GameActorConfig,
    actor: &mut crate::simulation::state::ActorRuntime,
    on_field: bool,
    stacks: u64,
) -> Result<(), String> {
    if !on_field && !config.awakening.has_effect(3) {
        return Err("Setting Menacing Gaze requires A3 while Shinku is off-field.".into());
    }
    let cap = watch_stack_cap(config);
    let stacks = u32::try_from(stacks)
        .ok()
        .filter(|stacks| *stacks <= cap)
        .ok_or_else(|| format!("Menacing Gaze requires stacks from 0 through {cap}."))?;
    actor.character.shinku_mut()?.watch_stacks = stacks;
    Ok(())
}

fn schedule_watch_start(
    queue: &mut crate::simulation::timer_queue::EventQueue,
    sequence: &mut u64,
    state: &mut super::awakenings::State,
    owner: usize,
    now_us: u64,
    idle_us: u64,
) -> Result<(), String> {
    state.watch_generation = state.watch_generation.wrapping_add(1);
    let generation = state.watch_generation;
    state.menacing_gaze_active = idle_us >= PARAMETERS.watch_unattack_us;
    if state.menacing_gaze_active {
        // Skip missed grants, including a tick exactly at entry. The phase survives the cap.
        let phase = (idle_us - PARAMETERS.watch_unattack_us) % PARAMETERS.watch_tick_us;
        return schedule_watch_tick(
            queue,
            sequence,
            owner,
            generation,
            now_us
                .checked_add(PARAMETERS.watch_tick_us - phase)
                .ok_or("Shinku Watch tick deadline overflow")?,
        );
    }
    crate::runtime_api::increment_sequence(sequence)?;
    queue.push(ScheduledGameEvent {
        time_us: now_us
            .checked_add(PARAMETERS.watch_unattack_us - idle_us)
            .ok_or("Shinku Watch start deadline overflow")?,
        priority: CausalPriority::BuffTickOrExpiry,
        seq: *sequence,
        data: GameEventData::Content(ContentEvent::Shinku(Event::WatchStart {
            owner,
            generation,
        })),
    });
    Ok(())
}

fn schedule_watch_tick(
    queue: &mut crate::simulation::timer_queue::EventQueue,
    sequence: &mut u64,
    owner: usize,
    generation: u64,
    at_us: u64,
) -> Result<(), String> {
    crate::runtime_api::increment_sequence(sequence)?;
    queue.push(ScheduledGameEvent {
        time_us: at_us,
        priority: CausalPriority::BuffTickOrExpiry,
        seq: *sequence,
        data: GameEventData::Content(ContentEvent::Shinku(Event::WatchTick { owner, generation })),
    });
    Ok(())
}

pub(crate) fn initialize_combat(ctx: &mut CallbackContext<'_>, owner: usize) -> Result<(), String> {
    if ctx.state.actors[owner].hp == 0 {
        return Ok(());
    }
    let has_a3 = ctx.request.actors[owner].awakening.has_effect(3);
    if ctx.state.active_actor_index == owner || has_a3 {
        let now = ctx.state.current_time_us;
        let state = ctx.state.actors[owner].character.shinku_mut()?;
        schedule_watch_start(ctx.queue, ctx.sequence, state, owner, now, 0)?;
    }
    Ok(())
}

pub(crate) fn on_field_entry(ctx: &mut CallbackContext<'_>, owner: usize) -> Result<(), String> {
    if ctx.state.actors[owner].hp == 0 || ctx.request.actors[owner].awakening.has_effect(3) {
        return Ok(());
    }
    let now = ctx.state.current_time_us;
    let state = ctx.state.actors[owner].character.shinku_mut()?;
    let idle_us = ctx.state.mode_clock.relative_us() - state.watch_idle_since_world_us;
    schedule_watch_start(ctx.queue, ctx.sequence, state, owner, now, idle_us)
}

pub(crate) fn on_field_exit(
    ctx: &mut CallbackContext<'_>,
    owner: usize,
    continue_redirect: bool,
) -> Result<(), String> {
    // Defeat removes the pending cue permanently, even if Ivory revives Shinku
    // before its deadline. A living owner's cue survives an ordinary swap.
    if ctx.state.actors[owner].hp == 0 {
        ctx.queue.retain_raw(|_, event| {
            !matches!(
                &event.data,
                GameEventData::Content(ContentEvent::Shinku(Event::LoneStride {
                    owner: source, ..
                })) if *source == owner
            )
        });
    }
    let has_a3 = ctx.request.actors[owner].awakening.has_effect(3);
    remove_a5_def_buff(&mut ctx.state.buffs, owner);
    let state = ctx.state.actors[owner].character.shinku_mut()?;
    state.action = state.action.filter(|action| {
        continue_redirect && matches!(action.montage, Montage::Skill { rage: false })
    });
    state.surging_crimson_until_us = 0;
    state.scarlet_descent_casts = 0;
    state.crimson_judgment_stacks = 0;
    if let Some(pool) = &mut state.fading_reason {
        let max = ExactFraction::new(PARAMETERS.fading_reason_max.into(), 1)?;
        pool.spend_up_to(max)?;
    }
    if !has_a3 {
        state.menacing_gaze_active = false;
        state.watch_stacks = 0;
        state.watch_generation = state.watch_generation.wrapping_add(1);
    }
    Ok(())
}

pub(crate) fn on_attack_cast(ctx: &mut CastContext<'_>) -> Result<(), String> {
    let actor = ctx.actor_index;
    let state = ctx.actor.character.shinku_mut()?;
    state.watch_idle_since_world_us = ctx.world_time_us;
    schedule_watch_start(ctx.queue, ctx.sequence, state, actor, ctx.time_us, 0)
}

pub(crate) fn on_critical_dodge(ctx: &mut CastContext<'_>) -> Result<(), String> {
    if ctx.config.character_id != super::CHARACTER_ID {
        return Ok(());
    }
    let cap = watch_stack_cap(ctx.config);
    let state = ctx.actor.character.shinku_mut()?;
    if state.menacing_gaze_active {
        state.watch_stacks = state.watch_stacks.saturating_add(1).min(cap);
    }
    Ok(())
}

pub(crate) fn on_watch_start(
    ctx: &mut CallbackContext<'_>,
    owner: usize,
    generation: u64,
) -> Result<(), String> {
    if ctx.state.actors[owner].hp == 0 {
        return Ok(());
    }
    let has_a3 = ctx.request.actors[owner].awakening.has_effect(3);
    if ctx.state.active_actor_index != owner && !has_a3 {
        return Ok(());
    }
    let now = ctx.state.current_time_us;
    let state = ctx.state.actors[owner].character.shinku_mut()?;
    if state.watch_generation != generation {
        return Ok(());
    }
    state.menacing_gaze_active = true;
    schedule_watch_tick(
        ctx.queue,
        ctx.sequence,
        owner,
        generation,
        now.checked_add(PARAMETERS.watch_tick_us)
            .ok_or("Shinku Watch tick deadline overflow")?,
    )
}

pub(crate) fn on_watch_tick(
    ctx: &mut CallbackContext<'_>,
    owner: usize,
    generation: u64,
) -> Result<(), String> {
    if ctx.state.actors[owner].hp == 0 {
        return Ok(());
    }
    let has_a3 = ctx.request.actors[owner].awakening.has_effect(3);
    if ctx.state.active_actor_index != owner && !has_a3 {
        return Ok(());
    }
    let cap = watch_stack_cap(&ctx.request.actors[owner]);
    let now = ctx.state.current_time_us;
    let state = ctx.state.actors[owner].character.shinku_mut()?;
    if !state.menacing_gaze_active || state.watch_generation != generation {
        return Ok(());
    }
    state.watch_stacks = state.watch_stacks.saturating_add(1).min(cap);
    if state.watch_stacks < cap {
        schedule_watch_tick(
            ctx.queue,
            ctx.sequence,
            owner,
            generation,
            now.checked_add(PARAMETERS.watch_tick_us)
                .ok_or("Shinku Watch tick deadline overflow")?,
        )?;
    }
    Ok(())
}

pub(crate) fn apply_a5_def_buff(
    buffs: &mut BuffManager,
    actor_index: usize,
    world_now_us: u64,
    duration_us: u64,
) -> Result<(), String> {
    crate::simulation::state::apply_timed_buff(
        buffs,
        TimedBuffDeclaration::reset(
            A5_DEF_BUFF_ID,
            "character:1076",
            BuffRecipient::SelfActor,
            duration_us,
            BuffStackingScope::PerSource,
            BTreeMap::from([("def_percent".into(), PARAMETERS.a5_def_percent)]),
        ),
        actor_index,
        world_now_us,
    )
}

pub(crate) fn remove_a5_def_buff(buffs: &mut BuffManager, actor_index: usize) {
    buffs.remove_owned_buff(A5_DEF_BUFF_ID, "character:1076", actor_index);
}

fn watch_action_metadata() -> std::sync::Arc<ActionMetadata> {
    let provenance = MetadataProvenance::Modeled;
    ActionMetadata {
        categories: BTreeSet::from([ActionCategory::Melee]),
        gameplay_tags: Vec::new(),
        ability_id: "GA_Shinku_Melee".into(),
        native_ability_index: None,
        input_role: Some(InputActionRole::Normal),
        input_role_provenance: Some(provenance.clone()),
        primary_slot: Some(PrimaryActionSlot::Normal),
        source_evidence: None,
        identity_evidence: None,
        provenance,
    }
    .into()
}

pub(crate) fn try_trigger_watch_hits(ctx: &mut ActorHitContext<'_>) -> Result<(), String> {
    if ctx.applied_hp_loss == 0
        || ctx.actor_index != ctx.active_actor_index
        || matches!(
            ctx.damage_effect_id,
            "GE_Player_Shinku_Watch_Damage"
                | "GE_Player_Shinku_WatchEx_Damage"
                | "GE_Player_Shinku_ReactionAOE_Damage"
        )
    {
        return Ok(());
    }
    let stacks = {
        let state = ctx.actor.character.shinku_mut()?;
        if state.watch_stacks == 0 {
            return Ok(());
        }
        let stacks = state.watch_stacks;
        state.watch_stacks = 0;
        stacks
    };

    let coord = crate::simulation::inputs::normal_coordinate(ctx.config, "GA_Shinku_Melee")?;
    let action = watch_action_metadata();

    let emit_watch_packet =
        |ctx: &mut ActorHitContext<'_>, packet_id: &str| -> Result<(), String> {
            let (mut rate, scaling_stat) = crate::simulation::inputs::coefficient(
                ctx.request,
                ctx.config,
                "GA_Shinku_Melee",
                packet_id,
                coord,
            )?;
            // Watch and WatchEx add one base coefficient per consumed stack via CoefModify.
            rate.numerator = rate
                .numerator
                .checked_mul(1 + u64::from(stacks))
                .ok_or("Shinku Watch packet rate overflow")?;
            let mut metadata = crate::simulation::metadata::resolve_packet_for_action(
                &ctx.request.content_id,
                ntesim_data::skill_levels::frozen::tables(),
                &ctx.config.character_id,
                &action,
                packet_id,
            )?;
            metadata.action = ctx.action_metadata.clone();
            metadata.binding.kind = ActionPacketBindingKind::OwnerChild;
            metadata.binding.initiating_ability_id = ctx.action_metadata.ability_id.clone();
            metadata.binding.provenance = Some(MetadataProvenance::Modeled);
            metadata.binding.energy_group_id = Some(crate::runtime_api::next_packet_group(
                ctx.actor_index,
                ctx.actor,
            )?);
            crate::runtime_api::increment_sequence(ctx.sequence)?;
            ctx.queue.push(ScheduledGameEvent {
                time_us: ctx.time_us,
                priority: CausalPriority::HitDelivery,
                seq: *ctx.sequence,
                data: GameEventData::FollowupHit {
                    parent_hit_index: ctx.hit_index,
                    packet: Box::new(HitPacket {
                        command_index: ctx.command_index,
                        actor_index: ctx.actor_index,
                        target_index: ctx.target_index,
                        ability_id: ctx.action_metadata.ability_id.clone(),
                        damage_effect_id: packet_id.into(),
                        atk_rate: rate,
                        scaling_stat,
                        resource_multiplier: stacks,
                        metadata: std::sync::Arc::new(metadata),
                    }),
                },
            });
            Ok(())
        };

    emit_watch_packet(ctx, "GE_Player_Shinku_Watch_Damage")?;
    if ctx.config.awakening.has_effect(4) && stacks == PARAMETERS.watch_a4_max_stacks {
        emit_watch_packet(ctx, "GE_Player_Shinku_WatchEx_Damage")?;
    }
    Ok(())
}

pub(crate) fn on_charge_reaction(
    ctx: &mut CallbackContext<'_>,
    recipient: usize,
    snapshot_command: usize,
    raw: u64,
) -> Result<(), String> {
    // Passive 1 BackChargeMul = 1.0: while any BT >= 2 living Shinku is in the party,
    // all living off-field teammates gain equal Charge reaction energy (with their own CE).
    let back_charge_source = (0..ctx.request.actors.len()).find(|&i| {
        ctx.request.actors[i].character_id == "character:1076"
            && ctx.state.actors[i].hp > 0
            && matches!(
                &ctx.state.actors[i].character,
                crate::characters::RuntimeState::Shinku(s)
                    if s.breakthrough >= PARAMETERS.passive1_min_breakthrough
            )
    });
    if let Some(shinku_owner) = back_charge_source {
        let basis = ExactFraction::new(raw.into(), 1)?;
        for teammate in 0..ctx.state.actors.len() {
            if teammate == recipient
                || ctx.state.actors[teammate].hp == 0
                || ctx.request.actors[teammate].character_id == "character:1076"
            {
                continue;
            }
            if ctx.state.actors[teammate].owner_energy().is_some() {
                crate::characters::hotori::timepiece::grant_charge(
                    ctx,
                    teammate,
                    shinku_owner,
                    raw,
                    None,
                )?;
                continue;
            }
            let actor = &mut ctx.state.actors[teammate];
            let before = EnergySnapshot::capture(actor);
            let gross = actor.grant_energy(raw)?;
            ctx.trace.push(GameEventReceipt {
                time_us: ctx.state.current_time_us,
                phase: "ReactionOrBreak".into(),
                event_kind: "shinku_passive1_back_charge".into(),
                active_actor: recipient,
                hit_index: None,
                from_actor: Some(shinku_owner),
                to_actor: Some(teammate),
                energy_change: Some(before.receipt(
                    actor,
                    GameEnergySource::ReactionCharge,
                    shinku_owner,
                    teammate,
                    Some(basis),
                )?),
                energy_fanout: None,
                data: Some(GameEventPayload {
                    gross: Some(gross),
                    ..Default::default()
                }),
            });
        }
    }

    // Active Shinku (BT >= 2): 1.0s ICD AoE + Lone Stride +5% ATK stack (30s, max 10).
    if ctx.request.actors[recipient].character_id != "character:1076"
        || ctx.state.actors[recipient].hp == 0
    {
        return Ok(());
    }
    let now = ctx.state.current_time_us;
    let should_trigger = {
        let state = ctx.state.actors[recipient].character.shinku_mut()?;
        if state.breakthrough < PARAMETERS.passive1_min_breakthrough
            || now < state.passive1_aoe_icd_until_us
        {
            false
        } else {
            state.passive1_aoe_icd_until_us = now
                .checked_add(PARAMETERS.passive1_aoe_icd_us)
                .ok_or("Shinku Passive 1 AoE ICD overflow")?;
            true
        }
    };
    if !should_trigger {
        return Ok(());
    }

    let mut buff = TimedBuffDeclaration::reset(
        LONE_STRIDE_ATK_BUFF_ID,
        "character:1076",
        BuffRecipient::SelfActor,
        PARAMETERS.passive1_atk_duration_us,
        BuffStackingScope::PerSource,
        BTreeMap::from([("atk_percent".into(), PARAMETERS.passive1_atk_per_stack)]),
    );
    buff.refresh_policy = RefreshPolicy::Reset;
    buff.max_stacks = PARAMETERS.passive1_atk_max_stacks;
    buff.decay_policy = DecayPolicy::AllAtOnce;
    ctx.state.apply_buff(recipient, buff)?;

    // Buff_Shinku_ReactionAOE grants ATK on begin. Its cue applies damage on removal.
    crate::runtime_api::increment_sequence(ctx.sequence)?;
    ctx.queue.push(ScheduledGameEvent {
        time_us: now
            .checked_add(PARAMETERS.passive1_aoe_delay_us)
            .ok_or("Shinku Lone Stride deadline overflow")?,
        priority: CausalPriority::HitDelivery,
        seq: *ctx.sequence,
        data: GameEventData::Content(ContentEvent::Shinku(Event::LoneStride {
            owner: recipient,
            snapshot_command,
        })),
    });
    Ok(())
}

pub(super) fn deliver_lone_stride(
    ctx: &mut CallbackContext<'_>,
    recipient: usize,
    snapshot_command: usize,
) -> Result<(), String> {
    let now = ctx.state.current_time_us;
    let living_targets: Vec<usize> = (0..ctx.state.targets.len())
        .filter(|&t| ctx.state.targets[t].hp_current > 0)
        .take(super::parameters::REACTION_TARGET_CAP)
        .collect();
    if living_targets.is_empty() {
        return Ok(());
    }

    let config = &ctx.request.actors[recipient];
    let coord = crate::simulation::inputs::normal_coordinate(config, "GA_Shinku_Melee")?;
    let (rate, scaling_stat) = crate::simulation::inputs::coefficient(
        ctx.request,
        config,
        "GA_Shinku_Melee",
        "GE_Player_Shinku_ReactionAOE_Damage",
        coord,
    )?;
    let action = watch_action_metadata();
    let mut metadata = crate::simulation::metadata::resolve_packet_for_action(
        &ctx.request.content_id,
        ntesim_data::skill_levels::frozen::tables(),
        &config.character_id,
        &action,
        "GE_Player_Shinku_ReactionAOE_Damage",
    )?;
    metadata.binding.kind = ActionPacketBindingKind::OwnerChild;
    metadata.binding.initiating_ability_id = "GA_Shinku_Melee".into();
    metadata.binding.provenance = Some(MetadataProvenance::Modeled);
    metadata.binding.energy_group_id = Some(crate::runtime_api::next_packet_group(
        recipient,
        &mut ctx.state.actors[recipient],
    )?);

    let trigger = ctx
        .state
        .origins
        .trigger_for(ctx.request, snapshot_command)?;
    let key = ctx.state.origins.register(
        ctx.request,
        crate::simulation::GameAutonomousEventReceipt {
            actor_index: recipient,
            active_actor_index: ctx.state.active_actor_index,
            ability_id: "GA_Shinku_Melee".into(),
            time_us: now,
            trigger,
            recipient_healing: None,
        },
    )?;

    for target in living_targets {
        crate::runtime_api::increment_sequence(ctx.sequence)?;
        ctx.queue.push(ScheduledGameEvent {
            time_us: now,
            priority: CausalPriority::HitDelivery,
            seq: *ctx.sequence,
            data: GameEventData::HitDelivery {
                command_index: key,
                actor_index: recipient,
                target_index: target,
                ability_id: "GA_Shinku_Melee".into(),
                damage_effect_id: "GE_Player_Shinku_ReactionAOE_Damage".into(),
                atk_rate: rate,
                scaling_stat,
                metadata: std::sync::Arc::new(metadata.clone()),
            },
        });
    }
    Ok(())
}

#[cfg(test)]
pub(crate) fn reaction_aoe_eligible(
    request: &crate::simulation::GameScenarioRequest,
    state: &crate::simulation::state::GameSimulatorState,
) -> bool {
    request.actors.iter().enumerate().any(|(i, actor)| {
        actor.character_id == "character:1076"
            && state.actors[i].hp > 0
            && passive1_unlocked(actor).unwrap_or(false)
    })
}
