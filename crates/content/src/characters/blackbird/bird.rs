//! One source/cast controller, with target marks and a shared count/deadline.
use crate::runtime_api::{ActorHitContext, CallbackContext, CastContext};
use crate::simulation::hit_history::SettledHit;
use crate::simulation::timer_queue::CastId;
use crate::simulation::{
    GameCausalTrigger,
    events::{GameEventData, ScheduledGameEvent},
};
use std::collections::BTreeMap;

mod packet;
pub(crate) const ABILITY: &str = "GA_BlackBird_Skill";
pub(crate) const PACKET: &str = "GE_Player_BlackBird_SkillAssist_Damage";

pub(crate) fn summon_instance(actor: &crate::simulation::state::ActorRuntime) -> Option<u64> {
    let bird = &actor.character.blackbird().ok()?.bird;
    bird.cast.map(|_| bird.generation)
}

#[derive(Clone, Debug, Default)]
pub(crate) struct Controller {
    generation: u64,
    cast: Option<CastId>,
    coordinate: usize,
    marks: BTreeMap<usize, u64>,
    accepted: u8,
    ready_us: u64,
    packets: BTreeMap<String, usize>,
    pending: Option<PendingBird>,
}

#[derive(Clone, Debug)]
struct PendingBird {
    key: usize,
    target_index: usize,
}

pub(crate) fn on_skill(ctx: &mut CastContext<'_>) -> Result<(), String> {
    let cast = ctx.queue.cast_id(ctx.actor_index, ctx.command_index);
    let bird = &mut ctx.actor.character.blackbird_mut()?.bird;
    if bird.cast == Some(cast) {
        return Ok(());
    }
    *bird = Controller {
        generation: bird
            .generation
            .checked_add(1)
            .ok_or("Blackbird bird generation overflow")?,
        cast: Some(cast),
        coordinate: ctx
            .native_array_index
            .ok_or("Blackbird bird requires invested Skill coordinate")?,
        ready_us: ctx.time_us,
        ..Default::default()
    };
    Ok(())
}

pub(crate) fn on_hit(ctx: &mut ActorHitContext<'_>) -> Result<(), String> {
    if ctx.applied_hp_loss == 0
        || !ctx.target_alive
        || ctx.damage_effect_id != "GE_Player_BlackBird_Skill_Damage"
    {
        return Ok(());
    }
    let cast = ctx.queue.cast_id(ctx.actor_index, ctx.command_index);
    let bird = &mut ctx.actor.character.blackbird_mut()?.bird;
    if bird.cast == Some(cast) {
        bird.marks.insert(
            ctx.target_index,
            ctx.time_us
                .checked_add(15_000_000)
                .ok_or("Blackbird mark expiry overflow")?,
        );
    }
    Ok(())
}

pub(crate) fn observe(
    ctx: &mut CallbackContext<'_>,
    owner: usize,
    index: usize,
    hits: &[SettledHit],
    packet_group: Option<&str>,
) -> Result<(), String> {
    if ctx.state.actors[owner].hp == 0 {
        return Ok(());
    }
    let hit = hits
        .get(index)
        .ok_or("Blackbird bird trigger has no settled hit")?;
    let now = ctx.state.current_time_us;
    if hit.actor_index == owner
        || hit.actor_index != ctx.state.active_actor_index
        || ctx.state.actors[hit.actor_index].hp == 0
        || hit.applied_hp_loss == 0
        || ctx.state.targets[hit.target_index].hp_current == 0
    {
        return Ok(());
    }
    let bird = &mut ctx.state.actors[owner].character.blackbird_mut()?.bird;
    let Some(cast) = bird.cast else {
        return Ok(());
    };
    if bird
        .marks
        .get(&hit.target_index)
        .is_none_or(|&expiry| expiry <= now)
    {
        return Ok(());
    }
    // Aimed packets settle the selected recipient first. Keep the queue slot and
    // count from the first qualifying hit, but credit the lowest marked target.
    if let Some(key) = packet_group.and_then(|group| bird.packets.get(group)) {
        if let Some(pending) = &mut bird.pending
            && pending.key == *key
            && hit.target_index < pending.target_index
        {
            ctx.state
                .origins
                .select_coordinated_hit(*key, index, hits)?;
            pending.target_index = hit.target_index;
        }
        return Ok(());
    }
    if bird.accepted >= 5 || bird.ready_us > now {
        return Ok(());
    }
    let deadline = now
        .checked_add(2_000_000)
        .ok_or("Blackbird bird deadline overflow")?;
    let generation = bird.generation;
    // Validate both real parents before consuming the controller opportunity.
    let key = ctx.state.origins.register_from_hit(
        ctx.request,
        crate::simulation::GameAutonomousEventReceipt {
            actor_index: owner,
            active_actor_index: hit.actor_index,
            ability_id: ABILITY.into(),
            time_us: now,
            trigger: GameCausalTrigger::CoordinatedHit {
                cast_command_index: cast.command_index,
                hit_index: index,
            },
            recipient_healing: None,
        },
        hits,
    )?;
    let bird = &mut ctx.state.actors[owner].character.blackbird_mut()?.bird;
    bird.accepted += 1;
    bird.ready_us = deadline;
    if let Some(group) = packet_group {
        bird.packets.insert(group.to_owned(), key);
    }
    bird.pending = Some(PendingBird {
        key,
        target_index: hit.target_index,
    });
    crate::runtime_api::increment_sequence(ctx.sequence)?;
    ctx.queue.push(ScheduledGameEvent {
        time_us: now,
        priority: ntesim_core::execution::CausalPriority::ProcCallback,
        seq: *ctx.sequence,
        data: GameEventData::Content(crate::callbacks::ContentEvent::Blackbird(
            super::events::Event::Bird {
                actor_index: owner,
                generation,
            },
        )),
    });
    Ok(())
}

pub(crate) fn deliver(
    ctx: &mut CallbackContext<'_>,
    owner: usize,
    generation: u64,
) -> Result<(), String> {
    if ctx.state.actors[owner].hp == 0 {
        return Ok(());
    }
    let bird = &mut ctx.state.actors[owner].character.blackbird_mut()?.bird;
    if bird.generation != generation {
        return Ok(());
    }
    let pending = bird
        .pending
        .take()
        .ok_or("Blackbird bird has no pending hit")?;
    if ctx.state.targets[pending.target_index].hp_current == 0 {
        return Ok(());
    }
    let coordinate = bird.coordinate;
    packet::enqueue(ctx, owner, pending.key, coordinate)
}

impl Controller {
    pub(crate) fn pause_world(&mut self, from: u64, delta: u64) -> Result<(), String> {
        crate::simulation::timer_state::future(&mut self.ready_us, from, delta)?;
        for expiry in self.marks.values_mut() {
            crate::simulation::timer_state::future(expiry, from, delta)?;
        }
        Ok(())
    }
}
