//! Successful batch trials retain numeric observations. Detailed runs retain
//! authored inputs, replay boundaries and the complete public receipt log.
mod damage;
mod group;
use super::execution::PreparedExecution;
use crate::simulation::hit_history::{HitHistory, SettledHit};
use crate::simulation::{
    GameActorDamageReceipt, GameEnergySource, GameScenarioRequest, SourceScenarioReport,
    analysis::{
        FIRST_BUCKET_US, accumulate_shield_absorption, damage_bucket_us, energy_source_remainder,
    },
    report_actions::{ActorDamage, damage_kind, player_action_kind},
};
use damage::{DamageTotals, SourceIds};
pub(in crate::simulation) use group::TrialGroup;
use ntesim_contracts::{Quality, TimeBasisPair};
use std::collections::BTreeMap;
use std::sync::Arc;

// Keep the regular batch result inline to avoid an allocation for every seed.
#[allow(clippy::large_enum_variant)]
pub enum SourceTrialOutcome {
    Completed(CompletedSourceTrial),
    Failed(Box<SourceScenarioReport>),
}

#[derive(Clone, Debug, PartialEq)]
pub struct CompletedSourceTrial {
    pub crit_overcap: Vec<crate::simulation::CritOvercap>,
    pub rotation_warnings: Vec<crate::simulation::RotationWarning>,
    pub seed: u64,
    pub quality: Quality,
    pub relative_elapsed_us: u64,
    pub absolute_elapsed_us: u64,
    pub total_damage: u128,
    pub hits: usize,
    pub events: usize,
    pub damage_by_actor: Vec<ActorDamage>,
    pub damage_by_source: BTreeMap<(usize, Arc<str>, Arc<str>), (u128, u64)>,
    pub damage_by_target: Vec<u128>,
    pub bucket_us: u64,
    pub bins: Vec<u128>,
    pub actions: Vec<BTreeMap<&'static str, u64>>,
    pub action_damage: Vec<BTreeMap<&'static str, u128>>,
    pub energy: BTreeMap<(usize, GameEnergySource, Arc<str>), (f64, f64, f64)>,
    pub final_energy: Vec<u64>,
    pub healing: [f64; 3],
    pub absorbed: f64,
    pub available_shield_hp: TimeBasisPair<f64>,
    pub reaction_counts: BTreeMap<String, u32>,
    pub field_times: Vec<TimeBasisPair<u64>>,
}

/// Keep the checked primary row and a dense ledger. Materialize the maps and
/// strings of a companion only when its result is requested in seed order.
pub(super) struct TrialRows {
    first: Option<CompletedSourceTrial>,
    remaining: Option<Box<CompanionRows>>,
    pub(super) retry: Vec<Vec<u64>>,
}

struct CompanionRows {
    common: CompletedSourceTrial,
    sources: SourceIds,
    damage: DamageTotals,
    lanes: std::vec::IntoIter<group::Lane>,
}

impl TrialRows {
    fn lanes(&self) -> &[group::Lane] {
        self.remaining
            .as_ref()
            .map_or(&[], |rows| rows.lanes.as_slice())
    }

    pub(super) fn next_seed(&self) -> Option<u64> {
        self.first
            .as_ref()
            .map(|row| row.seed)
            .or_else(|| self.lanes().first().map(|lane| lane.seed))
    }
}

impl Iterator for TrialRows {
    type Item = Result<CompletedSourceTrial, String>;

    fn next(&mut self) -> Option<Self::Item> {
        if let Some(row) = self.first.take() {
            return Some(Ok(row));
        }
        let remaining = self.remaining.as_mut()?;
        let lane = remaining.lanes.next()?;
        let mut row = remaining.common.clone();
        row.seed = lane.seed;
        row.healing = lane.healing;
        row.events = lane.events;
        for (actor, (shared, actual)) in lane.overcap_damage {
            let stat = &mut row.crit_overcap[actor];
            stat.over_damage = stat.over_damage - shared + actual;
        }
        Some(
            remaining
                .damage
                .finish(lane.column, &remaining.sources, row),
        )
    }

    fn size_hint(&self) -> (usize, Option<usize>) {
        let n = usize::from(self.first.is_some()) + self.lanes().len();
        (n, Some(n))
    }
}

impl ExactSizeIterator for TrialRows {}

/// Damage uses catalog indices during execution. Energy owns each trace kind
/// once per actor and energy source. Damage bins merge exact integers.
pub(super) struct BatchReceipts {
    hits_observed: usize,
    input_time_end_us: u64,
    source_by_packet: Vec<Option<(usize, usize)>>,
    source_ids: SourceIds,
    damage: DamageTotals,
    actions: Vec<BTreeMap<&'static str, u64>>,
    energy: BTreeMap<(usize, GameEnergySource), BTreeMap<Arc<str>, (f64, f64, f64)>>,
    healing: [f64; 3],
    absorbed: f64,
}

fn add_damage(total: &mut u128, amount: u128) -> Result<(), String> {
    *total = total
        .checked_add(amount)
        .ok_or("rounded observation overflow")?;
    Ok(())
}

impl BatchReceipts {
    pub(super) fn new(request: &GameScenarioRequest) -> Self {
        let actors = request.actors.len();
        Self {
            hits_observed: 0,
            input_time_end_us: 0,
            source_by_packet: Vec::new(),
            source_ids: BTreeMap::new(),
            damage: DamageTotals::new(request.targets.len()),
            actions: vec![BTreeMap::new(); actors],
            energy: BTreeMap::new(),
            healing: [0.; 3],
            absorbed: 0.,
        }
    }

    pub(super) fn observe_input_time(&mut self, start_us: u64, end_us: u64) -> Result<(), String> {
        if start_us != self.input_time_end_us || end_us < start_us {
            return Err(
                "Input-time intervals do not form an exclusive combat-time partition.".into(),
            );
        }
        self.input_time_end_us = end_us;
        Ok(())
    }

    fn count_action(&mut self, slot: usize, action: &'static str) -> Result<(), String> {
        let count = self
            .actions
            .get_mut(slot)
            .ok_or("invalid admitted actor")?
            .entry(action)
            .or_default();
        *count = count.checked_add(1).ok_or("action count overflow")?;
        Ok(())
    }

    fn energy_grant(&mut self, grant: crate::simulation::trace::BatchGrant) {
        let by_kind = self
            .energy
            .entry((grant.recipient_actor_index, grant.source))
            .or_default();
        let (gross, retained, overflow) = match by_kind.get_mut(grant.kind.as_ref()) {
            Some(totals) => totals,
            None => by_kind.entry(grant.kind.into()).or_default(),
        };
        *gross += grant.gross as f64;
        *retained += grant.retained as f64;
        *overflow += grant.overflow as f64;
    }

    fn source_id(
        &mut self,
        state: &crate::simulation::state::GameSimulatorState,
        actor: usize,
        packet_id: usize,
    ) -> Result<usize, String> {
        if packet_id >= self.source_by_packet.len() {
            self.source_by_packet.resize(packet_id + 1, None);
        }
        if let Some((owner, id)) = self.source_by_packet[packet_id]
            && owner == actor
        {
            return Ok(id);
        }
        let metadata = state
            .compact_packets
            .get(packet_id)
            .ok_or("invalid damage source metadata")?;
        let category = damage_kind(
            metadata.packet.packet_kind,
            metadata.action.input_role,
            metadata.action.primary_slot,
        );
        let next = self.source_ids.len();
        let id = *self
            .source_ids
            .entry((
                actor,
                Arc::from(metadata.action.ability_id.as_str()),
                Arc::from(metadata.packet.damage_effect_id.as_str()),
                category,
                metadata.packet.damage_kind == ntesim_core::combat::DamageKind::Mental,
            ))
            .or_insert(next);
        self.source_by_packet[packet_id] = Some((actor, id));
        Ok(id)
    }

    pub(super) fn observe_boundary(
        &mut self,
        state: &mut crate::simulation::state::GameSimulatorState,
        hits: &mut HitHistory,
        trace: &mut crate::simulation::GameTrace,
        admissions: &mut super::super::context::ActionAdmissions,
        incoming: &mut Vec<GameActorDamageReceipt>,
    ) -> Result<(), String> {
        let time_us = state.current_time_us;
        let start = self.hits_observed;
        let (hits, group) = hits.batch_parts();
        let grants = trace.drain_grants();
        // Timer and status events often have no numeric receipts to settle.
        if start == hits.len()
            && grants.len() == 0
            && admissions.compact.is_empty()
            && state.input_receipts.is_empty()
            && state.healing_receipts.is_empty()
            && state.companion_heals.is_empty()
            && incoming.is_empty()
        {
            return Ok(());
        }
        for index in start..hits.len() {
            let hit = &hits[index];
            if hit.time_us != time_us {
                return Err("state timeline differs from hit time".into());
            }
            crate::simulation::model::validate_hit_parent(
                hits,
                index,
                crate::simulation::hit_history::SettledHit::parentage,
            )?;
            let source = self.source_id(state, hit.actor_index, hit.metadata_id)?;
            let amounts = group.as_ref().map_or(&[][..], |g| g.damage(index));
            self.damage.record(hit, source, amounts)?;
        }
        self.hits_observed = hits.len();
        if let Some(group) = group {
            group.finish_event(self.hits_observed);
        }
        for grant in grants {
            self.energy_grant(grant);
        }
        for (actor, kind) in admissions.compact.drain(..) {
            self.count_action(actor, kind)?;
        }
        for input in state.input_receipts.drain(..) {
            self.count_action(input.actor_index, player_action_kind(input.input))?;
        }
        let actors = state.actors.len();
        for (index, heal) in state.healing_receipts.drain(..).enumerate() {
            if heal.time_us != time_us
                || heal.source_actor_index >= actors
                || heal.recipient_actor_index >= actors
                || heal.applied.checked_add(heal.excess) != Some(heal.gross)
                || heal.hp_before.checked_add(heal.applied) != Some(heal.hp_after)
            {
                return Err("state timeline healing settlement does not reconcile".into());
            }
            if let Some(active) = group {
                let bases = state
                    .companion_heals
                    .iter()
                    .find(|(range, _)| range.contains(&index))
                    .map(|(_, bases)| bases.as_slice());
                if active.record_heal(&heal, bases).is_none() {
                    *group = None;
                }
            }
            self.healing[0] += heal.gross as f64;
            self.healing[1] += heal.applied as f64;
            self.healing[2] += heal.excess as f64;
        }
        state.companion_heals.clear();
        self.absorbed = accumulate_shield_absorption(self.absorbed, incoming);
        incoming.clear();
        Ok(())
    }

    pub(super) fn finish(
        mut self,
        execution: &mut PreparedExecution,
        request: &GameScenarioRequest,
        seed: u64,
        quality: Quality,
    ) -> Result<TrialRows, String> {
        let absolute_elapsed_us = execution.state.current_time_us;
        let relative_elapsed_us = execution.state.mode_clock.relative_us();
        if self.input_time_end_us != absolute_elapsed_us {
            return Err("Input-time partition differs from elapsed combat time.".into());
        }
        let field_times = execution.field_times();
        crate::simulation::model::validate_elapsed(
            relative_elapsed_us,
            absolute_elapsed_us,
            request.relative_duration_us,
            request.absolute_limit_us,
            execution.state.actors.len(),
            &field_times,
        )?;
        if execution.state.mode_clock.absolute_us() != absolute_elapsed_us
            || execution.state.actors.len() != request.actors.len()
            || execution.state.targets.len() != request.targets.len()
        {
            return Err("missing actor states or inconsistent execution duration".into());
        }
        let mut final_energy = Vec::with_capacity(execution.state.actors.len());
        for (slot, actor) in execution.state.actors.iter().enumerate() {
            let sums = self
                .energy
                .iter()
                .filter(|((owner, _), _)| *owner == slot)
                .flat_map(|(_, kinds)| kinds.values())
                .fold((0., 0., 0.), |totals, energy| {
                    (
                        totals.0 + energy.0,
                        totals.1 + energy.1,
                        totals.2 + energy.2,
                    )
                });
            if let Some(pool) = actor.owner_energy() {
                let (source, kind) = pool.source();
                let energy = pool.totals(execution.state.current_time_us)?;
                let recovery = energy_source_remainder(energy.granted, energy.overflow, sums)?;
                if recovery.0 > 0. {
                    self.energy
                        .entry((slot, source))
                        .or_default()
                        .insert(kind.into(), recovery);
                }
                final_energy.push(energy.current);
                continue;
            }
            let retained = actor
                .granted_energy
                .checked_sub(actor.overflow_energy)
                .ok_or("energy overflow exceeds granted energy")?;
            if actor.initial_energy != request.actors[slot].initial_energy
                || actor.energy.current() > actor.energy.capacity()
                || sums
                    != (
                        actor.granted_energy as f64,
                        retained as f64,
                        actor.overflow_energy as f64,
                    )
            {
                return Err(
                    "Energy source trace does not reconcile with gross/retained/overflow ledger."
                        .to_string(),
                );
            }
            final_energy.push(actor.energy.current());
        }
        if self.hits_observed != execution.state.hits_settled {
            return Err("hit count differs from settlement ledger".into());
        }
        let common = CompletedSourceTrial {
            // Over-cap counts are shared. Variable damage is adjusted per lane.
            crit_overcap: std::mem::take(&mut execution.hit_receipts.crit_overcap),
            rotation_warnings: std::mem::take(&mut execution.rotation_warnings),
            seed,
            quality,
            relative_elapsed_us,
            absolute_elapsed_us,
            total_damage: 0,
            hits: execution.state.hits_settled,
            events: execution.events_processed,
            damage_by_actor: Vec::new(),
            damage_by_source: BTreeMap::new(),
            damage_by_target: Vec::new(),
            bucket_us: FIRST_BUCKET_US,
            bins: Vec::new(),
            actions: self.actions,
            action_damage: Vec::new(),
            energy: self
                .energy
                .into_iter()
                .flat_map(|((slot, source), kinds)| {
                    kinds
                        .into_iter()
                        .map(move |(kind, sums)| ((slot, source, kind), sums))
                })
                .collect(),
            final_energy,
            healing: self.healing,
            absorbed: self.absorbed,
            available_shield_hp: execution.available_shield_hp(),
            reaction_counts: execution.reaction_counts(),
            field_times,
        };
        self.damage.close(absolute_elapsed_us)?;
        let mut retry = Vec::new();
        let mut lanes = execution
            .hit_receipts
            .group
            .take()
            .map(|group| group.finish(&self.damage, &execution.state, common.events, &mut retry))
            .unwrap_or_default();
        let (first, remaining) = if lanes.is_empty() {
            (self.damage.finish(0, &self.source_ids, common)?, None)
        } else {
            let first = self.damage.finish(0, &self.source_ids, common.clone())?;
            self.damage.keep_companions(&mut lanes);
            (
                first,
                Some(Box::new(CompanionRows {
                    common,
                    sources: self.source_ids,
                    damage: self.damage,
                    lanes: lanes.into_iter(),
                })),
            )
        };
        if first.total_damage != execution.state.rounded_damage_total {
            return Err("damage differs from settlement ledger".into());
        }
        Ok(TrialRows {
            first: Some(first),
            retry,
            remaining,
        })
    }
}
