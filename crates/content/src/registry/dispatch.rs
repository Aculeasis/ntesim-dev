mod combat;
mod incoming;
mod inputs;
mod reactions;
pub(crate) use combat::*;
pub(crate) use incoming::*;
pub(crate) use inputs::*;
pub(crate) use reactions::*;

/// The selected probability can differ from the checked source sentinel.
pub(crate) use crate::characters::chiz::pressed::fixed_crit_encoding;
pub(crate) use crate::characters::hathor::gaze::contact as observe_dummy_contact;
pub(crate) use crate::characters::hathor::gaze::observe as observe_dummy_combat;

use super::lookup_kit;
use super::traits::CharacterKit;
use crate::runtime_api::{
    ActorHitContext, BreakModifiers, CastContext, DamageContext, DamageSourceContext, HitModifiers,
    RecipientContext,
};
use crate::simulation::metadata::{ActionCategory, ActionPacketMetadata, PacketMetadata};
use crate::simulation::state::{ActorRuntime, GameSimulatorState};
use crate::simulation::{ExactFraction, GameActorConfig, GameScenarioRequest};
use ntesim_data::reaction_values::ReactionResult;
use std::sync::Arc;

pub(crate) fn static_hp(
    character: &str,
    awakening: &ntesim_data::AwakeningSelection,
) -> Option<crate::build::CharacterStaticHp> {
    lookup_kit(character).and_then(|kit| kit.static_hp(awakening))
}

pub(crate) fn skill_gear_trigger_on_finish(
    request: &GameScenarioRequest,
    config: &GameActorConfig,
) -> bool {
    lookup_kit(&config.character_id).is_some_and(|kit| kit.skill_gear_trigger_on_finish(request))
}

pub(crate) fn on_cast(ctx: &mut CastContext<'_>) -> Result<(), String> {
    let Some(kit) = lookup_kit(&ctx.config.character_id) else {
        return Ok(());
    };
    if let Some(profile) = kit.single_packet_support_for(ctx.request)
        && ctx.ability_id == profile.entry.ability_id
        && matches!(
            ctx.request.actions.get(ctx.command_index),
            Some(crate::simulation::GameActionCommand::SwitchActor { .. })
        )
    {
        ctx.scope_primary_capped_aoe_group(profile.entry.damage_effect_id, profile.target_cap)?;
        ctx.actor.single_support_contact = Some(ctx.command_index);
        if ctx.actor_index == ctx.active_actor_index {
            ctx.actor.single_support_start_us = Some(ctx.time_us);
            ctx.actor.switch_action_locked_until_us = ctx
                .time_us
                .checked_add(profile.switch_gate_us)
                .ok_or("Support switch gate overflow")?;
        }
    }
    kit.on_cast(ctx)
}

pub(crate) fn cooldown_override(
    config: &GameActorConfig,
    actor: &ActorRuntime,
    ability_id: &str,
    damage_effect_id: &str,
) -> Option<u64> {
    lookup_kit(&config.character_id)?.cooldown_override(actor, ability_id, damage_effect_id)
}

pub(crate) fn reads_owned_status_counts(actor: &ActorRuntime) -> bool {
    actor
        .character
        .kit()
        .is_some_and(CharacterKit::reads_owned_status_counts)
}

pub(crate) fn preserves_cooldown(
    config: &GameActorConfig,
    ability_id: &str,
    damage_effect_id: &str,
) -> bool {
    lookup_kit(&config.character_id)
        .is_some_and(|kit| kit.preserves_cooldown(ability_id, damage_effect_id))
}

pub(crate) fn utility_invocation(
    config: &GameActorConfig,
    actor: &ActorRuntime,
    ability: &str,
    now: u64,
) -> Option<crate::runtime_api::UtilityInvocation> {
    lookup_kit(&config.character_id).and_then(|kit| kit.utility_invocation(actor, ability, now))
}

pub(crate) fn source_ability<'a>(
    request: &GameScenarioRequest,
    config: &GameActorConfig,
    actor: &ActorRuntime,
    template: &'a crate::simulation::GameActionCommand,
    timestamp_us: u64,
) -> Result<Option<crate::runtime_api::SourceAbility<'a>>, String> {
    let Some(mut selected) = crate::runtime_api::SourceAbility::from_command(template) else {
        return Ok(None);
    };
    selected.timestamp_us = timestamp_us;
    if let Some(kit) = lookup_kit(&config.character_id) {
        kit.select_source_ability(request, actor, &mut selected)?;
    }
    Ok(Some(selected))
}

pub(crate) fn source_command(
    request: &GameScenarioRequest,
    config: &GameActorConfig,
    actor: &ActorRuntime,
    template: &crate::simulation::GameActionCommand,
    timestamp_us: u64,
) -> Result<crate::simulation::GameActionCommand, String> {
    if let Some(selected) = source_ability(request, config, actor, template, timestamp_us)? {
        return Ok(selected.into_command());
    }
    let mut command = template.clone();
    command.set_timestamp_us(timestamp_us);
    Ok(command)
}

pub(crate) fn entry_action(
    request: &GameScenarioRequest,
    state: &crate::simulation::state::GameSimulatorState,
    old: usize,
    new: usize,
    qualified_support: bool,
) -> Result<Option<crate::runtime_api::OwnerEntryAction>, String> {
    lookup_kit(&request.actors[new].character_id).map_or(Ok(None), |kit| {
        kit.entry_action(request, state, old, new, qualified_support)
    })
}

pub(crate) fn initialize_actor(
    config: &GameActorConfig,
    actor: &mut crate::simulation::state::ActorRuntime,
    request: &GameScenarioRequest,
) -> Result<(), String> {
    lookup_kit(&config.character_id).map_or(Ok(()), |kit| kit.initialize(request, config, actor))
}
pub(crate) fn initialize_team_effect(
    config: &GameActorConfig,
    actor_index: usize,
    buffs: &mut ntesim_core::buffs::dispatch::BuffManager,
    request: &crate::simulation::GameScenarioRequest,
) -> Result<(), String> {
    crate::characters::zankou::passives::initialize_team(config, actor_index, buffs, request)?;
    crate::characters::zankou::modifiers::initialize(config, actor_index, buffs)?;
    crate::characters::adler::righteous_heart::initialize_team(
        config,
        actor_index,
        buffs,
        request,
    )?;
    crate::characters::iroi::awakenings::initialize_team_effect(config, actor_index, buffs)
}

pub(crate) fn observe_party_hit(
    ctx: &mut crate::runtime_api::CallbackContext<'_>,
    hit_index: usize,
    hits: &[crate::simulation::hit_history::SettledHit],
    packet_group: Option<&str>,
) -> Result<(), String> {
    for owner in 0..ctx.request.actors.len() {
        if let Some(kit) = ctx.state.actors[owner].character.kit() {
            kit.observe_party_hit(ctx, owner, hit_index, hits, packet_group)?;
        }
    }
    Ok(())
}

pub(crate) fn observe_cycle_hit(
    ctx: &mut crate::runtime_api::CallbackContext<'_>,
    hit_index: usize,
    hits: &[crate::simulation::hit_history::SettledHit],
) -> Result<(), String> {
    for owner in 0..ctx.request.actors.len() {
        if let Some(kit) = ctx.state.actors[owner].character.kit() {
            kit.observe_cycle_hit(ctx, owner, hit_index, hits)?;
        }
    }
    Ok(())
}

pub(crate) fn on_actor_defeated(
    ctx: &mut crate::runtime_api::CallbackContext<'_>,
    actor: usize,
) -> Result<(), String> {
    crate::simulation::pause::cancel_cinematic(ctx.state, ctx.queue, actor, None)?;
    crate::weapons::dotted_horizon::on_defeat(ctx.state, actor);
    crate::weapons::bit_game::clear_effects(ctx, actor);
    ctx.state.buffs.remove_owned_buff(
        crate::weapons::lone_pawn::BUFF_ID,
        crate::weapons::lone_pawn::WEAPON_ID,
        actor,
    );
    ctx.state.actors[actor].equipment.police_rat.on_defeat();
    if let Some(kit) = ctx.state.actors[actor].character.kit() {
        kit.on_defeat(&mut ctx.state.actors[actor]);
        kit.on_field_exit(ctx, actor, false)?;
    }
    crate::characters::jiuyuan::pact::on_defeat(ctx, actor)?;
    crate::characters::hathor::power::defeat(ctx, actor)?;
    crate::characters::hathor::gaze::defeat(ctx, actor)?;
    crate::characters::hotori::timepiece::defeat(ctx, actor)?;
    crate::simulation::reactions::discard_unobserved_remora_deadlines(ctx);
    crate::characters::haniel::hootie::on_defeat(ctx, actor)
}

pub(crate) fn on_field_entry(
    ctx: &mut crate::runtime_api::CallbackContext<'_>,
    actor: usize,
    trigger: crate::simulation::GameCausalTrigger,
) -> Result<(), String> {
    for owner in 0..ctx.request.actors.len() {
        if let Some(kit) = ctx.state.actors[owner].character.kit() {
            kit.before_field_entry(ctx, owner, actor)?;
        }
    }
    if let Some(kit) = ctx.state.actors[actor].character.kit() {
        kit.on_field_entry(ctx, actor)?;
    }
    for owner in 0..ctx.request.actors.len() {
        if let Some(kit) = ctx.state.actors[owner].character.kit() {
            kit.on_party_entry(ctx, owner, actor, trigger)?;
        }
    }
    Ok(())
}

pub(crate) fn observes_vitals(request: &GameScenarioRequest) -> bool {
    request.actors.iter().any(|config| {
        lookup_kit(&config.character_id).is_some_and(|kit| kit.observes_vitals(request, config))
    })
}

pub(crate) fn on_vitals_changed(
    ctx: &mut crate::runtime_api::CallbackContext<'_>,
    changes: &[crate::simulation::vitals::HpChange],
    trigger: crate::simulation::GameCausalTrigger,
) -> Result<(), String> {
    for owner in 0..ctx.request.actors.len() {
        if let Some(kit) = ctx.state.actors[owner].character.kit() {
            if changes
                .iter()
                .any(|change| change.actor_index == owner && change.before == 0 && change.after > 0)
            {
                kit.on_revive(ctx, owner)?;
            }
            kit.on_vitals_changed(ctx, owner, changes, trigger)?;
        }
    }
    Ok(())
}

pub(crate) fn on_connected_packet(
    ctx: &mut crate::runtime_api::CallbackContext<'_>,
    key: usize,
    hit: &crate::simulation::hit_history::ConnectedHit<'_>,
) -> Result<(), String> {
    ctx.state.actors[hit.hit.actor_index]
        .character
        .kit()
        .map_or(Ok(()), |kit| kit.on_connected_packet(ctx, key, hit))
}

pub(crate) fn source_atk_percent(
    request: &GameScenarioRequest,
    config: &GameActorConfig,
    actor: &ActorRuntime,
    now: u64,
    world: u64,
) -> Result<ExactFraction, String> {
    actor
        .character
        .kit()
        .map_or(ExactFraction::new(0, 1), |kit| {
            kit.source_atk_percent(request, config, actor, now, world)
        })
}

pub(crate) fn on_field_exit(
    ctx: &mut crate::runtime_api::CallbackContext<'_>,
    actor: usize,
    continue_redirect: bool,
) -> Result<(), String> {
    ctx.state.actors[actor].aiming = false;
    ctx.state.actors[actor].character.reset_normal_chain();
    ctx.state.actors[actor]
        .character
        .kit()
        .map_or(Ok(()), |kit| {
            kit.on_field_exit(ctx, actor, continue_redirect)
        })
}

pub(crate) fn write_resource_summaries(
    actor: &ActorRuntime,
    now_us: u64,
    resources: &mut crate::characters::ResourceSummaries,
    fractional: &mut crate::characters::FractionalSummaries,
) -> Result<(), String> {
    if let Some(state) = actor.character.owner_state() {
        state.resources(resources);
        state.fractional_resources(now_us, fractional)?;
    } else {
        resources.clear();
        fractional.clear();
    }
    Ok(())
}

pub fn primary_packet(character_id: &str, ability: &str) -> Option<&'static str> {
    lookup_kit(character_id).and_then(|kit| kit.primary_packet(ability))
}

/// Initialize content-owned world timers after the shared event queue exists.
pub(crate) fn initialize_combat(
    ctx: &mut crate::runtime_api::CallbackContext<'_>,
) -> Result<(), String> {
    crate::characters::zankou::combat_passives::initialize(ctx)?;
    crate::characters::hathor::gaze::initialize(ctx)?;
    crate::characters::mint::clock::tenacity::initialize(ctx)?;
    for owner in 0..ctx.request.actors.len() {
        if let Some(kit) = ctx.state.actors[owner].character.kit() {
            kit.initialize_combat(ctx, owner)?;
        }
    }
    Ok(())
}

pub(crate) fn observe_team_direct_hit(
    ctx: &mut crate::runtime_api::CallbackContext<'_>,
    command_index: usize,
    actor: usize,
    target: usize,
    metadata: &crate::simulation::metadata::ActionPacketMetadata,
) -> Result<(), String> {
    crate::characters::nitsa::allies::observe_throw_contact(ctx, actor, command_index, metadata)?;
    crate::characters::haniel::hootie::observe(ctx, command_index, actor, target, metadata)
}
