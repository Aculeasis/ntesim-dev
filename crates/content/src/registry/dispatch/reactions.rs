use super::*;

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
        .find_map(|(config, _)| lookup_kit(&config.character_id)?.hexed_modifiers())
}

pub(crate) fn support_charge_actor(
    config: &GameActorConfig,
    actors: &[ActorRuntime],
    actor: usize,
    command: usize,
    packet: &PacketMetadata,
) -> Result<Option<usize>, String> {
    lookup_kit(&config.character_id).map_or(Ok(None), |kit| {
        kit.support_charge_actor(config, actors, actor, command, packet)
    })
}

pub(crate) fn scorch_enhancement(
    request: &crate::simulation::GameScenarioRequest,
    state: &crate::simulation::state::GameSimulatorState,
) -> Result<Option<crate::runtime_api::ScorchEnhancement>, String> {
    crate::characters::zankou::scorch::policy(request, state)
}

pub(crate) fn stain_enhancement(
    request: &crate::simulation::GameScenarioRequest,
    state: &crate::simulation::state::GameSimulatorState,
) -> Result<Option<crate::runtime_api::StainEnhancement>, String> {
    crate::characters::blackbird::stain::policy(request, state)
}

pub(crate) fn remora_enhancement(
    request: &crate::simulation::GameScenarioRequest,
    state: &crate::simulation::state::GameSimulatorState,
) -> Result<Option<crate::runtime_api::RemoraEnhancement>, String> {
    crate::characters::hathor::remora::policy(request, state)
}

pub(crate) fn charge_reaction_bonus(request: &GameScenarioRequest) -> Result<u64, String> {
    crate::characters::chiz::passives::charge_bonus(request)
}

pub(crate) fn charge_reaction_override(
    request: &GameScenarioRequest,
    state: &mut crate::simulation::state::GameSimulatorState,
) -> Result<Option<u64>, String> {
    crate::characters::edgar::effects::charge(request, state)
}

pub(crate) fn on_charge_grant(
    ctx: &mut crate::runtime_api::CallbackContext<'_>,
    recipient: usize,
) -> Result<(), String> {
    crate::characters::zero::callback::on_charge_grant(ctx, recipient)
}

pub(crate) fn on_charge_reaction(
    ctx: &mut crate::runtime_api::CallbackContext<'_>,
    recipient: usize,
    snapshot_command: usize,
    raw: u64,
) -> Result<(), String> {
    crate::characters::shinku::passive::on_charge_reaction(ctx, recipient, snapshot_command, raw)
}

pub(crate) fn on_active_actor_energy_gain(
    ctx: &mut crate::runtime_api::CallbackContext<'_>,
    recipient: usize,
) -> Result<(), String> {
    crate::characters::elyms::passive::on_active_actor_energy_gain(ctx, recipient)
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

pub(crate) fn validate_remora_extensions(
    request: &crate::simulation::GameScenarioRequest,
    state: &crate::simulation::state::GameSimulatorState,
) -> Result<(), String> {
    crate::characters::chaos::remora::validate(request, state)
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
pub(crate) fn on_remora_removed(
    ctx: &mut crate::runtime_api::CallbackContext<'_>,
    target: usize,
    generation: u64,
    elapsed: u64,
    command: usize,
) -> Result<(), String> {
    crate::characters::chaos::remora::removed(ctx, target, generation, elapsed, command)
}
pub(crate) fn has_remora_listener(
    state: &crate::simulation::state::GameSimulatorState,
    target: usize,
    generation: u64,
) -> bool {
    crate::characters::chaos::remora::has_listener(state, target, generation)
}

pub(crate) fn scorch_dot_eligible(
    request: &crate::simulation::GameScenarioRequest,
    state: &crate::simulation::state::GameSimulatorState,
    owner_actor_index: usize,
    damage_effect_id: &str,
    semantic_tags: &std::collections::BTreeSet<String>,
) -> bool {
    crate::characters::zankou::scorch::dot_eligible(
        request,
        state,
        owner_actor_index,
        damage_effect_id,
        semantic_tags,
    )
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
    actor: usize,
    target: usize,
    command: usize,
    metadata: &crate::simulation::metadata::ActionPacketMetadata,
    applied_hp: u64,
) -> Result<(), String> {
    crate::characters::blackbird::nova::observe(
        request, state, target, command, metadata, applied_hp,
    )?;
    crate::characters::jiuyuan::pact::observe_damage(
        &mut state.actors[actor],
        target,
        &metadata.packet.damage_effect_id,
        applied_hp,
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
        if let Some(kit) = lookup_kit(&ctx.request.actors[owner].character_id)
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

pub(crate) fn on_blossom_pistil_hit(
    ctx: &mut crate::runtime_api::CallbackContext<'_>,
    hits: &[crate::simulation::hit_history::SettledHit],
    hit_index: usize,
    target_index: usize,
) -> Result<(), String> {
    crate::characters::jiuyuan::pact::on_pistil_hit(ctx, hits, hit_index, target_index)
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
    request: &GameScenarioRequest,
    state: &crate::simulation::state::GameSimulatorState,
    target: usize,
    now: u64,
) -> Result<u32, String> {
    request
        .actors
        .iter()
        .zip(&state.actors)
        .filter(|(_, actor)| actor.hp > 0)
        .try_fold(0u32, |count, (config, actor)| {
            let stacks = lookup_kit(&config.character_id)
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
    Adler(usize),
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
            Self::Adler(owner) => crate::characters::adler::skill::spread_train(ctx, owner),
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
