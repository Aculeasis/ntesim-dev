//! Nitsa's finite montage clock. A connected packet retimes the remaining
//! deliveries, notifications and input windows of its own cast only.
mod inputs;
mod profile;

use super::{BURST, DREAD, INTO, SKILL};
use crate::callbacks::ContentEvent;
use crate::runtime_api::{ActorHitContext, CallbackContext, CastContext, OwnedAction};
use crate::simulation::{
    ExactFraction, GameActionCommand, events::GameEventData, state::ActorRuntime,
    timer_queue::EventQueue,
};
use ntesim_core::kernel::timing::HitlagTracker;
use profile::*;
use std::collections::{BTreeMap, BTreeSet};

const MELEE: &str = "GA_Nitsa_Melee";
const QTE: &str = "GA_Nitsa_QTE";
const SKILL_CD: u64 = 16_000_000;
const A3: &str = "GE_Player_Nitsa_Level3_Qiantai_1_Damage";

#[derive(Clone, Debug, Default)]
pub(crate) struct State {
    action: Option<Box<Action>>,
    dodge: Option<usize>,
    riposte_until: u64,
}

#[derive(Clone, Debug)]
struct Action {
    owner: usize,
    command: usize,
    start: u64,
    kind: Kind,
    lag: HitlagTracker,
    groups: BTreeMap<String, u64>,
    connected: BTreeSet<String>,
    final_targets: Vec<usize>,
    finisher: Option<OwnedAction>,
    cleanup: bool,
}

impl Action {
    fn deadline(&self, progress: u64) -> Result<u64, String> {
        self.lag
            .resolve_real_deadline(self.owner, self.start, progress)
            .map_err(|error| format!("Nitsa action deadline: {error}"))
    }

    fn progress(&self, data: &GameEventData) -> Option<u64> {
        match data {
            GameEventData::HitDelivery { metadata, .. } => self
                .groups
                .get(metadata.binding.energy_group_id.as_ref()?)
                .copied(),
            GameEventData::Content(ContentEvent::NitsaClock(event))
                if event.owner == self.owner && event.command == self.command =>
            {
                Some(event.marker.progress())
            }
            _ => None,
        }
    }

    fn project(&self, queue: &mut EventQueue, now: u64) -> Result<(), String> {
        queue.update_events_in_place(
            |event| self.progress(&event.data).is_some(),
            |due, event| {
                if due <= now {
                    return Ok(None);
                }
                self.progress(&event.data)
                    .map(|progress| self.deadline(progress))
                    .transpose()
            },
        )
    }

    fn cancel(&self, queue: &mut EventQueue, now: u64) {
        queue.retain_raw(|time, event| {
            if time <= now || self.progress(&event.data).is_none() {
                return true;
            }
            matches!(&event.data, GameEventData::HitDelivery { damage_effect_id, .. }
                if launched(damage_effect_id, time - now))
        });
    }
}

fn launched(effect: &str, remaining: u64) -> bool {
    // DamageTriggerActorDataTable delays start at the independent actor spawn.
    matches!(effect, D1_END if remaining <= 420_000) || matches!(effect, D3 if remaining <= 400_000)
}

impl State {
    pub(crate) fn freeze(&mut self, owner: usize, start: u64, duration: u64) -> Result<(), String> {
        if let Some(action) = &mut self.action {
            action
                .lag
                .add_freeze(owner, start, duration)
                .map_err(|e| e.to_string())?;
        }
        Ok(())
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Marker {
    Cooldown,
    Debuff,
    SingleTarget,
    CheckmateEnd,
    BurstEnd,
    Replaced,
}

impl Marker {
    fn progress(self) -> u64 {
        match self {
            Self::Cooldown => 212_925,
            Self::Debuff => 395_613,
            Self::SingleTarget => 2_018_164,
            Self::CheckmateEnd => 2_192_327,
            Self::BurstEnd => 5_736_050,
            Self::Replaced => 0,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct Event {
    owner: usize,
    command: usize,
    marker: Marker,
}

impl Event {
    pub(crate) fn timer_clock(&self) -> ntesim_core::kernel::timing::ClockDomain {
        if self.marker == Marker::Replaced {
            // EndAbility cleanup must not wait on the incoming cinematic.
            return ntesim_core::kernel::timing::ClockDomain::Absolute;
        }
        crate::simulation::timer_policy::action(self.owner, self.command, false)
    }
}

fn schedule(ctx: &mut CastContext<'_>, marker: Marker) -> Result<(), String> {
    let time = ctx
        .time_us
        .checked_add(marker.progress())
        .ok_or("Nitsa marker overflow")?;
    ctx.enqueue_content(
        time,
        crate::execution::CausalPriority::BuffTickOrExpiry,
        ContentEvent::NitsaClock(Event {
            owner: ctx.actor_index,
            command: ctx.command_index,
            marker,
        }),
    )
}

pub(crate) fn notify(ctx: &mut CallbackContext<'_>, event: Event) -> Result<(), String> {
    let Event {
        owner,
        command,
        marker,
    } = event;
    let actor = &mut ctx.state.actors[owner];
    if actor.hp == 0 {
        return Ok(());
    }
    if marker == Marker::Replaced {
        return super::finish(ctx, owner, command, true);
    }
    let Some(action) = actor
        .character
        .nitsa_mut()?
        .timing
        .action
        .as_mut()
        .filter(|action| action.command == command)
    else {
        return Ok(());
    };
    match marker {
        Marker::Replaced => unreachable!(),
        Marker::Cooldown => {
            let until = ctx
                .state
                .current_time_us
                .checked_add(SKILL_CD)
                .ok_or("Nitsa Sow Fear cooldown overflow")?;
            actor.ability_cooldowns.insert(SKILL.into(), until);
            Ok(())
        }
        Marker::Debuff => super::checkmate_debuff(ctx, owner),
        Marker::SingleTarget => {
            let (Some(source), &[target]) =
                (action.finisher.take(), action.final_targets.as_slice())
            else {
                return Ok(());
            };
            if ctx.state.targets[target].hp_current == 0 {
                return Ok(());
            }
            source.with_cast(ctx, owner, target, |cast| {
                let group = cast.schedule_native_capped_aoe_packet(A3, cast.time_us, 1)?;
                if let Some(active) = &mut cast.actor.character.nitsa_mut()?.timing.action {
                    active.groups.insert(group, marker.progress());
                }
                Ok(())
            })
        }
        Marker::CheckmateEnd | Marker::BurstEnd => {
            action.cleanup = false;
            super::finish(ctx, owner, command, marker == Marker::CheckmateEnd)
        }
    }
}

fn schedule_packets(ctx: &mut CastContext<'_>, action: &mut Action) -> Result<(), String> {
    let kind = action.kind;
    let (first, delay) = kind.hits()[0];
    let switched = kind == Kind::Support
        && matches!(
            ctx.request.actions.get(ctx.command_index),
            Some(GameActionCommand::SwitchActor { .. })
        );
    let cap = kind.cap();
    if switched {
        // The registry has expanded the switch Support across its living recipients.
        action.groups = ctx.packet_anchors("Nitsa Support", &[delay])?;
        return Ok(());
    }
    if ctx
        .packet_metadata
        .is_none_or(|packet| packet.damage_effect_id != first)
    {
        ctx.replace_native_primary_packet(first)?;
    }
    if kind == Kind::Air {
        let flight = ctx
            .request
            .plunge_inputs
            .get(&ctx.command_index)
            .ok_or("Nitsa plunge requires an explicit landing")?;
        let factor =
            ExactFraction::from_ratio(flight.height_bonus)?.add(ExactFraction::new(1, 1)?)?;
        ctx.scale_primary_coefficient(PLUNGE, factor)?;
        action.start = ctx
            .time_us
            .checked_add(flight.landing_delay_us)
            .ok_or("Nitsa landing overflow")?;
    }
    let timing = ctx.request.uses_source_timing();
    if timing {
        ctx.set_primary_timing(
            action.deadline(delay)? - ctx.time_us,
            action.deadline(kind.gates().recovery)? - ctx.time_us,
        )?;
    }
    let primary = ctx.scope_primary_capped_aoe_group(first, cap)?;
    action.groups.insert(primary, delay);
    let state = ctx.actor.character.nitsa()?;
    let (psyche, mental) = (state.burst_self, state.burst_resolve);
    let mut add = |effect: &str, progress: u64| -> Result<(), String> {
        let at = if timing {
            action.deadline(progress)?
        } else {
            ctx.hit_time_us
        };
        let group = ctx.schedule_native_capped_aoe_packet(effect, at, cap)?;
        action.groups.insert(group, progress);
        Ok(())
    };
    for &(effect, progress) in &kind.hits()[1..] {
        add(effect, progress)?;
    }
    if kind == Kind::Burst {
        if psyche > 0 {
            add("GE_Player_Nitsa_UltraSkill_PsycheDamage", 5_341_519)?;
        }
        if mental > 0 {
            add("GE_Player_Nitsa_UltraSkill_PsychicallyDamage", 5_341_519)?;
        }
    }
    Ok(())
}

pub(crate) fn cast(ctx: &mut CastContext<'_>) -> Result<(), String> {
    let effect = ctx
        .packet_metadata
        .map_or("", |packet| packet.damage_effect_id.as_str());
    let stage = crate::characters::normal::source_stage(ctx)
        .unwrap_or(ctx.actor.character.nitsa()?.normal_stage);
    let Some(kind) = Kind::select(effect, stage) else {
        return Ok(());
    };
    if kind == Kind::Checkmate && !ctx.request.hold_inputs.contains_key(&ctx.command_index) {
        return Err("Nitsa Checkmate requires a held Normal".into());
    }
    let state = ctx.actor.character.nitsa_mut()?;
    let previous = state.timing.action.take();
    state.timing.dodge = None;
    state.timing.riposte_until = 0;
    if let Kind::Normal(stage) = kind {
        state.normal_stage = (stage + 1) % 5;
        state.normal_started_us = Some(ctx.time_us);
    } else {
        state.normal_stage = 0;
        state.normal_started_us = None;
    }
    if let Some(previous) = previous {
        previous.cancel(ctx.queue, ctx.time_us);
        if previous.cleanup && previous.kind == Kind::Checkmate {
            ctx.enqueue_content(
                ctx.time_us,
                crate::execution::CausalPriority::BuffTickOrExpiry,
                ContentEvent::NitsaClock(Event {
                    owner: ctx.actor_index,
                    command: previous.command,
                    marker: Marker::Replaced,
                }),
            )?;
        }
    }
    let mut action = Action {
        owner: ctx.actor_index,
        command: ctx.command_index,
        kind,
        start: ctx.time_us,
        lag: HitlagTracker::default(),
        groups: BTreeMap::new(),
        connected: BTreeSet::new(),
        final_targets: Vec::new(),
        finisher: None,
        cleanup: matches!(kind, Kind::Checkmate | Kind::Burst),
    };
    schedule_packets(ctx, &mut action)?;
    match kind {
        Kind::Sow if !ctx.is_playback() => schedule(ctx, Marker::Cooldown)?,
        Kind::Checkmate => {
            if ctx.config.awakening.has_effect(1) {
                schedule(ctx, Marker::Debuff)?;
            }
            if ctx.config.awakening.has_effect(3) {
                action.finisher = Some(OwnedAction::capture(ctx)?);
                schedule(ctx, Marker::SingleTarget)?;
            }
            schedule(ctx, Marker::CheckmateEnd)?;
        }
        Kind::Burst => schedule(ctx, Marker::BurstEnd)?,
        _ => {}
    }
    ctx.actor.character.nitsa_mut()?.timing.action = Some(Box::new(action));
    Ok(())
}

pub(crate) fn contact(ctx: &mut ActorHitContext<'_>) -> Result<(), String> {
    let Some(group) = ctx.packet_group_id else {
        return Ok(());
    };
    let Some(action) = &mut ctx.actor.character.nitsa_mut()?.timing.action else {
        return Ok(());
    };
    if ctx.applied_hp_loss == 0 || !action.groups.contains_key(group) {
        return Ok(());
    }
    if ctx.damage_effect_id == FINAL && action.finisher.is_some() {
        action.final_targets.push(ctx.target_index);
    }
    let Some((duration_real_us, dilated_rate_ppm)) = pause(ctx.damage_effect_id) else {
        return Ok(());
    };
    if !ctx.request.uses_source_timing() || !action.connected.insert(group.into()) {
        return Ok(());
    }
    action
        .lag
        .add_window(ntesim_core::kernel::timing::HitlagWindow {
            actor_index: ctx.actor_index,
            start_real_us: ctx.time_us,
            duration_real_us,
            dilated_rate_ppm,
        })
        .map_err(|e| format!("Nitsa hit pause: {e}"))?;
    action.project(ctx.queue, ctx.time_us)?;
    if action.kind == Kind::Support {
        ctx.actor.switch_action_locked_until_us = action.deadline(action.kind.gates().switch)?;
    }
    ctx.actor.locked_until_us = action.deadline(action.kind.gates().recovery)?;
    Ok(())
}
