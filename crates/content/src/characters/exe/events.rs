use super::{timing::Kind, *};
use crate::callbacks::ContentEvent;
use crate::runtime_api::{CallbackContext, CastContext, OwnedAction};
use crate::simulation::timer_queue::EventQueue;
use crate::simulation::{
    GameEventPayload, GameEventReceipt,
    events::{GameEventData, ScheduledGameEvent},
};
use ntesim_core::{
    execution::CausalPriority,
    kernel::timing::{ClockDomain, PauseOwner},
};

const ECHO_FIRST_HIT: u64 = 300_000;
const ECHO_LIFETIME: u64 = 1_500_000;
const SHADER_DURATION: u64 = 15_000_000;
const SHADER_EXTENSION: u64 = 2_000_000;

#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct EchoSource {
    action: OwnedAction,
    playback: bool,
    basic_coordinate: usize,
    target: usize,
}

impl EchoSource {
    pub(super) fn capture(ctx: &CastContext<'_>) -> Result<Self, String> {
        let config = ctx.config;
        let purchased = config
            .talent_levels
            .map_or(config.purchased_skill_level, |terms| terms[0]);
        let coordinate = crate::build::preview_projection::effective_skill_array_index(
            ntesim_data::skill_levels::frozen::tables(),
            ID,
            MELEE,
            purchased,
            ctx.actor.character.exe()?.breakthrough,
            &config.awakening,
        )?;
        Ok(Self {
            action: OwnedAction::capture(ctx)?,
            playback: ctx.is_playback(),
            basic_coordinate: coordinate as usize,
            target: ctx.target_index,
        })
    }

    fn deliver(
        &self,
        ctx: &mut CallbackContext<'_>,
        owner: usize,
        effect: &str,
    ) -> Result<(), String> {
        // An Echo uses its own activity and lifetime clocks. Restore the
        // spawning cast only for the hit it emits on either callback.
        if self.playback {
            ctx.queue.begin_replay(PauseOwner {
                owner,
                generation: self.action.command() as u64,
            })?;
        }
        let result = self.action.with_cast(ctx, owner, self.target, |cast| {
            cast.native_array_index = Some(self.basic_coordinate);
            cast.schedule_native_aoe_group(effect, cast.time_us)?;
            Ok(())
        });
        if self.playback {
            ctx.queue.end_replay();
        }
        result
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) enum Event {
    Spawn {
        owner: usize,
        source: EchoSource,
        kind: Kind,
        requires_shader: bool,
    },
    EchoHit {
        owner: usize,
        serial: u64,
        source: EchoSource,
    },
    EchoExpiry {
        owner: usize,
        serial: u64,
        source: EchoSource,
    },
    Shader {
        owner: usize,
        command: usize,
    },
    BurstCommit {
        owner: usize,
        source: OwnedAction,
    },
    RiposteCommit {
        owner: usize,
        source: OwnedAction,
    },
    RiposteHit {
        owner: usize,
        source: OwnedAction,
    },
    Branch {
        owner: usize,
        target: usize,
        source: OwnedAction,
    },
    Pull {
        owner: usize,
        command: usize,
    },
    RedirectCooldown {
        owner: usize,
        command: usize,
    },
    Heal {
        owner: usize,
        frames_milli: u64,
    },
}

impl Event {
    pub(super) fn owner(&self) -> usize {
        match *self {
            Self::Spawn { owner, .. }
            | Self::EchoHit { owner, .. }
            | Self::EchoExpiry { owner, .. }
            | Self::Shader { owner, .. }
            | Self::BurstCommit { owner, .. }
            | Self::RiposteCommit { owner, .. }
            | Self::RiposteHit { owner, .. }
            | Self::Branch { owner, .. }
            | Self::Pull { owner, .. }
            | Self::RedirectCooldown { owner, .. }
            | Self::Heal { owner, .. } => owner,
        }
    }

    pub(crate) fn domain(&self) -> ClockDomain {
        let start = |owner, command: usize| ClockDomain::Action {
            context: PauseOwner {
                owner,
                generation: command as u64,
            },
            advance_during_active_stop: false,
        };
        match self {
            Self::Spawn { owner, source, .. } => start(*owner, source.action.command()),
            Self::BurstCommit { owner, source } | Self::RiposteCommit { owner, source } => {
                start(*owner, source.command())
            }
            Self::Shader { owner, command }
            | Self::Pull { owner, command }
            | Self::RedirectCooldown { owner, command } => start(*owner, *command),
            Self::Branch { owner, source, .. } => start(*owner, source.command()),
            Self::EchoHit { .. } | Self::RiposteHit { .. } => ClockDomain::AutonomousActivity {
                advance_during_active_stop: false,
            },
            Self::EchoExpiry { .. } => ClockDomain::ObjectLifetime,
            Self::Heal { .. } => ClockDomain::Absolute,
        }
    }

    pub(super) fn is_pending_input(&self, owner: usize, command: usize) -> bool {
        match self {
            Self::Spawn {
                owner: actor,
                source,
                ..
            } => *actor == owner && source.action.command() == command,
            Self::Branch {
                owner: actor,
                source,
                ..
            }
            | Self::BurstCommit {
                owner: actor,
                source,
            }
            | Self::RiposteCommit {
                owner: actor,
                source,
            } => *actor == owner && source.command() == command,
            Self::Shader {
                owner: actor,
                command: action,
            }
            | Self::Pull {
                owner: actor,
                command: action,
            }
            | Self::RedirectCooldown {
                owner: actor,
                command: action,
            } => *actor == owner && *action == command,
            _ => false,
        }
    }
}

pub(super) fn push(
    queue: &mut EventQueue,
    sequence: &mut u64,
    at: u64,
    event: Event,
) -> Result<(), String> {
    crate::runtime_api::increment_sequence(sequence)?;
    let priority = match event {
        Event::EchoExpiry { .. } => CausalPriority::BuffTickOrExpiry,
        _ => CausalPriority::ProcCallback,
    };
    queue.push(ScheduledGameEvent {
        time_us: at,
        priority,
        seq: *sequence,
        data: GameEventData::Content(ContentEvent::Exe(Box::new(event))),
    });
    Ok(())
}

pub(super) fn schedule(ctx: &mut CastContext<'_>, delay: u64, event: Event) -> Result<(), String> {
    let at = ctx
        .time_us
        .checked_add(delay)
        .ok_or("Exe event deadline overflow")?;
    push(ctx.queue, ctx.sequence, at, event)
}

pub(crate) fn apply(ctx: &mut CallbackContext<'_>, event: Event) -> Result<(), String> {
    let now = ctx.state.current_time_us;
    let world = ctx.state.mode_clock.relative_us();
    match event {
        Event::BurstCommit { owner, source } => super::combat::commit_burst(ctx, owner, source)?,
        Event::RiposteCommit { owner, source } => {
            if ctx.state.actors[owner].hp > 0 {
                super::combat::commit_riposte(ctx, owner, source)?;
            }
        }
        Event::RiposteHit { owner, source } => {
            if ctx.state.actors[owner].hp > 0 {
                source.with_cast(ctx, owner, 0, |cast| {
                    cast.schedule_native_aoe_group(RIPOSTE, cast.time_us)?;
                    Ok(())
                })?;
            }
        }
        Event::Shader { owner, .. } => {
            if ctx.state.actors[owner].hp > 0 {
                let until = world
                    .checked_add(SHADER_DURATION)
                    .ok_or("Exe Shader Compile deadline overflow")?;
                ctx.state.actors[owner].character.exe_mut()?.shader_until_us = until;
                receipt(
                    ctx,
                    owner,
                    "exe_shader_compile",
                    GameEventPayload {
                        duration_us: Some(SHADER_DURATION),
                        ..Default::default()
                    },
                );
            }
        }
        Event::Spawn {
            owner,
            source,
            kind,
            requires_shader,
        } => {
            let actor = &mut ctx.state.actors[owner];
            if actor.hp == 0 {
                return Ok(());
            }
            let config = &ctx.request.actors[owner];
            let state = actor.character.exe_mut()?;
            let shader = state.shader_active(world);
            let cap = match kind {
                Kind::Skill => {
                    if shader {
                        10
                    } else {
                        5
                    }
                }
                Kind::Burst => 10,
                Kind::Support | Kind::Riposte => {
                    if shader {
                        3
                    } else {
                        1
                    }
                }
                Kind::Normal(_) if shader => 2,
                _ => 1,
            };
            if (requires_shader && !shader)
                || state.spawned_this_action >= cap
                || !state.spend_echo(world, config)
            {
                return Ok(());
            }
            state.spawned_this_action += 1;
            state.echo_generation = state
                .echo_generation
                .checked_add(1)
                .ok_or("Exe Echo generation overflow")?;
            let serial = state.echo_generation;
            state.live_echoes.insert(serial);
            push(
                ctx.queue,
                ctx.sequence,
                now + ECHO_FIRST_HIT,
                Event::EchoHit {
                    owner,
                    serial,
                    source: source.clone(),
                },
            )?;
            push(
                ctx.queue,
                ctx.sequence,
                now + ECHO_LIFETIME,
                Event::EchoExpiry {
                    owner,
                    serial,
                    source,
                },
            )?;
            receipt(
                ctx,
                owner,
                "exe_echo_spawn",
                GameEventPayload {
                    generation: Some(serial),
                    duration_us: Some(ECHO_LIFETIME),
                    ..Default::default()
                },
            );
        }
        Event::EchoHit {
            owner,
            serial,
            source,
        } => {
            let actor = &ctx.state.actors[owner];
            if actor.hp > 0 && actor.character.exe()?.live_echoes.contains(&serial) {
                source.deliver(ctx, owner, ECHO)?;
            }
        }
        Event::EchoExpiry {
            owner,
            serial,
            source,
        } => {
            let actor = &mut ctx.state.actors[owner];
            let state = actor.character.exe_mut()?;
            if !state.live_echoes.remove(&serial) {
                return Ok(());
            }
            if actor.hp > 0
                && state.shader_active(world)
                && ctx.request.actors[owner].awakening.has_effect(5)
            {
                source.deliver(ctx, owner, SHOCKWAVE)?;
            }
            receipt(
                ctx,
                owner,
                "exe_echo_expiry",
                GameEventPayload {
                    generation: Some(serial),
                    ..Default::default()
                },
            );
        }
        Event::Heal {
            owner,
            frames_milli,
        } => {
            let base = ctx
                .live_atk(owner)?
                .mul(ExactFraction::new(frames_milli.into(), 50_000)?)?;
            ctx.settle_healing(owner, owner, base)?;
        }
        Event::RedirectCooldown { owner, .. } => {
            let deadline = now
                .checked_add(REDIRECT_CD)
                .ok_or("Exe Redirect deadline overflow")?;
            ctx.state.actors[owner]
                .ability_cooldowns
                .insert(SKILL.into(), deadline);
        }
        Event::Pull { owner, command } => {
            if ctx.state.actors[owner].hp == 0 {
                return Ok(());
            }
            for target in 0..ctx.state.targets.len() {
                let dummy = &ctx.state.targets[target];
                if dummy.hp_current == 0 {
                    continue;
                }
                let controlled = !dummy.control_immune;
                crate::simulation::state::apply_target_status(
                    &mut ctx.state.buffs,
                    crate::simulation::state::TargetStatusDeclaration {
                        source_actor: owner,
                        source: ID.into(),
                        target_index: target,
                        id: "exe.chaos_resistance".into(),
                        now_us: world,
                        duration_us: 12_000_000,
                        reductions: BTreeMap::from([(
                            "ECharacterElementType::CHARACTER_ELEMENT_TYPE_CHAOS".into(),
                            ExactFraction::new(3, 20)?,
                        )]),
                    },
                )?;
                receipt(
                    ctx,
                    owner,
                    "exe_a3_pull",
                    GameEventPayload {
                        command_index: Some(command),
                        target_index: Some(target),
                        duration_us: Some(12_000_000),
                        outcome: Some(
                            if controlled {
                                "pulled"
                            } else {
                                "control_immune"
                            }
                            .into(),
                        ),
                        ..Default::default()
                    },
                );
            }
        }
        Event::Branch {
            owner,
            target,
            source,
        } => {
            let actor = &ctx.state.actors[owner];
            if actor.hp == 0 {
                return Ok(());
            }
            let locked_target = if actor.character.exe()?.shader_active(world) {
                branch_target(ctx, owner)
            } else {
                None
            };
            let finish_target = locked_target
                .filter(|&target| below_execute_threshold(&ctx.state.targets[target]))
                .map(|target| (source.command(), target));
            let target = locked_target.unwrap_or(target);
            ctx.state.actors[owner].character.exe_mut()?.finish_target = finish_target;
            source.with_cast(ctx, owner, target, |cast| {
                cast.schedule_native_target_group(BRANCH, cast.target_index, now + 50_497)?;
                Ok(())
            })?;
        }
    }
    Ok(())
}

fn branch_target(ctx: &CallbackContext<'_>, owner: usize) -> Option<usize> {
    let resonance = ctx.request.actors[owner].awakening.has_resonance_6();
    ctx.state
        .targets
        .iter()
        .enumerate()
        .filter(|(_, target)| target.hp_current > 0)
        .filter(|(_, target)| !target.is_boss || (resonance && below_execute_threshold(target)))
        .min_by_key(|(index, target)| (target.hp_current, *index))
        .map(|(index, _)| index)
}

fn below_execute_threshold(target: &crate::simulation::state::TargetRuntime) -> bool {
    let limit = if target.is_boss { 5 } else { 15 };
    u128::from(target.hp_current) * 100 < u128::from(target.hp_max) * limit
}

pub(crate) fn extend_shader(ctx: &mut CallbackContext<'_>, owner: usize) -> Result<(), String> {
    let state = ctx.state.actors[owner].character.exe_mut()?;
    state.finish_target = None;
    state.shader_until_us = state
        .shader_until_us
        .checked_add(SHADER_EXTENSION)
        .ok_or("Exe Shader Compile extension overflow")?;
    Ok(())
}

pub(super) fn receipt(
    ctx: &mut CallbackContext<'_>,
    owner: usize,
    event: &str,
    data: GameEventPayload,
) {
    if ctx.state.record_detail {
        ctx.trace.detail(|| GameEventReceipt {
            time_us: ctx.state.current_time_us,
            phase: "ProcCallback".into(),
            event_kind: event.into(),
            active_actor: ctx.state.active_actor_index,
            hit_index: None,
            from_actor: Some(owner),
            to_actor: Some(owner),
            energy_change: None,
            energy_fanout: None,
            data: Some(data),
        });
    }
}
