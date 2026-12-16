//! Only the next gate is queued. Its suffix stays here even while the gate is active.
use super::super::program::{process_live_branch, scheduled_action_index};
use super::{GameScenarioRequest, PreparedExecution};
use crate::simulation::events::{GameEventData, ScheduledGameEvent};
use crate::simulation::{GameEventPayload, GameEventReceipt, GameLiveBranch, GameLiveEnergyWait};

pub(super) struct EnergyGates {
    parked: Vec<ScheduledGameEvent>,
    pending: Option<PendingLiveEnergyWait>,
    unqueued: usize,
}

impl EnergyGates {
    pub(super) fn new(parked: Vec<ScheduledGameEvent>, count: usize) -> Self {
        Self {
            parked,
            pending: None,
            unqueued: count.saturating_sub(1),
        }
    }

    // Mid-event stops already account for the popped event. Only final
    // accounting also counts the waiting instruction itself.
    pub(super) fn deferred(&self) -> usize {
        self.parked.len() + self.unqueued
    }

    fn outstanding(&self) -> usize {
        self.deferred() + usize::from(self.pending.is_some())
    }
}

struct PendingLiveEnergyWait {
    instruction: crate::simulation::GameLiveEnergyWait,
    wait_index: usize,
    started_time_us: u64,
    receipt_index: usize,
    resume_queued: bool,
}

impl PreparedExecution {
    pub(in crate::simulation::runtime) fn waiting_for_energy(&self) -> Option<&GameLiveEnergyWait> {
        self.gates.pending.as_ref().map(|gate| &gate.instruction)
    }

    pub(in crate::simulation::runtime) fn has_gate_work(&self) -> bool {
        self.gates.outstanding() != 0
    }

    pub(super) fn process_branch(
        &mut self,
        branches: &[GameLiveBranch],
        waits: &[GameLiveEnergyWait],
        index: usize,
    ) -> Result<(), String> {
        process_live_branch(
            &self.state,
            &mut self.queue,
            branches,
            waits,
            &mut self.gates.parked,
            index,
            &mut self.live_branch_receipts,
            &mut self.trace,
        )
    }

    pub(super) fn queue_energy_resume(&mut self) -> Result<(), String> {
        if let Some(wait) = self.gates.pending.as_mut()
            && !wait.resume_queued
        {
            let now = self.state.current_time_us;
            let actor = wait.instruction.actor_index;
            let threshold = wait.instruction.energy_at_least;
            let deadline = if self.state.actors[actor].combat_energy_whole(now)? >= threshold {
                now
            } else if let Some(deadline) = self.state.energy_threshold_us(actor, threshold)?
                && self
                    .queue
                    .peek()
                    .is_none_or(|event| deadline <= event.time_us)
            {
                deadline
            } else {
                return Ok(());
            };
            self.seq += 1;
            self.queue
                .push(crate::simulation::events::ScheduledGameEvent {
                    time_us: deadline,
                    priority: crate::execution::CausalPriority::Observation,
                    seq: self.seq,
                    data: GameEventData::ResumeLiveEnergyWait,
                });
            wait.resume_queued = true;
        }
        Ok(())
    }

    pub(super) fn begin_live_energy_wait(
        &mut self,
        wait_index: usize,
        energy_waits: &[crate::simulation::GameLiveEnergyWait],
        branches: &[crate::simulation::GameLiveBranch],
    ) -> Result<(), String> {
        let instruction = &energy_waits[wait_index];
        if self.gates.pending.is_some() {
            return Err("a live energy wait started before the previous wait completed".into());
        }
        let energy_at_start = self.state.actors[instruction.actor_index]
            .combat_energy_whole(self.state.current_time_us)?;
        let receipt_index = self.live_energy_wait_receipts.len();
        self.live_energy_wait_receipts
            .push(crate::simulation::GameLiveEnergyWaitReceipt {
                started_time_us: self.state.current_time_us,
                actor_index: instruction.actor_index,
                energy_at_start,
                energy_at_least: instruction.energy_at_least,
                resumed_time_us: None,
                energy_at_resume: None,
                after_action_index: instruction.after_action_index,
                source_line: instruction.source_line,
                source_column: instruction.source_column,
            });
        self.trace.detail(|| GameEventReceipt {
            time_us: self.state.current_time_us,
            phase: "Observation".into(),
            event_kind: "live_energy_wait_started".into(),
            active_actor: self.state.active_actor_index,
            hit_index: None,
            from_actor: Some(instruction.actor_index),
            to_actor: None,
            energy_change: None,
            energy_fanout: None,
            data: Some(GameEventPayload {
                energy: Some(energy_at_start),
                threshold: Some(instruction.energy_at_least),
                ..Default::default()
            }),
        });
        self.gates.pending = Some(PendingLiveEnergyWait {
            instruction: instruction.clone(),
            wait_index,
            started_time_us: self.state.current_time_us,
            receipt_index,
            resume_queued: false,
        });
        if energy_at_start >= instruction.energy_at_least {
            self.complete_live_energy_wait(energy_waits, branches)?;
        }
        Ok(())
    }

    pub(super) fn resume_live_energy_wait(
        &mut self,
        energy_waits: &[crate::simulation::GameLiveEnergyWait],
        branches: &[crate::simulation::GameLiveBranch],
    ) -> Result<(), String> {
        let should_resume = {
            let wait = self
                .gates
                .pending
                .as_mut()
                .ok_or("live energy wait resumed without a pending wait")?;
            wait.resume_queued = false;
            self.state.actors[wait.instruction.actor_index]
                .combat_energy_whole(self.state.current_time_us)?
                >= wait.instruction.energy_at_least
        };
        if should_resume {
            self.complete_live_energy_wait(energy_waits, branches)?;
        }
        Ok(())
    }

    fn complete_live_energy_wait(
        &mut self,
        energy_waits: &[crate::simulation::GameLiveEnergyWait],
        branches: &[crate::simulation::GameLiveBranch],
    ) -> Result<(), String> {
        let wait = self
            .gates
            .pending
            .take()
            .ok_or("live energy wait completed without a pending wait")?;
        let energy_at_resume = self.state.actors[wait.instruction.actor_index]
            .combat_energy_whole(self.state.current_time_us)?;
        if energy_at_resume < wait.instruction.energy_at_least {
            self.gates.pending = Some(wait);
            return Err("live energy wait completed below its threshold".into());
        }
        let elapsed = self
            .state
            .current_time_us
            .checked_sub(wait.started_time_us)
            .ok_or("live energy wait resumed before it started")?;
        let mut parked = std::mem::take(&mut self.gates.parked);
        for event in &mut parked {
            event.time_us = event
                .time_us
                .checked_add(elapsed)
                .ok_or("live energy wait shifted an action outside the supported clock range")?;
        }
        self.release_energy_wait_segment(&wait, parked, energy_waits, branches)?;
        let receipt = self
            .live_energy_wait_receipts
            .get_mut(wait.receipt_index)
            .ok_or("live energy wait receipt was lost")?;
        receipt.resumed_time_us = Some(self.state.current_time_us);
        receipt.energy_at_resume = Some(energy_at_resume);
        self.trace.detail(|| GameEventReceipt {
            time_us: self.state.current_time_us,
            phase: "Observation".into(),
            event_kind: "live_energy_wait_resumed".into(),
            active_actor: self.state.active_actor_index,
            hit_index: None,
            from_actor: Some(wait.instruction.actor_index),
            to_actor: None,
            energy_change: None,
            energy_fanout: None,
            data: Some(GameEventPayload {
                energy: Some(energy_at_resume),
                threshold: Some(wait.instruction.energy_at_least),
                delay_us: Some(elapsed),
                ..Default::default()
            }),
        });
        Ok(())
    }

    fn release_energy_wait_segment(
        &mut self,
        wait: &PendingLiveEnergyWait,
        parked: Vec<ScheduledGameEvent>,
        energy_waits: &[crate::simulation::GameLiveEnergyWait],
        branches: &[crate::simulation::GameLiveBranch],
    ) -> Result<(), String> {
        let next_index = wait.wait_index + 1;
        let Some(next) = energy_waits.get(next_index) else {
            self.queue.extend(parked);
            return Ok(());
        };
        let mut ready = Vec::new();
        for event in parked {
            if scheduled_action_index(&event, branches)
                .is_some_and(|index| index < next.after_action_index)
            {
                ready.push(event);
            } else {
                self.gates.parked.push(event);
            }
        }
        self.queue.extend(ready);
        // A shorter branch can move the resume before the authored timestamp.
        // Preserve the gap between gates from the actual resume.
        let gap = next
            .timestamp_us
            .checked_sub(wait.instruction.timestamp_us)
            .ok_or("live energy wait timestamps are out of order")?;
        let next_time = self
            .state
            .current_time_us
            .checked_add(gap)
            .ok_or("next live energy wait exceeds the supported clock range")?;
        self.seq += 1;
        self.queue
            .push(crate::simulation::events::ScheduledGameEvent {
                time_us: next_time,
                priority: crate::execution::CausalPriority::Observation,
                seq: self.seq,
                data: GameEventData::LiveEnergyWait {
                    wait_index: next_index,
                },
            });
        self.gates.unqueued = self.gates.unqueued.saturating_sub(1);
        Ok(())
    }

    pub(super) fn finish_event_loop(
        &mut self,
        request: &GameScenarioRequest,
        source_end_us: Option<u64>,
    ) -> Result<(), String> {
        if let Some(wait) = self.gates.pending.as_ref().map(|gate| &gate.instruction) {
            self.execution_completed = false;
            if self.halt_diagnostic.is_none() {
                self.halt_diagnostic = Some(format!(
                    "LIVE_ENERGY_WAIT_PENDING: actor {} did not reach energy {} before the horizon",
                    wait.actor_index, wait.energy_at_least
                ));
            }
        }
        if self.has_gate_work() {
            self.pending_events = self
                .pending_events
                .max(self.queue.len() + self.gates.outstanding());
        }
        self.finish_stop_policy(request, source_end_us)
    }
}
