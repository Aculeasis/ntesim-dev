use super::*;

pub(in crate::simulation) const SCORCH_TICK_INTERVAL_US: u64 = 990_000;
pub(in crate::simulation) const SCORCH_DURATION_US: u64 = 15_000_000;
pub(crate) const SCORCH_STATUS_ID: &str = "ntesim.reaction.scorch";

/// Use the owner's current general and DoT crit damage on each tick.
pub(super) fn live_crit_damage(
    ctx: &EventContext<'_>,
    owner: usize,
) -> Result<ExactFraction, String> {
    use crate::runtime_api::{CriticalContext, source_stats};
    let state = &*ctx.state;
    let config = &ctx.request.actors[owner];
    let target_count = state.living_target_count();
    let critical = CriticalContext {
        actor: &state.actors[owner],
        config,
        time_us: state.current_time_us,
        target_count,
        packet: None,
    };
    let team = source_stats::team_stats(ctx.request, state, target_count)?;
    let general = source_stats::general_modifiers(config, state, owner, team)?;
    let buffs = super::super::hit::live_buff_stats(state, owner, &state.buffs)
        .map_err(|error| format!("Scorch source modifiers failed: {error:?}"))?;
    source_stats::crit_damage_bonus(&critical, &buffs.view(), &general, true)
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum Application {
    New,
    Refresh,
    ResonanceRefresh,
    DonorCopy,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct ScorchTickEvent {
    pub target_index: usize,
    pub generation: u64,
}

#[derive(Clone, Debug)]
pub(crate) struct ScorchGeneration {
    /// Tick/expiry identity. Qualified refreshes keep this so the tick phase is
    /// stable, even though each new application can create a fresh Discord.
    pub generation: u64,
    /// Identity of the Scorch application used for pair-keyed Discord dedupe.
    pub discord_generation: u64,
    pub snapshot: ReactionSnapshot,
    pub phase_origin_us: u64,
    pub scheduled_until_us: u64,
    pub expires_at_us: u64,
    pub stacks: u32,
    pub enhancement: Option<crate::runtime_api::ScorchEnhancement>,
}

pub(in crate::simulation) fn apply_scorch(
    ctx: &mut EventContext<'_>,
    now_us: u64,
    target_index: usize,
    snapshot: ReactionSnapshot,
) -> Result<(), String> {
    apply_scorch_with_application(ctx, now_us, target_index, snapshot, Application::New)
}

pub(super) fn apply_scorch_with_application(
    ctx: &mut EventContext<'_>,
    now_us: u64,
    target_index: usize,
    snapshot: ReactionSnapshot,
    application: Application,
) -> Result<(), String> {
    // An in-window reapplication replaces the offensive snapshot, refreshes
    // expiry and keeps the existing tick phase without an immediate tick; an
    // expired generation is absent and anchors its own fresh phase.
    let refresh = ctx
        .state
        .reactions
        .scorch
        .get(&target_index)
        .filter(|existing| existing.expires_at_us > now_us);
    let existing_discord_generation = refresh.map(|existing| existing.discord_generation);
    let enhancement = match refresh {
        Some(existing) => existing.enhancement.clone(),
        None => crate::registry::scorch_enhancement(ctx.request, ctx.state)?,
    };
    let stack_cap = enhancement.as_ref().map_or(1, |policy| policy.stack_cap);
    let resonance_refresh = application == Application::ResonanceRefresh;
    let stacks = if resonance_refresh {
        stack_cap
    } else {
        refresh.map_or(1, |existing| {
            existing.stacks.saturating_add(1).min(stack_cap)
        })
    };
    let (generation, phase_origin_us, mut scheduled_until_us) = match refresh {
        Some(existing) => (
            existing.generation,
            existing.phase_origin_us,
            existing.scheduled_until_us,
        ),
        None => (ctx.state.reactions.allocate_generation(), now_us, now_us),
    };
    let expires_at_us = now_us
        .checked_add(SCORCH_DURATION_US)
        .ok_or("Scorch expiry overflow")?;
    let discord_generation = match existing_discord_generation {
        Some(generation) if application != Application::New => generation,
        _ => ctx.state.reactions.allocate_generation(),
    };
    while let Some(tick_us) = scheduled_until_us.checked_add(SCORCH_TICK_INTERVAL_US) {
        if tick_us > expires_at_us {
            break;
        }
        schedule(
            ctx,
            tick_us,
            GameEventData::ReactionScorchTick(Box::new(ScorchTickEvent {
                target_index,
                generation,
            })),
        )?;
        scheduled_until_us = tick_us;
    }
    ctx.state.reactions.scorch.insert(
        target_index,
        ScorchGeneration {
            generation,
            discord_generation,
            snapshot: snapshot.clone(),
            phase_origin_us,
            scheduled_until_us,
            expires_at_us,
            stacks,
            enhancement,
        },
    );
    let target_stacks_needed = if resonance_refresh { stack_cap } else { 1 };
    static TAGS: std::sync::LazyLock<BTreeSet<String>> = std::sync::LazyLock::new(|| {
        BTreeSet::from([
            crate::characters::packet_semantics::SCORCH_STATUS_TAG.to_owned(),
            crate::characters::packet_semantics::DOT_DAMAGE_TAG.to_owned(),
            "Ability.Player.Buff.Reaction.ZhouAn".to_owned(),
        ])
    });
    ctx.state
        .buffs
        .apply_target_effect(
            ntesim_core::buffs::dispatch::TargetEffect {
                id: SCORCH_STATUS_ID,
                source: REACTION_SOURCE,
                stacking_scope: BuffStackingScope::Shared,
                duration_us: SCORCH_DURATION_US,
                max_stacks: stack_cap,
                semantic_tags: &TAGS,
                stat_modifiers: &BTreeMap::new(),
            },
            target_index,
            snapshot.owner_index,
            ctx.state.mode_clock.relative_us(),
            target_stacks_needed,
        )
        .map_err(|error| format!("reaction status application failed: {error:?}"))?;
    if application == Application::Refresh {
        // Word and Silent Sunset refreshes count without triggering a new switch reaction.
        ctx.state
            .reactions
            .record_reaction(super::ReactionKind::Scorch);
    }
    trace(
        ctx,
        "reaction_scorch_applied",
        Some(snapshot.owner_index),
        || GameEventPayload {
            target_index: Some(target_index),
            scorch_generation: Some(generation),
            discord_generation: Some(discord_generation),
            element: Some(snapshot.element_key.clone()),
            phase_origin_us: Some(phase_origin_us),
            exact_amount: Some(snapshot.cycle_intensity),
            ..Default::default()
        },
    );
    if !resonance_refresh {
        apply_temperance(ctx, target_index, expires_at_us)?;
    }
    super::try_discord_pair(ctx, target_index, &snapshot)
}

fn apply_temperance(
    ctx: &mut EventContext<'_>,
    target_index: usize,
    expires_at_us: u64,
) -> Result<(), String> {
    if let Some(effect) = temperance::on_scorch(
        ctx.request,
        &ctx.state.actors,
        &mut ctx.state.buffs,
        target_index,
        ctx.state.mode_clock.relative_us(),
        |stream, count| {
            ctx.state
                .reactions
                .reaction_rng()?
                .uniform_value(stream, count)
        },
    )? {
        // Spread callbacks use temporary hit histories. Keep the companion
        // streams with the live reactions, and invalidate via the target
        // when a draw has no corresponding companion state.
        if let Some(group) = &mut ctx.state.reactions.temperance {
            group.draw(
                target_index,
                ctx.state.mode_clock.relative_us(),
                effect.outcome,
            );
        } else {
            ctx.state.targets[target_index].group_damage_limit = 0;
            ctx.hits.group = None;
        }
        if effect.outcome == 0 {
            // Report live target ATK even when its expiry falls in an idle gap.
            crate::runtime_api::increment_sequence(ctx.sequence)?;
            ctx.queue.push(ScheduledGameEvent {
                time_us: expires_at_us,
                priority: CausalPriority::BuffTickOrExpiry,
                seq: *ctx.sequence,
                data: GameEventData::Content(crate::callbacks::ContentEvent::BuffLifecycleExpiry),
            });
        }
        trace(ctx, "adler_temperance_applied", Some(effect.owner), || {
            GameEventPayload {
                target_index: Some(target_index),
                buff_id: Some(effect.buff_id.into()),
                duration_us: Some(temperance::DURATION_US),
                ..Default::default()
            }
        });
    }
    Ok(())
}

pub(in crate::simulation) fn refresh_scorch_from_word(
    ctx: &mut EventContext<'_>,
    source_actor_index: usize,
    target_index: usize,
    word_generation: u64,
) -> Result<(), String> {
    let now_us = ctx.state.current_time_us;
    let Some(current) = ctx.state.reactions.scorch.get(&target_index) else {
        return Ok(());
    };
    if current.expires_at_us <= now_us || ctx.state.targets[target_index].hp_current == 0 {
        return Ok(());
    }
    let snapshot = current.snapshot.clone();
    apply_scorch_with_application(ctx, now_us, target_index, snapshot, Application::Refresh)?;
    trace(
        ctx,
        "baicang_scorch_refresh",
        Some(source_actor_index),
        || GameEventPayload {
            target_index: Some(target_index),
            word_generation: Some(word_generation),
            ..Default::default()
        },
    );
    Ok(())
}

pub(crate) fn spread_scorch_to_target(
    ctx: &mut crate::runtime_api::CallbackContext<'_>,
    from_target: usize,
    target_index: usize,
    snapshot: ReactionSnapshot,
) -> Result<(), String> {
    // Copy stacks on the donor without forming another pair with its active Nova.
    let application = if from_target == target_index {
        Application::DonorCopy
    } else {
        Application::New
    };
    with_event_context(ctx, |ctx| {
        apply_scorch_with_application(
            ctx,
            ctx.state.current_time_us,
            target_index,
            snapshot,
            application,
        )
    })
}

pub(crate) fn apply_zankou_resonance_scorch(
    ctx: &mut crate::runtime_api::CallbackContext<'_>,
    target_index: usize,
    owner_index: usize,
    command_index: usize,
) -> Result<(), String> {
    with_event_context(ctx, |ctx| {
        let now_us = ctx.state.current_time_us;
        let existing = ctx
            .state
            .reactions
            .scorch
            .get(&target_index)
            .filter(|scorch| scorch.expires_at_us > now_us);
        if let Some(scorch) = existing {
            // The native refresh does not provide a new instigator or causer.
            let snapshot = scorch.snapshot.clone();
            return apply_scorch_with_application(
                ctx,
                now_us,
                target_index,
                snapshot,
                Application::ResonanceRefresh,
            );
        }
        validate_discord_pair_admission(
            ctx.request,
            ctx.state,
            ntesim_data::reaction_values::ReactionResult::Scorch,
            target_index,
        )?;
        let snapshot = super::owner_snapshot(ctx, owner_index, command_index, None)?;
        apply_scorch(ctx, now_us, target_index, snapshot)
    })
}

fn with_event_context(
    ctx: &mut crate::runtime_api::CallbackContext<'_>,
    apply: impl FnOnce(&mut EventContext<'_>) -> Result<(), String>,
) -> Result<(), String> {
    let mut hits = crate::simulation::hit_history::HitHistory::default();
    let mut ledger = crate::simulation::context::ActionAdmissions::default();
    let mut rng = None;
    apply(&mut EventContext {
        request: ctx.request,
        prepared_packets: &[],
        state: ctx.state,
        queue: ctx.queue,
        sequence: ctx.sequence,
        trace: ctx.trace,
        rng: &mut rng,
        hits: &mut hits,
        action_metadata_ledger: &mut ledger,
    })
}

pub(in crate::simulation) fn settle_scorch_tick(
    ctx: &mut EventContext<'_>,
    event: ScorchTickEvent,
) -> Result<(), String> {
    let Some(current) = ctx.state.reactions.scorch.get(&event.target_index) else {
        return Ok(());
    };
    if current.generation != event.generation
        || ctx.state.current_time_us >= current.expires_at_us
        || ctx.state.targets[event.target_index].hp_current == 0
    {
        return Ok(());
    }
    let snapshot = current.snapshot.clone();
    let stacks = current.stacks;
    let base = base_with_intensity(
        ReactionDamage::Scorch,
        snapshot.level,
        snapshot.cycle_intensity,
    )?;
    let defense = defense_factor(
        snapshot.level,
        crate::runtime_api::target_defense(
            &ctx.state.buffs,
            &ctx.state.targets[event.target_index],
            event.target_index,
            ctx.state.mode_clock.relative_us(),
        )?,
        ExactFraction::new(0, 1)?,
        ExactFraction::new(0, 1)?,
    )?;
    let resistance = element_resistance(ctx, event.target_index, &snapshot)?;
    let scorch_final_multiplier = ExactFraction::new(1, 1)?.add(
        crate::characters::team::dot_final_bonus(ctx.request, ctx.state, event.target_index)?
            .unwrap_or(ExactFraction::new(0, 1)?),
    )?;
    let raw = base
        .mul(ExactFraction::new(stacks.into(), 1)?)?
        .mul(defense)?;
    let damage = raw.mul(resistance.factor)?.mul(scorch_final_multiplier)?;
    let alternate = resistance
        .alternate
        .map(|factor| raw.mul(factor?)?.mul(scorch_final_multiplier));
    let (critical, sample) = ctx
        .state
        .reactions
        .sample_scorch(snapshot.owner_index, ctx.state.record_detail)?;
    let damage_type_ex: std::borrow::Cow<'static, str> = match snapshot.element_key.as_str() {
        "INCANTATION" => "EExecutionDamageTypeEX::DAMAGE_TYPE_INCANTATION".into(),
        "CHAOS" => "EExecutionDamageTypeEX::DAMAGE_TYPE_CHAOS".into(),
        other => format!("EExecutionDamageTypeEX::DAMAGE_TYPE_{other}").into(),
    };
    let element = element_from_key(&snapshot.element_key).map(|element| match element {
        ntesim_data::constants::character::Element::Cosmos => DamageElement::Cosmos,
        ntesim_data::constants::character::Element::Nature => DamageElement::Nature,
        ntesim_data::constants::character::Element::Incantation => DamageElement::Incantation,
        ntesim_data::constants::character::Element::Chaos => DamageElement::Chaos,
        ntesim_data::constants::character::Element::Psyche => DamageElement::Psyche,
        ntesim_data::constants::character::Element::Lakshana => DamageElement::Lakshana,
    });
    let metadata = cached_reaction_metadata(
        SCORCH_STATUS_ID,
        DamageKind::Elemental,
        element,
        &damage_type_ex,
        Some(ExactFraction::new(1, 2)?),
    )?;
    settle_damage(
        ctx,
        event.target_index,
        &snapshot,
        damage,
        &metadata,
        GameEventPayload {
            target_index: Some(event.target_index),
            scorch_generation: Some(event.generation),
            critical: Some(critical),
            ..Default::default()
        },
        super::damage::ReactionRoll::Scorch {
            critical,
            sample,
            alternate,
        },
    )
}
