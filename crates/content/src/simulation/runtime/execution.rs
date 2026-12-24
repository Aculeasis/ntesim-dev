mod admission;
mod delivery;
mod gates;
mod observation;

use crate::execution::{CausalPriority, ExecutionLimits};
use crate::rng::Rng;
use crate::simulation::GameScenarioRequest;
use crate::simulation::state::GameSimulatorState;
use crate::simulation::timer_queue::{EventQueue as BinaryHeap, HeadKind};
use std::collections::BTreeMap;

pub(crate) struct PreparedExecution {
    pub(super) rotation_warnings: Vec<crate::simulation::RotationWarning>,
    pub(super) live_source: bool,
    pub(super) timeline: crate::simulation::timeline::Recorder,
    pub(super) batch: Option<super::batch::BatchReceipts>,
    pub(crate) limit_reached: Option<crate::simulation::GameExecutionLimit>,
    pub(super) input_time: crate::simulation::GameTimeLedger,
    pub(super) active_input: Option<usize>,
    vitals: Option<crate::simulation::vitals::Snapshot>,
    pub(crate) state: GameSimulatorState,
    pub(crate) queue: BinaryHeap,
    pub(crate) seq: u64,
    gates: gates::EnergyGates,
    pub(crate) rng: Option<Rng>,
    pub(crate) hit_receipts: crate::simulation::hit_history::HitHistory,
    pub(crate) incoming_damage_receipts: Vec<crate::simulation::GameActorDamageReceipt>,
    pub(crate) hp_cost_receipts: Vec<crate::simulation::GameActorHpCostReceipt>,
    pub(crate) interrupt_receipts: Vec<crate::simulation::GameActorInterruptReceipt>,
    pub(crate) parry_receipts: Vec<crate::simulation::GameActorParryReceipt>,
    pub(super) action_parries: BTreeMap<usize, usize>,
    pub(crate) combat_transition_receipts: Vec<crate::simulation::GameActorCombatTransitionReceipt>,
    pub(crate) live_branch_receipts: Vec<crate::simulation::GameLiveBranchReceipt>,
    pub(crate) live_energy_wait_receipts: Vec<crate::simulation::GameLiveEnergyWaitReceipt>,
    pub(super) action_metadata_ledger: crate::simulation::context::ActionAdmissions,
    pub(crate) trace: crate::simulation::GameTrace,
    pub(crate) pending_events: usize,
    pub(crate) halt_diagnostic: Option<String>,
    pub(crate) rejected_action: Option<crate::simulation::GameRejectedAction>,
    pub(super) party_defeated: bool,
    pub(crate) success: bool,
    pub(crate) execution_completed: bool,
    pub(crate) events_processed: usize,
    pub(crate) accumulated_shield_hp_us: u128,
    pub(crate) accumulated_relative_shield_hp_us: u128,
}

impl PreparedExecution {
    pub(crate) fn new(
        request: &GameScenarioRequest,
        seed: u64,
        branches: &[crate::simulation::GameLiveBranch],
        energy_waits: &[crate::simulation::GameLiveEnergyWait],
    ) -> Result<Self, String> {
        Self::new_with_timeline_option(request, seed, branches, energy_waits, true, None)
    }

    pub(crate) fn new_with_timeline_option(
        request: &GameScenarioRequest,
        seed: u64,
        branches: &[crate::simulation::GameLiveBranch],
        energy_waits: &[crate::simulation::GameLiveEnergyWait],
        record_timeline: bool,
        party: Option<&crate::simulation::state::PreparedParty>,
    ) -> Result<Self, String> {
        let rng = request
            .stochastic_crit
            .as_ref()
            .map(|policy| Rng::new(seed, policy.actor_sequences.clone()))
            .transpose()?;
        let mut state = GameSimulatorState::new_with_seed(request, seed, record_timeline, party);
        for (config, actor) in request.actors.iter().zip(&mut state.actors) {
            crate::registry::initialize_actor(config, actor, request)?;
        }
        for (actor_index, config) in request.actors.iter().enumerate() {
            crate::registry::initialize_team_effect(
                config,
                actor_index,
                &mut state.buffs,
                request,
            )?;
        }
        state.verify_invariants()?;

        let (mut queue, mut seq, parked_energy_actions) =
            crate::simulation::queue::initial_queue(request, branches, energy_waits);
        let mut trace = crate::simulation::GameTrace::new(record_timeline);
        crate::gear::initialize(&mut crate::runtime_api::CallbackContext {
            state: &mut state,
            request,
            queue: &mut queue,
            sequence: &mut seq,
            trace: &mut trace,
        })?;
        {
            let active_index = state.active_actor_index;
            let mut context = crate::runtime_api::CallbackContext {
                state: &mut state,
                request,
                queue: &mut queue,
                sequence: &mut seq,
                trace: &mut trace,
            };
            crate::registry::initialize_combat(&mut context)?;
            crate::registry::on_field_entry(
                &mut context,
                active_index,
                crate::simulation::GameCausalTrigger::InitialState,
            )?;
        }
        let mut timeline = crate::simulation::timeline::Recorder::default();
        if record_timeline {
            timeline.observe(
                &state,
                request,
                crate::simulation::GameStateBoundary::Initial,
                0,
                trace.len(),
            )?;
        }
        let mut hit_receipts = crate::simulation::hit_history::HitHistory::new(record_timeline);
        if request.relaxed_crit {
            hit_receipts
                .crit_overcap
                .resize(request.actors.len(), Default::default());
        }
        let execution = Self {
            live_source: request.source_exhausted
                && request.action_admission_order
                    == crate::simulation::GameActionAdmissionOrder::AfterSettledEvents,
            timeline,
            batch: (!record_timeline).then(|| super::batch::BatchReceipts::new(request)),
            limit_reached: None,
            input_time: Default::default(),
            active_input: None,
            vitals: crate::registry::observes_vitals(request).then(Default::default),
            state,
            queue,
            seq,
            gates: gates::EnergyGates::new(parked_energy_actions, energy_waits.len()),
            rng,
            hit_receipts,
            incoming_damage_receipts: Vec::new(),
            hp_cost_receipts: Vec::new(),
            interrupt_receipts: Vec::new(),
            parry_receipts: Vec::new(),
            action_parries: super::parry::index(request),
            combat_transition_receipts: Vec::new(),
            live_branch_receipts: Vec::new(),
            live_energy_wait_receipts: Vec::new(),
            action_metadata_ledger: Default::default(),
            trace,
            pending_events: 0,
            halt_diagnostic: None,
            rotation_warnings: Vec::new(),
            rejected_action: None,
            party_defeated: false,
            success: true,
            execution_completed: true,
            events_processed: 0,
            accumulated_shield_hp_us: 0,
            accumulated_relative_shield_hp_us: 0,
        };
        Ok(execution)
    }

    pub(crate) fn all_targets_defeated(&self) -> bool {
        !self.state.targets.is_empty() && self.state.first_living_target().is_none()
    }

    pub(crate) fn process_events(
        &mut self,
        request: &GameScenarioRequest,
        limits: &ExecutionLimits,
        prepared_packets: &[Option<crate::simulation::metadata::SharedPacketMetadata>],
        branches: &[crate::simulation::GameLiveBranch],
        energy_waits: &[crate::simulation::GameLiveEnergyWait],
    ) -> Result<(), String> {
        let source_end_us = super::stopping::victory_source_end(request);
        self.process_events_to(
            request,
            limits,
            prepared_packets,
            branches,
            energy_waits,
            source_end_us,
        )?;
        self.finish_event_loop(request, source_end_us)
    }

    /// Settle a source continuation's deadline, including all equal-time causal
    /// work. An empty gap advances once; it does not create scheduler events.
    pub(super) fn advance_to(
        &mut self,
        request: &GameScenarioRequest,
        limits: &ExecutionLimits,
        packets: &[Option<crate::simulation::metadata::SharedPacketMetadata>],
        deadline_us: u64,
    ) -> Result<(), String> {
        if deadline_us < self.state.current_time_us || deadline_us > request.absolute_limit_us {
            return Err("source deadline outside the current combat interval".into());
        }
        self.process_events_to(request, limits, packets, &[], &[], Some(deadline_us))?;
        if self.success && !self.all_targets_defeated() {
            let deadline_us = deadline_us.min(self.stop_deadline(request)?);
            self.advance_idle(request, deadline_us)?;
        }
        Ok(())
    }

    pub(super) fn advance_idle(
        &mut self,
        request: &GameScenarioRequest,
        time_us: u64,
    ) -> Result<(), String> {
        self.advance_clock(request, time_us)?;
        if let Some(stamina) = &mut self.state.combat_stamina {
            stamina.advance(time_us)?;
        }
        self.state.expire_buffs(&mut self.trace);
        Ok(())
    }

    fn process_events_to(
        &mut self,
        request: &GameScenarioRequest,
        limits: &ExecutionLimits,
        prepared_packets: &[Option<crate::simulation::metadata::SharedPacketMetadata>],
        branches: &[crate::simulation::GameLiveBranch],
        energy_waits: &[crate::simulation::GameLiveEnergyWait],
        deadline_us: Option<u64>,
    ) -> Result<(), String> {
        while let Some(head) = self
            .queue
            .peek()
            .filter(|event| deadline_us.is_none_or(|deadline| event.time_us <= deadline))
        {
            if self.victory_settled(request, head) {
                break;
            }
            let bound = self.stop_deadline(request)?;
            let clips_input = request.stop == crate::simulation::GameStopPolicy::Time
                && head.time_us == bound
                && matches!(head.kind, HeadKind::Admission | HeadKind::EnergyWait { .. });
            if clips_input && head.priority == CausalPriority::ActionAdmission {
                // A scheduled input must not hide an already-issued hit or its
                // children at the endpoint. Keep the input pending for reporting.
                let mut input = self.queue.pop().expect("clipped admission");
                input.priority = CausalPriority::Observation;
                self.queue.push(input);
                continue;
            }
            if head.time_us > bound || clips_input {
                self.advance_clock(request, bound)?;
                self.stop_at_horizon(request, head);
                break;
            }
            let event = self.queue.pop().expect("in-horizon event");
            if (self.events_processed as u64) >= limits.max_events {
                // Live source can advance across an empty gap before enqueuing
                // the first admission that exceeds the budget.
                if let Some(halt) = &request.source_halt
                    && matches!(
                        halt.kind,
                        crate::simulation::GameSourceHaltKind::EventLimit { .. }
                    )
                    && halt.time_us > self.state.current_time_us
                    && halt.time_us <= event.time_us
                {
                    self.advance_idle(request, halt.time_us)?;
                }
                self.limit_reached = Some(crate::simulation::GameExecutionLimit::EventCount {
                    limit: limits.max_events,
                });
                self.record_pending_events();
                self.halt_diagnostic = Some(format!(
                    "Simulation event budget exhausted: limit {} events processed. The run stopped before settling the next event.",
                    limits.max_events
                ));
                self.success = false;
                self.execution_completed = false;
                break;
            }
            self.events_processed += 1;
            if let Some(snapshot) = &mut self.vitals {
                snapshot.capture(&self.state)?;
            }
            // Enqueue order depends on whether future commands were supplied up front.
            let trigger =
                crate::simulation::vitals::trigger(&event.data, self.events_processed as u64);
            self.advance_idle(request, event.time_us)?;
            let replay = self.queue.event_replay().map(|context| {
                (
                    context,
                    crate::characters::replay_clock::begin_callback(&mut self.state, context),
                )
            });
            let expected_block = match &event.data {
                crate::simulation::events::GameEventData::ActionAdmission { command_index }
                | crate::simulation::events::GameEventData::SwitchActor { command_index, .. } => {
                    request.rotation_blocks.get(command_index)
                }
                _ => None,
            };
            let continuing = self.process_event(
                event.data,
                request,
                prepared_packets,
                branches,
                energy_waits,
            );
            if let Some((context, control)) = replay {
                crate::characters::replay_clock::finish_callback(
                    &mut self.state,
                    &self.queue,
                    context,
                    control,
                );
            }
            self.queue.end_event();
            let continuing = continuing?;
            if continuing && expected_block.is_some() {
                return Err("Source replay unexpectedly admitted a blocked input.".into());
            }
            if continuing && let Some(snapshot) = &self.vitals {
                self.party_defeated = snapshot.settle(
                    &mut crate::runtime_api::CallbackContext {
                        state: &mut self.state,
                        request,
                        queue: &mut self.queue,
                        sequence: &mut self.seq,
                        trace: &mut self.trace,
                    },
                    trigger,
                )?;
            }
            while let Some(actor) = self
                .state
                .cinematic_casts
                .keys()
                .copied()
                .find(|&actor| self.state.actors[actor].hp == 0)
            {
                crate::simulation::pause::cancel_cinematic(
                    &mut self.state,
                    &mut self.queue,
                    actor,
                    None,
                )?;
            }
            self.queue.sync(&self.state.mode_clock)?;
            self.queue
                .set_bud_stop_exception(self.state.actors.iter().any(|actor| {
                    actor.hp > 0
                        && actor
                            .character
                            .keeps_buds_running(self.state.current_time_us)
                }));
            self.observe_event(request)?;
            if self.party_defeated {
                self.halt_diagnostic =
                    Some("PARTY_DEFEATED: No controllable party member remains.".into());
                self.success = false;
                self.execution_completed = false;
                self.pending_events = self.pending_event_count();
                break;
            }
            if !continuing {
                if let Some(block) = expected_block {
                    self.replay_block(block)?;
                    continue;
                }
                break;
            }
        }
        Ok(())
    }

    pub(super) fn record_pending_events(&mut self) {
        self.pending_events = self.pending_event_count() + 1;
        self.execution_completed = false;
    }

    pub(super) fn pending_event_count(&self) -> usize {
        self.queue.len() + self.gates.deferred()
    }
}

#[cfg(test)]
#[path = "execution_discord_tests.rs"]
mod discord_tests;
