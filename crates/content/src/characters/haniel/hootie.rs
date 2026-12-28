use super::owned_packet::Source;
use crate::runtime_api::{CallbackContext, CastContext};
use crate::simulation::events::{GameEventData, ScheduledGameEvent};
use crate::simulation::metadata::{ActionPacketBindingKind, ActionPacketMetadata};
use ntesim_core::execution::CausalPriority;

pub(crate) const ENSEMBLE: &str = "GE_Player_Haniel_Skill2_Damage";
pub(crate) const SYMPHONY: &str = "GE_Player_Haniel_Ultraskill2_Damage";
pub(crate) const EXTRA: &str = "GE_Player_Haniel_UltraSkill_Extra_Damage";

pub(crate) fn summon_instance(actor: &crate::simulation::state::ActorRuntime) -> Option<u64> {
    let crate::characters::RuntimeState::Haniel(state) = &actor.character else {
        return None;
    };
    state.hootie_until_us.map(|_| state.hootie_generation)
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct Token {
    pub(crate) until: u64,
    pub(crate) source: Box<Source>,
    pub(crate) a4_bonus: bool,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) enum Event {
    Spawn(Box<super::spawn::Spawn>),
    Resume {
        owner: usize,
    },
    Expire {
        owner: usize,
        until: u64,
    },
    Ensemble {
        owner: usize,
        trigger: usize,
        source: Box<Source>,
    },
    Extra {
        owner: usize,
        target: usize,
        token: Box<Token>,
    },
}

fn enqueue(ctx: &mut CallbackContext<'_>, event: Event) -> Result<(), String> {
    crate::runtime_api::increment_sequence(ctx.sequence)?;
    ctx.queue.push(ScheduledGameEvent {
        time_us: ctx.state.current_time_us,
        priority: CausalPriority::ProcCallback,
        seq: *ctx.sequence,
        data: GameEventData::Content(crate::callbacks::ContentEvent::Haniel(event)),
    });
    Ok(())
}

fn is_direct(character_id: &str, metadata: &ActionPacketMetadata) -> bool {
    let effect = metadata.packet.damage_effect_id.as_str();
    if matches!(effect, ENSEMBLE | SYMPHONY | EXTRA)
        || crate::characters::exe::is_echo(effect)
        || crate::characters::jiuyuan::pact::is_automatic_packet(effect)
    {
        return false;
    }
    // Exe's authored attacks are also classified as Summon DMG.
    if !effect.starts_with("GE_Player_Exe_")
        && metadata
            .packet
            .semantic_tags
            .contains(crate::characters::packet_semantics::SUMMON_DAMAGE_TAG)
    {
        return false;
    }
    metadata
        .packet
        .native_damage_source_category
        .as_deref()
        .is_some_and(|category| {
            ["_A", "_E", "_Q", "_H", "_X", "_Z"]
                .iter()
                .any(|suffix| category.ends_with(suffix))
        })
        && !metadata
            .packet
            .semantic_tags
            .contains(crate::characters::packet_semantics::DOT_DAMAGE_TAG)
        && metadata
            .action
            .input_role
            .is_some_and(|role| role != crate::simulation::metadata::InputActionRole::Other)
        && match metadata.binding.kind {
            ActionPacketBindingKind::NativeDirect => true,
            ActionPacketBindingKind::OwnerChild => {
                crate::characters::action_packet_bindings::direct_attack(
                    character_id,
                    &metadata.action.ability_id,
                    effect,
                )
                .is_some()
            }
            ActionPacketBindingKind::ResearchDeclared => false,
        }
}

/// Called once per positive recipient. A source-wide gate deduplicates AoE/pellets.
pub(crate) fn observe(
    ctx: &mut CallbackContext<'_>,
    command: usize,
    actor: usize,
    target: usize,
    metadata: &ActionPacketMetadata,
) -> Result<(), String> {
    if actor != ctx.state.active_actor_index
        || ctx.state.actors[actor].hp == 0
        || !is_direct(&ctx.request.actors[actor].character_id, metadata)
    {
        return Ok(());
    }
    let now = ctx.state.current_time_us;
    for owner in 0..ctx.state.actors.len() {
        if ctx.request.actors[owner].character_id != "character:1020"
            || ctx.state.actors[owner].hp == 0
        {
            continue;
        }
        let state = ctx.state.actors[owner].character.haniel_mut()?;
        // Consume the previous token before Harmony can arm another one.
        let token = if ctx.state.targets[target].hp_current > 0 {
            state.token.take().filter(|token| token.until > now)
        } else {
            None
        };
        if let Some(mut token) = token {
            token.a4_bonus &= owner == actor;
            enqueue(
                ctx,
                Event::Extra {
                    owner,
                    target,
                    token,
                },
            )?;
        }
        let state = ctx.state.actors[owner].character.haniel_mut()?;
        if !state.hootie_until_us.is_some_and(|until| until > now) {
            state.harmony = 0;
            state.harmony_ready_us = 0;
            continue;
        }
        // A newly created Hootie starts listening after its creation hit.
        // A refresh leaves the existing listener and its cooldown intact.
        let creation_hit = owner == actor
            && now == state.hootie_created_us
            && state
                .hootie_source
                .as_ref()
                .is_some_and(|source| source.command() == command);
        if creation_hit || now < state.harmony_ready_us {
            continue;
        }
        state.harmony_ready_us = now
            .checked_add(500_000)
            .ok_or("Haniel Harmony gate overflow")?;
        state.harmony += 1;
        if state.harmony == 4 {
            state.harmony = 0;
            let source = state
                .hootie_source
                .clone()
                .ok_or("Haniel Ensemble parent missing")?;
            enqueue(
                ctx,
                Event::Ensemble {
                    owner,
                    trigger: actor,
                    source,
                },
            )?;
        }
    }
    Ok(())
}

pub(crate) fn apply(event: Event, ctx: &mut CallbackContext<'_>) -> Result<(), String> {
    match event {
        Event::Spawn(spawn) => super::spawn::apply(*spawn, ctx)?,
        Event::Resume { owner } => schedule_expiry(ctx, owner)?,
        Event::Expire { owner, until } => {
            let state = ctx.state.actors[owner].character.haniel_mut()?;
            if state.hootie_until_us == Some(until) {
                state.hootie_until_us = None;
                state.hootie_source = None;
                state.hootie_atk_add = None;
                state.harmony = 0;
                state.harmony_ready_us = 0;
                ctx.state.buffs.remove_owned_buff(
                    "haniel.hootie_team_atk",
                    "character:1020",
                    owner,
                );
                ctx.queue.retain_raw(|_, event| !matches!(&event.data, GameEventData::Content(crate::callbacks::ContentEvent::Haniel(
                    Event::Ensemble { owner: source, .. })) if *source == owner));
            }
        }
        Event::Extra {
            owner,
            target,
            token,
        } => {
            if ctx.state.actors[owner].hp > 0 && ctx.state.targets[target].hp_current > 0 {
                token
                    .source
                    .emit(ctx, owner, EXTRA, Some(target), token.a4_bonus)?;
            }
        }
        Event::Ensemble {
            owner,
            trigger,
            source,
        } => {
            if ctx.state.actors[owner].hp == 0 {
                return Ok(());
            }
            let now = ctx.state.current_time_us;
            let config = &ctx.request.actors[owner];
            let bond = ntesim_data::skill_levels::breakthrough_stage(
                &config.character_id,
                config.character_level,
                config.character_max_level,
            )?
            .0 >= 4;
            let state = ctx.state.actors[owner].character.haniel_mut()?;
            let ace = state
                .paranormal_ace_until_us
                .is_some_and(|until| until > now);
            let cap = super::resource::capacity(&config.awakening);
            state.plot_cap = cap;
            if bond {
                state.plot = (state.plot + if ace { 2 } else { 1 }).min(cap);
            }
            let burst = if ace { state.ace_source.clone() } else { None };
            if let Some(source) = burst.clone() {
                state.token = Some(Box::new(Token {
                    until: now
                        .checked_add(3_000_000)
                        .ok_or("Haniel token deadline overflow")?,
                    source,
                    a4_bonus: config.awakening.has_effect(4) && owner == trigger,
                }));
            }
            source.emit(ctx, owner, ENSEMBLE, None, false)?;
            if let Some(source) = burst {
                source.emit(ctx, owner, SYMPHONY, None, false)?;
            }
        }
    }
    Ok(())
}

pub(crate) fn capture_burst(ctx: &mut CastContext<'_>) -> Result<(), String> {
    let source = Source::capture(ctx)?;
    ctx.actor.character.haniel_mut()?.ace_source = Some(Box::new(source));
    Ok(())
}

fn cancel_expiry(ctx: &mut CallbackContext<'_>, owner: usize) {
    ctx.queue.retain_raw(|_, event| {
        !matches!(
            &event.data,
            GameEventData::Content(crate::callbacks::ContentEvent::Haniel(
                Event::Resume { owner: source } | Event::Expire { owner: source, .. }
            )) if *source == owner
        )
    });
}

// Ace consumes World time. Hootie's object clock resumes at Ace expiry.
pub(super) fn schedule_expiry(ctx: &mut CallbackContext<'_>, owner: usize) -> Result<(), String> {
    cancel_expiry(ctx, owner);
    let now = ctx.state.current_time_us;
    let state = ctx.state.actors[owner].character.haniel_mut()?;
    let Some(until) = state.hootie_until_us.filter(|&end| end > now) else {
        return Ok(());
    };
    let (time_us, event) = match state.paranormal_ace_until_us {
        Some(ace) if ace > now => (ace, Event::Resume { owner }),
        _ => (until, Event::Expire { owner, until }),
    };
    if time_us > ctx.request.absolute_limit_us {
        return Ok(());
    }
    crate::runtime_api::increment_sequence(ctx.sequence)?;
    ctx.queue.push(ScheduledGameEvent {
        time_us,
        priority: CausalPriority::SettlementAndDeath,
        seq: *ctx.sequence,
        data: GameEventData::Content(crate::callbacks::ContentEvent::Haniel(event)),
    });
    Ok(())
}

pub(crate) fn on_defeat(ctx: &mut CallbackContext<'_>, owner: usize) -> Result<(), String> {
    if ctx.request.actors[owner].character_id != "character:1020" {
        return Ok(());
    }
    super::clock::stop(
        &mut ctx.state.actors[owner],
        ctx.queue,
        ctx.state.current_time_us,
    )?;
    cancel_expiry(ctx, owner);
    let state = ctx.state.actors[owner].character.haniel_mut()?;
    *state = super::skill::State {
        plot_cap: state.plot_cap,
        membership: state.membership.take(),
        clock: state.clock.take(),
        out_of_combat: state.out_of_combat,
        // Exe can retain stacks from this Hootie after Haniel loses it.
        hootie_generation: state.hootie_generation,
        ..Default::default()
    };
    for id in [
        "haniel.hootie_team_atk",
        "haniel.paranormal_ace_team_atk",
        "haniel.paranormal_ace_self",
        "haniel.paranormal_ace_team",
    ] {
        ctx.state
            .buffs
            .remove_owned_buff(id, "character:1020", owner);
    }
    Ok(())
}

impl Event {
    pub(crate) fn timer_clock(&self) -> ntesim_core::kernel::timing::ClockDomain {
        use ntesim_core::kernel::timing::ClockDomain;
        match self {
            Self::Spawn(spawn) => spawn.timer_clock(),
            Self::Expire { .. } => ClockDomain::ObjectLifetime,
            Self::Resume { .. } | Self::Ensemble { .. } | Self::Extra { .. } => ClockDomain::World,
        }
    }
    pub(crate) fn immediate_at_same_timestamp(&self) -> bool {
        matches!(self, Self::Spawn(_))
    }
    pub(crate) fn project_pause(&mut self, shift: impl Fn(&mut u64)) {
        match self {
            Self::Expire { until, .. } => shift(until),
            Self::Extra { token, .. } => shift(&mut token.until),
            _ => {}
        }
    }
}
