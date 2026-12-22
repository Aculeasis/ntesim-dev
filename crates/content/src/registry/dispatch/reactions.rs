pub(crate) use crate::characters::blackbird::stain::policy as stain_enhancement;
pub(crate) use crate::characters::chaos::remora::has_listener as has_remora_listener;
pub(crate) use crate::characters::chaos::remora::removed as on_remora_removed;
pub(crate) use crate::characters::chaos::remora::validate as validate_remora_extensions;
pub(crate) use crate::characters::chiz::passives::charge_bonus as charge_reaction_bonus;
pub(crate) use crate::characters::edgar::effects::charge as charge_reaction_override;
pub(crate) use crate::characters::hathor::remora::policy as remora_enhancement;
pub(crate) use crate::characters::jiuyuan::pact::on_pistil_hit as on_blossom_pistil_hit;
pub(crate) use crate::characters::shinku::passive::on_charge_reaction;
pub(crate) use crate::characters::zankou::scorch::dot_eligible as scorch_dot_eligible;
pub(crate) use crate::characters::zankou::scorch::policy as scorch_enhancement;
pub(crate) use crate::characters::zero::callback::on_charge_grant;

use super::*;

pub(crate) fn switch_plan(
    request: &GameScenarioRequest,
    state: &GameSimulatorState,
    incoming: usize,
) -> Result<crate::runtime_api::SwitchPlan, String> {
    use crate::runtime_api::SwitchPlan;
    for (owner, actor) in state.actors.iter().enumerate() {
        let Some(kit) = actor.character.kit() else {
            continue;
        };
        match kit.switch_plan(request, state, owner, incoming)? {
            SwitchPlan::Ordinary => {}
            plan => return Ok(plan),
        }
    }
    Ok(SwitchPlan::Ordinary)
}

pub(crate) fn classify_party_support(
    request: &GameScenarioRequest,
    state: &GameSimulatorState,
    source: usize,
    metadata: &mut Arc<ActionPacketMetadata>,
) {
    if !metadata.action.categories.contains(&ActionCategory::Qte) {
        return;
    }
    let world_time_us = state.mode_clock.relative_us();
    for (owner, (config, runtime)) in request.actors.iter().zip(&state.actors).enumerate() {
        if owner != source
            && runtime.hp > 0
            && let Some(kit) = lookup_kit(&config.character_id)
        {
            kit.classify_ally_support(runtime, world_time_us, metadata);
        }
    }
}

pub(crate) fn hit_reaction(
    request: &GameScenarioRequest,
    state: &GameSimulatorState,
    actor: usize,
    command: usize,
    effect: &str,
) -> Result<Option<(usize, ReactionResult)>, String> {
    lookup_kit(&request.actors[actor].character_id).map_or(Ok(None), |kit| {
        kit.hit_reaction(request, actor, &state.actors[actor], command, effect)
    })
}

pub(crate) fn hexed_modifiers(
    request: &GameScenarioRequest,
    state: &GameSimulatorState,
) -> Option<crate::runtime_api::HexedModifiers> {
    request
        .actors
        .iter()
        .zip(&state.actors)
        .filter(|(_, actor)| actor.hp > 0)
        .find_map(|(config, _)| lookup_kit(&config.character_id)?.hexed_modifiers(config))
}

pub(crate) fn support_charge_actor(
    config: &GameActorConfig,
    actors: &[ActorRuntime],
    actor: usize,
    command: usize,
    packet: &PacketMetadata,
) -> Result<Option<usize>, String> {
    actors[actor].character.kit().map_or(Ok(None), |kit| {
        kit.support_charge_actor(config, actors, actor, command, packet)
    })
}

pub(crate) fn validate_discord_extensions(
    request: &GameScenarioRequest,
    state: &crate::simulation::state::GameSimulatorState,
) -> Result<(), String> {
    crate::characters::daffodil::discord::owner(request, state).map(|_| ())
}

pub(crate) fn on_discord(
    ctx: &mut crate::runtime_api::CallbackContext<'_>,
    source_actor: usize,
    target_index: usize,
    source_command_key: usize,
) -> Result<bool, String> {
    crate::characters::lacrimosa::skill::on_discord(ctx, target_index, source_command_key)?;
    let daffodil_broke = crate::characters::daffodil::discord::on_discord(
        ctx.request,
        ctx.state,
        ctx.queue,
        ctx.sequence,
        ctx.trace,
        source_actor,
        target_index,
    )?;
    Ok(daffodil_broke)
}

pub(crate) fn on_remora_created(
    ctx: &mut crate::runtime_api::CallbackContext<'_>,
    owner_index: usize,
    target: usize,
    generation: u64,
    existing_remaining_us: Option<u64>,
    allow_elyms_retrigger: bool,
) -> Result<bool, String> {
    let armed = crate::characters::chaos::remora::created(
        ctx,
        owner_index,
        target,
        generation,
        existing_remaining_us,
    )?;
    crate::characters::akane::passive::on_remora_applied(
        ctx,
        owner_index,
        target,
        existing_remaining_us,
    )?;
    crate::characters::elyms::passive::on_remora_created(
        ctx,
        owner_index,
        target,
        allow_elyms_retrigger,
    )?;
    Ok(armed)
}

pub(crate) fn blossom_bud_copy_eligible(request: &crate::simulation::GameScenarioRequest) -> bool {
    crate::characters::iroi::bud_copy::iroi_has_b2(request).is_some()
}

pub(crate) fn validate_nova_extensions(
    request: &GameScenarioRequest,
    state: &crate::simulation::state::GameSimulatorState,
    target: usize,
) -> Result<bool, String> {
    crate::characters::haniel::stats::validate_nova(request, state, target)?;
    crate::characters::blackbird::nova::validate(request, state)
}

pub(crate) fn on_nova_created(
    ctx: &mut crate::runtime_api::CallbackContext<'_>,
    target: usize,
    generation: u64,
    command: usize,
    until_us: u64,
    reapply: bool,
) -> Result<(), String> {
    crate::characters::blackbird::nova::create(
        ctx.request,
        ctx.state,
        target,
        generation,
        command,
        until_us,
        reapply,
    )
}

pub(crate) fn observe_applied_hp(
    request: &GameScenarioRequest,
    state: &mut crate::simulation::state::GameSimulatorState,
    original_support: Option<usize>,
    metadata: &crate::simulation::metadata::ActionPacketMetadata,
    hits: &crate::simulation::hit_history::HitHistory,
) -> Result<(), String> {
    let hit = hits.last().ok_or("missing applied hit")?;
    crate::characters::blackbird::nova::observe(
        request,
        state,
        hit.target_index,
        original_support,
        metadata,
        hit.applied_hp_loss,
        hits.companion_damage(),
    )?;
    crate::characters::jiuyuan::pact::observe_damage(
        &mut state.actors[hit.actor_index],
        hit.target_index,
        &metadata.packet.damage_effect_id,
        hit.applied_hp_loss,
        hits.companion_damage(),
    );
    Ok(())
}

pub(crate) fn on_nova_removed(
    ctx: &mut crate::runtime_api::CallbackContext<'_>,
    target_index: usize,
    generation: u64,
    command_index: usize,
    status_ended: bool,
) -> Result<Vec<crate::runtime_api::NovaEndEffect>, String> {
    let mut effects = Vec::new();
    for owner in 0..ctx.request.actors.len() {
        if let Some(kit) = ctx.state.actors[owner].character.kit()
            && let Some(effect) = kit.nova_removed(
                ctx,
                owner,
                target_index,
                generation,
                command_index,
                status_ended,
            )?
        {
            effects.push(effect);
        }
    }
    Ok(effects)
}

pub(crate) fn blossom_emission_profile(
    request: &GameScenarioRequest,
    state: &crate::simulation::state::GameSimulatorState,
) -> Option<crate::runtime_api::BlossomEmissionProfile> {
    request
        .actors
        .iter()
        .zip(&state.actors)
        .find_map(|(config, actor)| {
            lookup_kit(&config.character_id).and_then(|kit| kit.blossom_emission_profile(actor))
        })
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct BlossomBudPolicy {
    pub bud_cap: usize,
    pub num_buds: usize,
}

pub(crate) fn blossom_bud_policy(
    state: &crate::simulation::state::GameSimulatorState,
) -> BlossomBudPolicy {
    state
        .actors
        .iter()
        .filter(|actor| actor.hp > 0)
        .find_map(|actor| actor.character.owner_state()?.blossom_buds())
        .unwrap_or(BlossomBudPolicy {
            bud_cap: crate::simulation::reactions::BLOSSOM_PARTY_BUD_CAP,
            num_buds: 1,
        })
}

/// Sum live owner-managed carriers without coupling the hit pipeline to kits.
pub(crate) fn attached_dot_stacks(
    state: &crate::simulation::state::GameSimulatorState,
    target: usize,
    now: u64,
) -> Result<u32, String> {
    state
        .actors
        .iter()
        .filter(|actor| actor.hp > 0)
        .try_fold(0u32, |count, actor| {
            let stacks = actor
                .character
                .kit()
                .map_or(0, |kit| kit.attached_dot_stacks(actor, target, now));
            count
                .checked_add(stacks)
                .ok_or_else(|| "attached DoT stack count overflow".into())
        })
}

pub(crate) fn active_dot_effects(
    request: &GameScenarioRequest,
    state: &crate::simulation::state::GameSimulatorState,
    target: usize,
    now: u64,
) -> usize {
    request
        .actors
        .iter()
        .zip(&state.actors)
        .fold(0usize, |count, (config, actor)| {
            count.saturating_add(
                lookup_kit(&config.character_id)
                    .map_or(0, |kit| kit.active_dot_effects(actor, target, now)),
            )
        })
}

pub(crate) enum DotSpreadDonor {
    VileAsh(crate::characters::zankou::vile_ash::VileAshApplication),
    Nightmare(crate::characters::lacrimosa::dot::NightmareApplication, u32),
    Adler(crate::characters::adler::skill::Attachment),
}

impl DotSpreadDonor {
    pub(crate) fn spread(
        self,
        ctx: &mut crate::runtime_api::CallbackContext<'_>,
    ) -> Result<(), String> {
        match self {
            Self::VileAsh(application) => {
                crate::characters::zankou::vile_ash::apply(ctx, application)
            }
            Self::Nightmare(application, stacks) => {
                crate::characters::lacrimosa::dot::spread(ctx, application, stacks)
            }
            Self::Adler(train) => crate::characters::adler::skill::spread_train(ctx, train),
        }
    }
}

pub(crate) fn dot_spread_donors(
    request: &GameScenarioRequest,
    state: &crate::simulation::state::GameSimulatorState,
    target: usize,
    now: u64,
) -> Vec<DotSpreadDonor> {
    let mut donors = Vec::new();
    for (owner, (config, actor)) in request.actors.iter().zip(&state.actors).enumerate() {
        if let Some(kit) = lookup_kit(&config.character_id) {
            kit.dot_spread_donors(owner, actor, target, now, &mut donors);
        }
    }
    donors
}

pub(crate) fn on_active_actor_energy_gain(
    ctx: &mut crate::runtime_api::CallbackContext<'_>,
    recipient: usize,
) -> Result<(), String> {
    crate::characters::elyms::passive::on_active_actor_energy_gain(ctx, recipient)
}
