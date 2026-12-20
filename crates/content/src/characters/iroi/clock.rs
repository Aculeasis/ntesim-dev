//! Player montage notifies and independently launched finite actors.
use crate::runtime_api::{ActorHitContext, CallbackContext, CastContext, OwnedAction};
use crate::simulation::timer_queue::EventQueue;
use crate::simulation::{
    GameScenarioRequest,
    events::{GameEventData, ScheduledGameEvent},
    state::ActorRuntime,
};
use ntesim_core::kernel::timing::{HitlagTracker, HitlagWindow};
use std::collections::BTreeSet;
pub(crate) mod a2;
pub(crate) mod burst;
pub(crate) use events::apply as event;

mod events;
pub(crate) mod held;
mod profile;
mod skill;
pub(crate) const QTE: &str = "GA_Oneiroi_QTE";
pub(crate) const QTE_PACKET: &str = "GE_Player_Oneiroi_QTE_Damage";
pub(crate) const SUPPORT: crate::runtime_api::SupportEntry = crate::runtime_api::SupportEntry {
    ability_id: QTE,
    damage_effect_id: QTE_PACKET,
    hit_delay_us: 784_391,
    recovery_us: 1_130_667,
    extra_damage_effects: &[],
};
#[derive(Clone, Debug, Default)]
pub(crate) struct Clock {
    lag: HitlagTracker,
    active: Option<Action>,
    moon_packets: BTreeSet<String>,
    pause_packets: BTreeSet<String>,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Kind {
    Normal(usize),
    Skill,
    Transform,
    Branch {
        stage: held::BranchStage,
        hold_us: u64,
    },
    LucidDream {
        hold_us: u64,
    },
    Burst,
    Support,
    Riposte,
    Plunge,
}
#[derive(Clone, Debug)]
struct Action {
    owner: usize,
    command: usize,
    start: u64,
    kind: Kind,
    source: OwnedAction,
    groups: BTreeSet<String>,
    cooldown_started: bool,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Notify {
    NormalHit,
    NormalActor,
    SkillCooldown,
    SkillHeal,
    SupportHit,
    SupportHeal,
    SkillGun,
    SkillSyringe,
    SkillTrumpet,
    BranchTag { stage: held::BranchStage },
    LucidShot(usize),
    BurstHeal,
    BurstHit,
    BurstCarrier,
    BurstRelease,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum ActorKind {
    NormalThree,
    SkillGun,
    SkillSyringe,
    SkillTrumpet,
    BranchGun,
    BranchSyringe,
    BranchTrumpet,
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) enum Event {
    Montage {
        owner: usize,
        command: usize,
        progress: u64,
        notify: Notify,
    },
    Actor {
        owner: usize,
        source: Box<OwnedAction>,
        remaining: u8,
        kind: ActorKind,
    },
    A2Creation {
        iroi_idx: usize,
        candidate: usize,
        command_index: usize,
    },
    LambAi {
        owner: usize,
        ally_index: usize,
        lamb_type: super::regression::LambType,
        skill_number: u8,
    },
}
pub(crate) fn normal_effect(effect: &str) -> bool {
    profile::EFFECTS.contains(&effect)
}
pub(crate) fn clock_moon_effect(effect: &str) -> bool {
    normal_effect(effect) || effect == QTE_PACKET
}

fn moon(ctx: &mut ActorHitContext<'_>) -> Result<(), String> {
    if !clock_moon_effect(ctx.damage_effect_id) || ctx.actor.character.iroi_mut()?.dream_active {
        return Ok(());
    }
    let group = ctx
        .packet_group_id
        .ok_or("Iroi native Moon packet has no identity")?;
    let state = ctx.actor.character.iroi_mut()?;
    let clock = state
        .clock
        .as_mut()
        .ok_or("Iroi native Moon clock missing")?;
    if clock.moon_packets.insert(group.into()) {
        let base = super::skill::packet_moon(ctx.damage_effect_id)?
            .ok_or("Iroi normal Moon row missing")?;
        super::skill::grant_moon(ctx.config, state, base)?;
    }
    Ok(())
}

pub(crate) fn push(
    queue: &mut EventQueue,
    sequence: &mut u64,
    time_us: u64,
    event: Event,
) -> Result<(), String> {
    crate::runtime_api::increment_sequence(sequence)?;
    queue.push(ScheduledGameEvent {
        time_us,
        priority: crate::execution::CausalPriority::BuffTickOrExpiry,
        seq: *sequence,
        data: GameEventData::Content(crate::callbacks::ContentEvent::IroiClock(event)),
    });
    Ok(())
}
fn due(clock: &Clock, action: &Action, progress: u64) -> Result<u64, String> {
    clock
        .lag
        .resolve_real_deadline(action.owner, action.start, progress)
        .map_err(|e| format!("Iroi montage deadline: {e:?}"))
}

fn belongs(event: &ScheduledGameEvent, action: &Action) -> bool {
    match &event.data {
        GameEventData::Content(crate::callbacks::ContentEvent::IroiClock(Event::Montage {
            owner,
            command,
            ..
        })) => *owner == action.owner && *command == action.command,
        GameEventData::HitDelivery { metadata, .. } => metadata
            .binding
            .energy_group_id
            .as_ref()
            .is_some_and(|group| action.groups.contains(group)),
        _ => false,
    }
}
fn project(
    clock: &Clock,
    actor: &mut ActorRuntime,
    queue: &mut EventQueue,
    now: u64,
    fresh: bool,
) -> Result<(), String> {
    let Some(action) = &clock.active else {
        return Ok(());
    };
    queue.update_events_in_place(
        |event| belongs(event, action),
        |projected, event| {
            if !fresh && projected <= now {
                return Ok(None);
            }
            if let GameEventData::Content(crate::callbacks::ContentEvent::IroiClock(
                Event::Montage { progress, .. },
            )) = &event.data
            {
                return due(clock, action, *progress).map(Some);
            }
            if matches!(event.data, GameEventData::HitDelivery { .. }) {
                let progress = match action.kind {
                    Kind::Riposte => super::riposte::HIT,
                    Kind::Plunge => super::plunge::HIT,
                    _ => return Ok(None),
                };
                return due(clock, action, progress).map(Some);
            }
            Ok(None)
        },
    )?;
    actor.locked_until_us = due(clock, action, profile::recovery(action.kind))?;
    if matches!(action.kind, Kind::Normal(_)) {
        actor.character.iroi_mut()?.normal_started_us = Some(actor.locked_until_us);
    }
    if action.kind == Kind::Burst {
        burst::project(
            actor,
            queue,
            action.owner,
            due(clock, action, burst::RELEASE)?,
        )?;
    }
    Ok(())
}
pub(super) fn is_transform(actor: &ActorRuntime, command: usize) -> bool {
    let crate::characters::RuntimeState::Iroi(state) = &actor.character else {
        return false;
    };
    state
        .clock
        .as_ref()
        .and_then(|clock| clock.active.as_ref())
        .is_some_and(|action| action.command == command && action.kind == Kind::Transform)
}

pub(crate) fn input_lock(
    req: &GameScenarioRequest,
    actor: &ActorRuntime,
    input: &str,
    now: u64,
) -> Option<u64> {
    let crate::characters::RuntimeState::Iroi(state) = &actor.character else {
        return None;
    };
    if input == "GA_Oneiroi_Melee" && state.riposte_ready {
        return Some(now);
    }
    let active = state
        .clock
        .as_ref()
        .and_then(|clock| clock.active.as_ref().map(|action| (clock, action)));
    let Some((clock, action)) = active else {
        return (input == "jump" && req.uses_source_timing()).then_some(now);
    };
    if input == "jump"
        && let Kind::Branch { stage, hold_us } = action.kind
        && stage != held::BranchStage::Stage3Full
        && now < due(clock, action, hold_us).ok()?
    {
        return Some(action.start);
    }
    due(clock, action, profile::gate(action.kind, input)).ok()
}
pub(crate) fn stop(
    actor: &mut ActorRuntime,
    queue: &mut EventQueue,
    now: u64,
) -> Result<(), String> {
    if let Some(clock) = &mut actor.character.iroi_mut()?.clock
        && let Some(action) = clock.active.take()
    {
        queue.retain(|event| !belongs(event, &action));
        clock
            .pause_packets
            .retain(|group| !action.groups.contains(group));
        if action.kind == Kind::Skill && !action.cooldown_started {
            actor.ability_cooldowns.insert(
                skill::ABILITY.into(),
                now.checked_add(3_000_000)
                    .ok_or("Iroi cancel cooldown overflow")?,
            );
        }
        if action.kind == Kind::Burst {
            burst::cancel(actor, queue, action.owner, now)?;
        }
    }
    Ok(())
}
/// Return false for routes whose native clock is still a tracked prerequisite.
pub(crate) fn cast(ctx: &mut CastContext<'_>) -> Result<bool, String> {
    let command = ctx.command_index;
    let source_timing = ctx.request.uses_source_timing();
    let hold_duration = ctx
        .request
        .hold_inputs
        .get(&command)
        .map(|h| h.duration_us)
        .unwrap_or(0);
    let stage = {
        let state = ctx.actor.character.iroi_mut()?;
        crate::characters::normal::at_boundary(
            state.normal_stage,
            state.normal_started_us,
            ctx.time_us,
        )
    };
    stop(ctx.actor, ctx.queue, ctx.time_us)?;

    let packet_id = ctx.packet_metadata.map(|p| p.damage_effect_id.as_str());
    let is_primary = packet_id == super::primary_packet(ctx.ability_id);

    if ctx.ability_id == QTE && is_primary {
        return cast_support(ctx);
    }

    if ctx.ability_id == skill::ABILITY {
        if hold_duration >= 300_000 {
            return held::cast_transform(ctx, command);
        } else if is_primary && source_timing {
            return held::cast_skill(ctx, command);
        }
    }

    if ctx.ability_id == burst::ABILITY {
        if !is_primary {
            return Err("Iroi Burst requires its modeled direct UltraSkill packet as input".into());
        }
        return held::cast_burst(ctx, command);
    }

    if packet_id == Some(super::riposte::PACKET) {
        let start = ctx.time_us;
        return cast_secondary(ctx, Kind::Riposte, super::riposte::PACKET, start);
    }
    if packet_id == Some(super::plunge::PACKET)
        && let Some(input) = ctx.request.plunge_inputs.get(&command)
    {
        let landing = ctx
            .time_us
            .checked_add(input.landing_delay_us)
            .ok_or("Iroi plunge landing time overflow")?;
        return cast_secondary(ctx, Kind::Plunge, super::plunge::PACKET, landing);
    }

    if ctx.ability_id == "GA_Oneiroi_Melee"
        || packet_id.is_some_and(super::branch::is_branch_packet)
    {
        let current_stage = if ctx
            .actor
            .character
            .iroi()?
            .normal_started_us
            .is_some_and(|prev| ctx.time_us.saturating_sub(prev) <= 2_000_000)
        {
            ctx.actor.character.iroi()?.normal_stage
        } else {
            0
        };

        let is_lucid = packet_id == Some(super::branch::BRANCH5)
            || (current_stage == 4 && hold_duration >= 200_000);
        let is_daydream = !is_lucid
            && (packet_id.is_some_and(|p| {
                matches!(
                    p,
                    super::branch::BRANCH1 | super::branch::BRANCH2 | super::branch::BRANCH3
                )
            }) || (current_stage != 4 && hold_duration >= 300_000));

        if is_lucid {
            return held::cast_lucid_dream(ctx, command, hold_duration);
        } else if is_daydream {
            return held::cast_daydream(ctx, command, hold_duration, packet_id);
        } else if is_primary && source_timing {
            return held::cast_normal(ctx, command, stage);
        }
    }

    Ok(false)
}

fn cast_secondary(
    ctx: &mut CastContext<'_>,
    kind: Kind,
    packet: &str,
    start: u64,
) -> Result<bool, String> {
    let source = OwnedAction::capture(ctx)?;
    let group = ctx.scope_primary_capped_aoe_group(packet, 12)?;
    let state = ctx.actor.character.iroi_mut()?;
    state.normal_stage = 0;
    state.normal_started_us = None;
    state.riposte_ready = false;
    let mut clock = state.clock.take().unwrap_or_default();
    clock.lag.retain_after(start);
    if kind == Kind::Riposte {
        clock.pause_packets.insert(group.clone());
    }
    clock.active = Some(Action {
        owner: ctx.actor_index,
        command: ctx.command_index,
        start,
        kind,
        source,
        groups: BTreeSet::from([group]),
        cooldown_started: false,
    });
    project(&clock, ctx.actor, ctx.queue, ctx.time_us, true)?;
    ctx.actor.character.iroi_mut()?.clock = Some(clock);
    Ok(true)
}

fn cast_support(ctx: &mut CastContext<'_>) -> Result<bool, String> {
    let source = OwnedAction::capture(ctx)?;
    ctx.cancel_primary_delivery()?;
    let state = ctx.actor.character.iroi_mut()?;
    state.normal_stage = 0;
    state.normal_started_us = None;
    state.riposte_ready = false;
    let mut clock = state.clock.take().unwrap_or_default();
    clock.lag = HitlagTracker::default();
    clock.active = Some(Action {
        owner: ctx.actor_index,
        command: ctx.command_index,
        start: ctx.time_us,
        kind: Kind::Support,
        source,
        groups: Default::default(),
        cooldown_started: false,
    });
    for (progress, notify) in [
        (SUPPORT.hit_delay_us, Notify::SupportHit),
        (784_675, Notify::SupportHeal),
    ] {
        push(
            ctx.queue,
            ctx.sequence,
            ctx.time_us,
            Event::Montage {
                owner: ctx.actor_index,
                command: ctx.command_index,
                progress,
                notify,
            },
        )?;
    }
    project(&clock, ctx.actor, ctx.queue, ctx.time_us, true)?;
    ctx.actor.character.iroi_mut()?.clock = Some(clock);
    Ok(true)
}

pub(crate) fn contact(ctx: &mut ActorHitContext<'_>) -> Result<(), String> {
    if ctx.applied_hp_loss == 0 {
        return Ok(());
    }
    if super::skill::is_ai_moon_effect(ctx.damage_effect_id) {
        let state = ctx.actor.character.iroi_mut()?;
        if !state.dream_active {
            let group = ctx
                .packet_group_id
                .ok_or("Iroi AI Moon packet has no identity")?;
            if state.moon_packets.insert(group.into()) {
                let base = super::skill::packet_moon(ctx.damage_effect_id)?
                    .ok_or("Iroi AI Moon row missing")?;
                super::skill::grant_moon(ctx.config, state, base)?;
            }
        }
        return Ok(());
    }
    if ctx.damage_effect_id == QTE_PACKET && !active_support(ctx.actor, ctx.command_index)? {
        return Ok(());
    }
    if normal_effect(ctx.damage_effect_id) && !ctx.request.uses_source_timing() {
        return Ok(());
    }
    moon(ctx)?;
    let Some((duration, delay, rate_ppm)) = profile::pause(ctx.damage_effect_id) else {
        return Ok(());
    };
    if ctx.packet_group_id.is_none() && !ctx.request.uses_source_timing() {
        return Ok(());
    }
    let Some(mut clock) = ctx.actor.character.iroi_mut()?.clock.take() else {
        return Ok(());
    };
    let group = ctx
        .packet_group_id
        .ok_or("Iroi player contact has no packet identity")?;
    if clock.pause_packets.remove(group) {
        clock
            .lag
            .add_window(HitlagWindow {
                actor_index: ctx.actor_index,
                start_real_us: ctx
                    .time_us
                    .checked_add(delay)
                    .ok_or("Iroi delayed pause overflow")?,
                duration_real_us: duration,
                dilated_rate_ppm: rate_ppm,
            })
            .map_err(|e| format!("Iroi contact pause: {e:?}"))?;
        project(&clock, ctx.actor, ctx.queue, ctx.time_us, false)?;
    }
    ctx.actor.character.iroi_mut()?.clock = Some(clock);
    Ok(())
}

pub(crate) fn active_support(
    actor: &crate::simulation::state::ActorRuntime,
    command: usize,
) -> Result<bool, String> {
    Ok(actor
        .character
        .iroi()?
        .clock
        .as_ref()
        .and_then(|clock| clock.active.as_ref())
        .is_some_and(|action| action.command == command && matches!(action.kind, Kind::Support)))
}

pub(crate) fn interrupt(
    ctx: &mut CallbackContext<'_>,
    owner: usize,
    event_index: usize,
) -> Result<crate::simulation::GameActorInterruptReceipt, String> {
    let now = ctx.state.current_time_us;
    let actor = &mut ctx.state.actors[owner];
    let before_cd = actor.ability_cooldowns.get(skill::ABILITY).copied();
    let mut receipt = crate::simulation::GameActorInterruptReceipt::unchanged(
        event_index,
        owner,
        now,
        actor.locked_until_us,
        before_cd,
    );
    if actor.hp == 0 {
        return Ok(receipt);
    }
    let Some(clock) = actor.character.iroi_mut()?.clock.as_ref() else {
        return Ok(receipt);
    };
    let Some(action) = clock.active.as_ref() else {
        return Ok(receipt);
    };
    let full = [
        "dash",
        "GA_Oneiroi_UltraSkill",
        "GA_Oneiroi_Skill",
        "GA_Oneiroi_Melee",
    ]
    .iter()
    .map(|input| profile::gate(action.kind, input))
    .max()
    .ok_or("Iroi action gate missing")?;
    if now >= due(clock, action, full)? {
        return Ok(receipt);
    }
    receipt.interrupted_command_index = Some(action.command);
    let before = ctx
        .queue
        .iter()
        .filter(|event| matches!(event.data, GameEventData::HitDelivery { .. }))
        .count();
    stop(actor, ctx.queue, now)?;
    receipt.cancelled_hit_deliveries = before
        - ctx
            .queue
            .iter()
            .filter(|event| matches!(event.data, GameEventData::HitDelivery { .. }))
            .count();
    actor.locked_until_us = now;
    let state = actor.character.iroi_mut()?;
    state.normal_stage = 0;
    state.normal_started_us = None;
    state.riposte_ready = false;
    receipt.recovery_after_us = now;
    receipt.skill_cooldown_after_us = actor.ability_cooldowns.get(skill::ABILITY).copied();
    Ok(receipt)
}

impl Clock {
    pub(crate) fn global_freeze(
        &mut self,
        owner: usize,
        start: u64,
        duration: u64,
    ) -> Result<(), String> {
        self.lag
            .add_freeze(owner, start, duration)
            .map_err(|error| error.to_string())
    }
}

impl Event {
    pub(crate) fn timer_clock(&self) -> ntesim_core::kernel::timing::ClockDomain {
        use ntesim_core::kernel::timing::ClockDomain;
        match self {
            Self::Montage { owner, command, .. } => {
                crate::simulation::timer_policy::action(*owner, *command, false)
            }
            // Born actors use World time. Hotori's replay keeps its own finite context.
            Self::Actor { owner, source, .. } if source.is_playback() => {
                crate::simulation::timer_policy::action(*owner, source.command(), false)
            }
            _ => ClockDomain::World,
        }
    }
    pub(crate) fn immediate_at_same_timestamp(&self) -> bool {
        !matches!(self, Self::LambAi { .. })
    }
}
