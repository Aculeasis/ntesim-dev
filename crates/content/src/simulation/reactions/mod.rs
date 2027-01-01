//! Esper Cycle reactions admitted by qualified adjacent-element switches
//! (B9/Q3). Damage reactions settle through the ordinary HP/death path with
//! exact arithmetic; statuses ride the shared BuffManager tags.

use super::context::EventContext;
use super::events::{GameEventData, ScheduledGameEvent};
use super::metadata::{
    ActionCategory, ActionMetadata, ActionPacketBinding, ActionPacketBindingKind,
    ActionPacketMetadata, DamageElement, InputActionRole, MetadataProvenance, PacketMetadata,
};
use super::{GameEventPayload, GameEventReceipt, GameSwitchOrigin};
use crate::characters::adler::temperance;
use crate::execution::CausalPriority;
use ntesim_core::buffs::dispatch::{
    BuffDefinition, BuffRecipient, BuffStackingScope, DecayPolicy, RefreshPolicy,
};
use ntesim_core::combat::DamageKind;
use ntesim_core::combat::exact::{ExactFraction, defense_factor, resistance_factor};
use ntesim_data::reaction_values::{ReactionDamage, ReactionResult};
use std::collections::{BTreeMap, BTreeSet};

const REACTION_DAMAGE_TAG: &str = "State.Damage.Reaction";

#[derive(
    Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, serde::Serialize, serde::Deserialize,
)]
pub enum ReactionKind {
    Blossom = 0,
    Hexed = 1,
    Scorch = 2,
    Nova = 3,
    Stain = 4,
    Remora = 5,
    Charge = 6,
    Discord = 7,
}

impl ReactionKind {
    pub const ALL: [ReactionKind; 8] = [
        ReactionKind::Blossom,
        ReactionKind::Hexed,
        ReactionKind::Scorch,
        ReactionKind::Nova,
        ReactionKind::Stain,
        ReactionKind::Remora,
        ReactionKind::Charge,
        ReactionKind::Discord,
    ];

    pub const fn index(self) -> usize {
        self as usize
    }

    pub const fn name(self) -> &'static str {
        match self {
            ReactionKind::Blossom => "Blossom",
            ReactionKind::Hexed => "Hexed",
            ReactionKind::Scorch => "Scorch",
            ReactionKind::Nova => "Nova",
            ReactionKind::Stain => "Stain",
            ReactionKind::Remora => "Remora",
            ReactionKind::Charge => "Charge",
            ReactionKind::Discord => "Discord",
        }
    }
}

impl From<ntesim_data::reaction_values::ReactionResult> for ReactionKind {
    fn from(result: ntesim_data::reaction_values::ReactionResult) -> Self {
        match result {
            ntesim_data::reaction_values::ReactionResult::Blossom => Self::Blossom,
            ntesim_data::reaction_values::ReactionResult::Hexed => Self::Hexed,
            ntesim_data::reaction_values::ReactionResult::Scorch => Self::Scorch,
            ntesim_data::reaction_values::ReactionResult::Nova => Self::Nova,
            ntesim_data::reaction_values::ReactionResult::Stain => Self::Stain,
            ntesim_data::reaction_values::ReactionResult::Remora => Self::Remora,
        }
    }
}

mod blossom;
pub(crate) use blossom::expire_bud;
mod damage;
pub(crate) mod enhancement;
pub(crate) mod hexed;
mod nova;
mod remora;
mod replacement;
mod scorch;
mod stain;

pub(crate) use blossom::{BLOSSOM_PARTY_BUD_CAP, BudGeneration, PistilEvent};
pub(super) use blossom::{create_blossom, launch_pistil, settle_pistil};
pub(crate) use damage::{ReactionSnapshot, element_from_key};
use damage::{base_with_intensity, element_resistance, settle_damage};
pub(super) use damage::{cached_reaction_metadata, fraction_greater, reaction_metadata};
pub(super) use hexed::on_hp_damage as hexed_on_hp_damage;
pub(super) use nova::{apply as apply_nova, end as end_nova, settle as settle_nova};
pub(crate) use remora::STATUS_TAG as REMORA_STATUS_TAG;
pub(crate) use remora::apply_from_owner as apply_remora_from_owner;
pub(crate) use remora::apply_from_owner_with_retrigger_control as apply_remora_from_owner_with_retrigger_control;
pub(crate) use remora::cancel_target as cancel_target_remora;
pub(crate) use remora::command_for_target as remora_command;
pub(crate) use remora::crit_rate_bonus as remora_crit_rate_bonus;
pub(crate) use remora::discard_unobserved as discard_unobserved_remora_deadlines;
pub(in crate::simulation) use remora::end as end_remora;
#[cfg(test)]
pub(in crate::simulation) use remora::remove as remove_remora;
pub(super) use replacement::{on_dot_delivery, validate_dot_replacement};
pub(super) use scorch::{
    SCORCH_DURATION_US, apply_scorch, refresh_scorch_from_word, settle_scorch_tick,
};
pub(crate) use scorch::{
    SCORCH_STATUS_ID, ScorchGeneration, ScorchTickEvent, apply_zankou_resonance_scorch,
    spread_scorch_to_target,
};
pub(crate) use stain::STATUS_TAG as STAIN_STATUS_TAG;
pub(crate) use stain::damage_multiplier as stain_multiplier;

pub(crate) fn clear_target_statuses(
    buffs: &mut ntesim_core::buffs::dispatch::BuffManager,
    target_index: usize,
) {
    hexed::clear_target(buffs, target_index);
    stain::clear_target(buffs, target_index);
    remora::clear_target(buffs, target_index);
    buffs.remove_target_buff(SCORCH_STATUS_ID, REACTION_SOURCE, &target_index.to_string());
    buffs.remove_target_buff(NOVA_STATUS_ID, REACTION_SOURCE, &target_index.to_string());
    crate::characters::adler::temperance::clear_target(buffs, target_index);
}

/// Nominal per-owner Esper Cycle pool capacity from the public mechanics
/// calculation; only registry-bound native packets accrue additional Cycle.
pub(crate) const CYCLE_CAPACITY: u64 = 100;

const SWITCH_CYCLE_COST: u64 = 100;
const NOVA_PACKET_DELAY_US: u64 = 5_000_000;
const NOVA_STATUS_US: u64 = 5_100_000;

const NOVA_STATUS_ID: &str = "ntesim.reaction.nova";
const REACTION_SOURCE: &str = "ntesim.reaction";

#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct NovaEvent {
    pub target_index: usize,
    pub generation: u64,
    pub snapshot: ReactionSnapshot,
}

#[derive(Clone, Debug)]
pub(crate) struct NovaGeneration {
    pub generation: u64,
    pub snapshot: ReactionSnapshot,
    pub expires_at_us: u64,
}

#[derive(Clone, Debug)]
enum PendingSupport {
    Switch {
        incoming: usize,
        outgoing: usize,
        snapshot: ReactionSnapshot,
    },
    Substitute {
        owner: usize,
        partner: usize,
    },
}

#[derive(Clone, Debug, Default)]
pub(crate) struct ReactionRuntime {
    pending_support: BTreeMap<usize, (ReactionResult, PendingSupport)>,
    remora: BTreeMap<usize, remora::Generation>,
    charge_ready_world_us: BTreeMap<usize, u64>,
    seed: u64,
    rng: Option<crate::rng::Rng>,
    pub(crate) temperance: Option<Box<temperance::Group>>,
    next_id: u64,
    buds: Vec<BudGeneration>,
    pub(crate) scorch: BTreeMap<usize, ScorchGeneration>,
    nova: BTreeMap<usize, BTreeMap<usize, NovaGeneration>>,
    discord_pairs: BTreeSet<(usize, u64, u64)>,
    fired_novas: BTreeSet<u64>,
    ended_novas: BTreeSet<u64>,
    pub(crate) reaction_counts: [u32; 8],
}

impl ReactionRuntime {
    fn allocate_generation(&mut self) -> u64 {
        let id = self.next_id;
        self.next_id += 1;
        id
    }

    pub(crate) fn record_reaction(&mut self, kind: ReactionKind) {
        self.reaction_counts[kind as usize] = self.reaction_counts[kind as usize].saturating_add(1);
    }

    fn newest_live_nova(&self, target_index: usize, now_us: u64) -> Option<u64> {
        self.nova
            .get(&target_index)?
            .values()
            .filter(|entry| entry.expires_at_us > now_us)
            .map(|entry| entry.generation)
            .max()
    }

    pub(crate) fn pause_world(&mut self, from: u64, delta: u64) -> Result<(), String> {
        use super::timer_state::{anchor, future};
        for scorch in self
            .scorch
            .values_mut()
            .filter(|state| state.expires_at_us > from)
        {
            anchor(&mut scorch.phase_origin_us, delta)?;
            anchor(&mut scorch.scheduled_until_us, delta)?;
            anchor(&mut scorch.expires_at_us, delta)?;
        }
        for nova in self.nova.values_mut().flat_map(BTreeMap::values_mut) {
            future(&mut nova.expires_at_us, from, delta)?;
        }
        for remora in self.remora.values_mut() {
            future(&mut remora.expires_us, from, delta)?;
        }
        Ok(())
    }
}

/// Use the newest live Nova when this application overlaps several.
/// Both generation IDs prevent repeated checks from refiring the pair.
pub(super) fn try_discord_pair(
    ctx: &mut EventContext<'_>,
    target_index: usize,
    snapshot: &ReactionSnapshot,
) -> Result<(), String> {
    let source_actor = snapshot.owner_index;
    let command_index = snapshot.command_index;
    if ctx.state.targets[target_index].hp_current == 0 {
        return Ok(());
    }
    let now_us = ctx.state.current_time_us;
    let Some(scorch) = ctx
        .state
        .reactions
        .scorch
        .get(&target_index)
        .filter(|entry| entry.expires_at_us > now_us)
        .map(|entry| entry.discord_generation)
    else {
        return Ok(());
    };
    let Some(nova) = ctx.state.reactions.newest_live_nova(target_index, now_us) else {
        return Ok(());
    };
    if !ctx
        .state
        .reactions
        .discord_pairs
        .insert((target_index, scorch, nova))
    {
        return Ok(());
    }

    ctx.state.reactions.record_reaction(ReactionKind::Discord);

    ctx.trace.detail(|| GameEventReceipt {
        time_us: now_us,
        phase: "ReactionOrBreak".into(),
        event_kind: "reaction_discord_triggered".into(),
        active_actor: ctx.state.active_actor_index,
        hit_index: None,
        from_actor: Some(source_actor),
        to_actor: None,
        energy_change: None,
        energy_fanout: None,
        data: Some(GameEventPayload {
            target_index: Some(target_index),
            scorch_generation: Some(scorch),
            nova_generation: Some(nova),
            ..Default::default()
        }),
    });

    if ctx.state.targets[target_index].break_state.is_some() {
        let fraction = ctx.request.targets[target_index]
            .break_profile
            .as_ref()
            .and_then(|profile| profile.discord_fraction)
            .ok_or_else(|| {
                format!(
                    "Discord on breakable target {target_index} requires explicit discord_fraction in its break_profile"
                )
            })?;
        let fraction = ExactFraction::from_ratio(fraction)?;
        let cap_break = crate::registry::on_discord(
            &mut crate::runtime_api::CallbackContext {
                request: ctx.request,
                state: ctx.state,
                queue: ctx.queue,
                sequence: ctx.sequence,
                trace: ctx.trace,
            },
            source_actor,
            target_index,
            command_index,
        )?;
        let broke = crate::simulation::break_state::apply_discord_gauge_loss(
            ctx.request,
            ctx.state,
            ctx.queue,
            ctx.sequence,
            ctx.trace,
            source_actor,
            target_index,
            fraction,
        )?;
        if cap_break || broke {
            crate::simulation::break_damage::schedule(
                ctx.request,
                ctx.state,
                ctx.queue,
                ctx.sequence,
                super::break_damage::BreakTrigger::Discord {
                    command_index,
                    switch_origin: snapshot.switch_origin.clone(),
                },
                target_index,
            )?;
        }
    }
    Ok(())
}

impl ReactionRuntime {
    pub(crate) fn buds(&self) -> &[BudGeneration] {
        &self.buds
    }
    pub(crate) fn supports_dot_replacement(&self, target_index: usize, now_us: u64) -> bool {
        self.scorch
            .get(&target_index)
            .is_some_and(|entry| entry.expires_at_us > now_us && entry.enhancement.is_some())
    }
    pub(super) fn new(seed: u64) -> Self {
        Self {
            seed,
            ..Self::default()
        }
    }

    const SCORCH_STREAMS: [(&str, u64); 4] = [
        ("scorch:0", 54),
        ("scorch:1", 55),
        ("scorch:2", 56),
        ("scorch:3", 57),
    ];

    pub(super) fn scorch_selector(slot: usize) -> Option<u64> {
        Self::SCORCH_STREAMS
            .get(slot)
            .map(|&(_, selector)| selector)
    }

    fn reaction_rng(&mut self) -> Result<&mut crate::rng::Rng, String> {
        if self.rng.is_none() {
            self.rng = Some(crate::rng::Rng::new(
                self.seed,
                Self::SCORCH_STREAMS
                    .into_iter()
                    .map(|(name, selector)| (name.to_owned(), selector))
                    .chain([(temperance::RNG_STREAM.into(), temperance::RNG_SELECTOR)])
                    .collect(),
            )?);
        }
        Ok(self.rng.as_mut().expect("reaction RNG initialized"))
    }

    pub(super) fn sample_scorch(
        &mut self,
        owner_index: usize,
        record_detail: bool,
    ) -> Result<(bool, Option<crate::rng::Sample>), String> {
        let rng = self.reaction_rng()?;
        let (stream, _) = *Self::SCORCH_STREAMS
            .get(owner_index)
            .ok_or("invalid Scorch owner")?;
        if record_detail {
            let sample = rng.uniform(stream, 2)?;
            Ok((sample.value == 0, Some(sample)))
        } else {
            Ok((rng.uniform_value(stream, 2)? == 0, None))
        }
    }

    pub(super) fn rng_audit(&self) -> Result<Option<serde_json::Value>, String> {
        self.rng
            .as_ref()
            .map(serde_json::to_value)
            .transpose()
            .map_err(|error| error.to_string())
    }
}

fn schedule(ctx: &mut EventContext<'_>, time_us: u64, data: GameEventData) -> Result<(), String> {
    *ctx.sequence += 1;
    ctx.queue.push(ScheduledGameEvent {
        time_us,
        priority: CausalPriority::ReactionOrBreak,
        seq: *ctx.sequence,
        data,
    });
    Ok(())
}

fn buff_stat(
    ctx: &EventContext<'_>,
    actor_index: usize,
    key: &str,
) -> Result<ExactFraction, String> {
    let buffs = super::hit::live_buff_stats(ctx.state, actor_index, &ctx.state.buffs)
        .map_err(|error| format!("reaction source modifiers failed: {error:?}"))?;
    ExactFraction::from_ratio(
        buffs
            .view()
            .get(key)
            .copied()
            .unwrap_or(crate::formula::Ratio::zero()),
    )
}

fn owner_snapshot(
    ctx: &EventContext<'_>,
    owner_index: usize,
    command_index: usize,
    switch_origin: Option<GameSwitchOrigin>,
) -> Result<ReactionSnapshot, String> {
    let owner = &ctx.request.actors[owner_index];
    Ok(ReactionSnapshot {
        command_index,
        switch_origin,
        owner_index,
        level: owner.character_level,
        cycle_intensity: cycle_intensity(ctx, owner_index)?,
        element_key: crate::registry::get_character_descriptor_by_id(&owner.character_id)?.element,
    })
}

fn cycle_intensity(ctx: &EventContext<'_>, actor_index: usize) -> Result<ExactFraction, String> {
    let config = &ctx.request.actors[actor_index];
    ExactFraction::from_ratio(config.static_stats.cycle_intensity)?.add(buff_stat(
        ctx,
        actor_index,
        "cycle_intensity",
    )?)
}

fn trace(
    ctx: &mut EventContext<'_>,
    event_kind: &str,
    from_actor: Option<usize>,
    data: impl FnOnce() -> GameEventPayload,
) {
    ctx.trace.detail(|| GameEventReceipt {
        time_us: ctx.state.current_time_us,
        phase: "ReactionOrBreak".into(),
        event_kind: event_kind.into(),
        active_actor: ctx.state.active_actor_index,
        hit_index: None,
        from_actor,
        to_actor: None,
        energy_change: None,
        energy_fanout: None,
        data: Some(data()),
    });
}

#[derive(Clone, Copy)]
pub(super) struct QualifiedSwitchReaction {
    kind: ntesim_data::reaction_values::ReactionResult,
    free_entry: bool,
}

fn qualifying_switch_reaction(
    request: &super::GameScenarioRequest,
    state: &super::state::GameSimulatorState,
    old_actor: usize,
    new_actor: usize,
    target_index: usize,
) -> Result<Option<QualifiedSwitchReaction>, String> {
    if old_actor == new_actor || state.actors[old_actor].hp == 0 || state.actors[new_actor].hp == 0
    {
        return Ok(None);
    }
    let old_element =
        crate::registry::get_character_descriptor_by_id(&request.actors[old_actor].character_id)?
            .element;
    let new_element =
        crate::registry::get_character_descriptor_by_id(&request.actors[new_actor].character_id)?
            .element;
    let (Some(old_key), Some(new_key)) = (
        element_from_key(&old_element),
        element_from_key(&new_element),
    ) else {
        return Ok(None);
    };
    let result = match ntesim_data::reaction_values::pair_result(old_key, new_key) {
        Some(
            result @ (ntesim_data::reaction_values::ReactionResult::Blossom
            | ntesim_data::reaction_values::ReactionResult::Hexed
            | ntesim_data::reaction_values::ReactionResult::Scorch
            | ntesim_data::reaction_values::ReactionResult::Nova
            | ntesim_data::reaction_values::ReactionResult::Stain
            | ntesim_data::reaction_values::ReactionResult::Remora),
        ) => result,
        _ => return Ok(None),
    };
    if state
        .targets
        .get(target_index)
        .is_none_or(|target| target.hp_current == 0)
    {
        return Ok(None);
    }
    let free_entry = crate::registry::lookup_kit(&request.actors[new_actor].character_id)
        .is_some_and(|kit| kit.free_entry(request, state, new_actor, result));
    if !free_entry && state.actors[old_actor].cycle.current() < SWITCH_CYCLE_COST {
        return Ok(None);
    }
    Ok(Some(QualifiedSwitchReaction {
        kind: result,
        free_entry,
    }))
}

fn record_switch_models(
    request: &super::GameScenarioRequest,
    state: &super::state::GameSimulatorState,
    reaction: ntesim_data::reaction_values::ReactionResult,
    target_index: usize,
) -> Result<(), String> {
    if reaction == ntesim_data::reaction_values::ReactionResult::Scorch {
        crate::registry::scorch_enhancement(request, state)?;
    }
    if reaction == ntesim_data::reaction_values::ReactionResult::Nova {
        crate::registry::validate_nova_extensions(request, state, target_index)?;
    }
    if reaction == ntesim_data::reaction_values::ReactionResult::Stain {
        crate::registry::stain_enhancement(request, state)?;
    }
    if reaction == ntesim_data::reaction_values::ReactionResult::Remora {
        crate::registry::remora_enhancement(request, state)?;
        crate::registry::validate_remora_extensions(request, state)?;
    }
    Ok(())
}

pub(super) fn validate_on_switch(
    request: &super::GameScenarioRequest,
    state: &super::state::GameSimulatorState,
    old_actor: usize,
    new_actor: usize,
    target_index: usize,
) -> Result<Option<QualifiedSwitchReaction>, String> {
    let reaction = qualifying_switch_reaction(request, state, old_actor, new_actor, target_index)?;
    if let Some(qualified) = reaction {
        let result = qualified.kind;
        record_switch_models(request, state, result, target_index)?;
        let duration = match result {
            ntesim_data::reaction_values::ReactionResult::Blossom => {
                u64::from(blossom::BLOSSOM_PISTIL_COUNT) * blossom::BLOSSOM_PISTIL_INTERVAL_US
                    + blossom::PISTIL_FLIGHT_US
            }
            ntesim_data::reaction_values::ReactionResult::Hexed => hexed::DURATION_US,
            ntesim_data::reaction_values::ReactionResult::Scorch => scorch::SCORCH_DURATION_US,
            ntesim_data::reaction_values::ReactionResult::Nova => {
                if crate::registry::validate_nova_extensions(request, state, target_index)? {
                    2 * NOVA_STATUS_US
                } else {
                    NOVA_STATUS_US
                }
            }
            ntesim_data::reaction_values::ReactionResult::Stain => {
                crate::registry::stain_enhancement(request, state)?
                    .map_or(stain::DURATION_US, |policy| policy.duration_us)
            }
            ntesim_data::reaction_values::ReactionResult::Remora => {
                crate::registry::remora_enhancement(request, state)?
                    .map_or(remora::DURATION_US, |policy| policy.duration_us)
            }
        };
        state
            .current_time_us
            .checked_add(duration)
            .ok_or("reaction deadline overflow")?;
    }
    Ok(reaction)
}

/// A pair can form or expire while the Support is in progress.
fn validate_discord_pair_admission(
    request: &super::GameScenarioRequest,
    state: &super::state::GameSimulatorState,
    reaction: ntesim_data::reaction_values::ReactionResult,
    target_index: usize,
) -> Result<(), String> {
    let Some(target) = state.targets.get(target_index) else {
        return Ok(());
    };
    if target.hp_current == 0 {
        return Ok(());
    }
    let now_us = state.current_time_us;
    let live_scorch = state
        .reactions
        .scorch
        .get(&target_index)
        .filter(|entry| entry.expires_at_us > now_us);
    let creates_new_pair = match reaction {
        // A qualified Scorch application receives a fresh pair identity even
        // when its existing generation keeps the prior tick phase.
        ntesim_data::reaction_values::ReactionResult::Scorch => state
            .reactions
            .newest_live_nova(target_index, now_us)
            .is_some(),
        // Nova always receives a fresh generation when admitted.
        ntesim_data::reaction_values::ReactionResult::Nova => live_scorch.is_some(),
        _ => false,
    };
    if !creates_new_pair {
        return Ok(());
    }

    if target.break_state.is_some() {
        if request.targets[target_index]
            .break_profile
            .as_ref()
            .and_then(|profile| profile.discord_fraction)
            .is_none()
        {
            return Err(format!(
                "Discord on breakable target {target_index} requires explicit discord_fraction in its break_profile"
            ));
        }
        crate::registry::validate_discord_extensions(request, state)?;
    }
    Ok(())
}

fn incoming_owns_reaction(
    result: ReactionResult,
    old_level: u32,
    old_ci: ExactFraction,
    new_level: u32,
    new_ci: ExactFraction,
) -> Result<bool, String> {
    let damage_kind = match result {
        ReactionResult::Blossom => ReactionDamage::Blossom,
        ReactionResult::Scorch => ReactionDamage::Scorch,
        ReactionResult::Nova => ReactionDamage::Nova,
        ReactionResult::Hexed | ReactionResult::Stain | ReactionResult::Remora => {
            return fraction_greater(&new_ci, &old_ci);
        }
    };
    let outgoing = base_with_intensity(damage_kind, old_level, old_ci)?;
    let incoming = base_with_intensity(damage_kind, new_level, new_ci)?;
    Ok(!fraction_greater(&outgoing, &incoming)?)
}

/// Capture ownership and pay once. Only a connected Support can activate the pair.
pub(super) fn admit_on_switch(
    ctx: &mut EventContext<'_>,
    command_index: usize,
    old_actor: usize,
    new_actor: usize,
    reaction: Option<QualifiedSwitchReaction>,
    support_admitted: bool,
) -> Result<(), String> {
    let Some(qualified) = reaction else {
        return Ok(());
    };
    let result = qualified.kind;
    let request = ctx.request;
    record_switch_models(
        request,
        ctx.state,
        result,
        request.aim_target(command_index),
    )?;
    let old_ci = cycle_intensity(ctx, old_actor)?;
    let new_ci = cycle_intensity(ctx, new_actor)?;
    let owner_index = if incoming_owns_reaction(
        result,
        request.actors[old_actor].character_level,
        old_ci,
        request.actors[new_actor].character_level,
        new_ci,
    )? {
        new_actor
    } else {
        old_actor
    };
    let owner_config = &request.actors[owner_index];
    let snapshot = ReactionSnapshot {
        command_index,
        switch_origin: Some(GameSwitchOrigin::EsperCycle {
            outgoing_actor_index: old_actor,
            incoming_actor_index: new_actor,
        }),
        owner_index,
        level: owner_config.character_level,
        cycle_intensity: if owner_index == old_actor {
            old_ci
        } else {
            new_ci
        },
        element_key: crate::registry::get_character_descriptor_by_id(&owner_config.character_id)?
            .element,
    };
    if qualified.free_entry {
        crate::registry::lookup_kit(&request.actors[new_actor].character_id)
            .ok_or("unbound free entry")?
            .consume_free_entry(
                &mut crate::runtime_api::CallbackContext {
                    state: ctx.state,
                    request,
                    queue: ctx.queue,
                    sequence: ctx.sequence,
                    trace: ctx.trace,
                },
                new_actor,
            )?;
    } else {
        ctx.state.actors[old_actor]
            .cycle
            .spend(SWITCH_CYCLE_COST)
            .map_err(|error| format!("Cycle spend failed: {error:?}"))?;
        ctx.state.actors[old_actor]
            .cycle_ledger
            .spend(SWITCH_CYCLE_COST)?;
    }
    if support_admitted {
        ctx.state.reactions.pending_support.insert(
            command_index,
            (
                result,
                PendingSupport::Switch {
                    incoming: new_actor,
                    outgoing: old_actor,
                    snapshot,
                },
            ),
        );
    }
    Ok(())
}

pub(super) fn admit_substitute_reaction(
    reactions: &mut ReactionRuntime,
    command_index: usize,
    owner: usize,
    partner: usize,
    result: ReactionResult,
) {
    reactions.pending_support.insert(
        command_index,
        (result, PendingSupport::Substitute { owner, partner }),
    );
}

pub(super) fn support_reaction(
    ctx: &EventContext<'_>,
    command_index: usize,
    actor: usize,
    target_index: usize,
    original_support: bool,
) -> Option<ReactionResult> {
    let (result, pending) = ctx.state.reactions.pending_support.get(&command_index)?;
    let eligible = match pending {
        PendingSupport::Switch { incoming, .. } => original_support && actor == *incoming,
        // A substitute command dispatches only the lamb's hits under Iroi's Skill.
        PendingSupport::Substitute { owner, .. } => actor == *owner,
    };
    (eligible && target_index == ctx.state.origins.aim_target(ctx.request, command_index))
        .then_some(*result)
}

pub(super) fn on_support_contact(
    ctx: &mut EventContext<'_>,
    command_index: usize,
    actor: usize,
    target_index: usize,
    original_support: bool,
) -> Result<(), String> {
    if support_reaction(ctx, command_index, actor, target_index, original_support).is_none() {
        return Ok(());
    }
    let request = ctx.request;
    let Some((result, pending)) = ctx.state.reactions.pending_support.remove(&command_index) else {
        return Ok(());
    };
    if ctx.state.targets[target_index].hp_current == 0 {
        return Ok(());
    }
    let (old_actor, new_actor, snapshot) = match pending {
        PendingSupport::Switch {
            incoming,
            outgoing,
            snapshot,
        } => (outgoing, incoming, snapshot),
        PendingSupport::Substitute { owner, partner } => {
            return direct_anima_reaction(
                ctx,
                command_index,
                owner,
                Some(GameSwitchOrigin::EsperCycle {
                    outgoing_actor_index: owner,
                    incoming_actor_index: partner,
                }),
                result,
            );
        }
    };
    validate_discord_pair_admission(request, ctx.state, result, target_index)?;
    // Participation windows do not change the already captured CI owner.
    crate::gear::on_reaction_participation(
        &mut crate::runtime_api::CallbackContext {
            state: &mut *ctx.state,
            request,
            queue: &mut *ctx.queue,
            sequence: &mut *ctx.sequence,
            trace: &mut *ctx.trace,
        },
        [old_actor, new_actor],
        &result,
    )?;
    crate::characters::zankou::skill::on_reaction_participation(
        &mut crate::runtime_api::CallbackContext {
            state: &mut *ctx.state,
            request,
            queue: &mut *ctx.queue,
            sequence: &mut *ctx.sequence,
            trace: &mut *ctx.trace,
        },
        [old_actor, new_actor],
        &result,
    )?;
    let now_us = ctx.state.current_time_us;
    record_esper_cycle(ctx, result)?;
    if matches!(result, ReactionResult::Stain | ReactionResult::Nova) {
        crate::characters::nitsa::reactions::support(
            &mut crate::runtime_api::CallbackContext {
                state: ctx.state,
                request,
                queue: ctx.queue,
                sequence: ctx.sequence,
                trace: ctx.trace,
            },
            command_index,
            target_index,
        )?;
    }
    match result {
        ReactionResult::Blossom => create_blossom(ctx, now_us, snapshot),
        ReactionResult::Scorch => apply_scorch(ctx, now_us, target_index, snapshot),
        ReactionResult::Nova => apply_nova(ctx, now_us, target_index, snapshot),
        ReactionResult::Stain => stain::apply(ctx, snapshot),
        ReactionResult::Remora => remora::apply(ctx, snapshot),
        ReactionResult::Hexed => hexed::apply(ctx, snapshot),
    }
}

pub(in crate::simulation) fn execute_hit_reaction(
    ctx: &mut EventContext<'_>,
    target_index: usize,
    command_index: usize,
    owner: usize,
    partner: usize,
    result: ntesim_data::reaction_values::ReactionResult,
) -> Result<(), String> {
    // Hyperempathy applies Nova to each hit target. A Chaos teammate
    // enables it without spending Cycle or participating in a switch.
    if result == ReactionResult::Nova {
        return nova::apply_from_owner(ctx, command_index, owner, target_index);
    }
    crate::gear::on_reaction_participation(
        &mut crate::runtime_api::CallbackContext {
            state: ctx.state,
            request: ctx.request,
            queue: ctx.queue,
            sequence: ctx.sequence,
            trace: ctx.trace,
        },
        [owner, partner],
        &result,
    )?;
    direct_anima_reaction(ctx, command_index, owner, None, result)
}

fn direct_anima_reaction(
    ctx: &mut EventContext<'_>,
    command_index: usize,
    old_actor: usize,
    switch_origin: Option<GameSwitchOrigin>,
    result: ntesim_data::reaction_values::ReactionResult,
) -> Result<(), String> {
    let request = ctx.request;
    record_switch_models(
        request,
        ctx.state,
        result,
        ctx.state.origins.aim_target(request, command_index),
    )?;
    let old_ci = cycle_intensity(ctx, old_actor)?;
    let snapshot = ReactionSnapshot {
        command_index,
        switch_origin,
        owner_index: old_actor,
        level: request.actors[old_actor].character_level,
        cycle_intensity: old_ci,
        element_key: "NATURE".into(),
    };
    let now_us = ctx.state.current_time_us;
    record_esper_cycle(ctx, result)?;
    match result {
        ntesim_data::reaction_values::ReactionResult::Blossom => {
            create_blossom(ctx, now_us, snapshot)
        }
        ntesim_data::reaction_values::ReactionResult::Hexed => hexed::apply(ctx, snapshot),
        _ => Ok(()),
    }
}

fn record_esper_cycle(ctx: &mut EventContext<'_>, result: ReactionResult) -> Result<(), String> {
    ctx.state.reactions.record_reaction(result.into());
    let mut callback = crate::runtime_api::CallbackContext {
        state: ctx.state,
        request: ctx.request,
        queue: ctx.queue,
        sequence: ctx.sequence,
        trace: ctx.trace,
    };
    crate::characters::mint::awakenings::on_reaction(&mut callback, result)?;
    crate::characters::exe::passives::reaction(&mut callback, &result)
}

pub(super) fn apply_status(
    ctx: &mut EventContext<'_>,
    target_index: usize,
    owner_index: usize,
    id: &str,
    tags: BTreeSet<String>,
    duration_us: u64,
) -> Result<(), String> {
    ctx.state
        .buffs
        .apply_reset_stacks(
            BuffDefinition {
                stacking_scope: BuffStackingScope::Shared,
                source_lifetime: Default::default(),
                source: REACTION_SOURCE.into(),
                recipient: BuffRecipient::SpecificTarget(target_index.into()),
                id: id.into(),
                duration_us: Some(duration_us),
                stat_modifiers: BTreeMap::new(),
                semantic_tags: tags,
                max_stacks: 1,
                refresh_policy: RefreshPolicy::Reset,
                decay_policy: DecayPolicy::AllAtOnce,
            },
            owner_index,
            ctx.state.mode_clock.relative_us(),
            1,
        )
        .map_err(|error| format!("reaction status application failed: {error:?}"))
}
