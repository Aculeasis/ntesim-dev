//! Only explicit player admission failures can be recovered. The source runner
//! decides when to retry. Native replay checks the original attempt again.
use super::{
    GameActionCommand, PreparedExecution, SourceLocation, Trial,
    actions::Parameters,
    windows::{Continuation, NextAction},
};
use crate::simulation::{
    ActorWarning, GameAdmissionReason as Reason, GameTimeContextKind, RotationBlock,
    RotationWarning, RotationWarningKind as Kind,
};

pub(super) enum Recovery {
    Retry,
    Skip,
    Halt,
}

impl PreparedExecution {
    fn block_kind(&self, name: &str, actor: usize) -> Option<Kind> {
        let rejected = self.rejected_action.as_ref()?;
        match rejected.reason {
            Reason::Cooldown { until_us } => Some(match name {
                "skill" => Kind::SkillCooldown,
                "burst" => Kind::UltimateCooldown,
                "dash" => Kind::DodgeCooldown,
                "swap" if self.state.actors[actor].switch_cooldown_until_us < until_us => {
                    Kind::SwapRestricted
                }
                "swap" => Kind::SwapCooldown,
                _ => return None,
            }),
            Reason::Recovery { .. } if name == "swap" => Some(Kind::SwapRestricted),
            Reason::Recovery { .. } => Some(Kind::InputRecovery),
            Reason::Stamina { .. } => Some(Kind::InsufficientStamina),
            Reason::Energy { .. } => Some(Kind::InsufficientEnergy),
            Reason::RotationBlock { category, .. } => Some(category),
            _ => None,
        }
    }

    fn resume_blocked_input(&mut self) {
        self.rejected_action = None;
        self.halt_diagnostic = None;
        self.success = true;
        self.execution_completed = true;
    }

    pub(in crate::simulation::runtime) fn replay_block(
        &mut self,
        block: &RotationBlock,
    ) -> Result<(), String> {
        if self.party_defeated
            || self.events_processed != block.event_ordinal
            || block.time_us != self.state.current_time_us
            || self.block_kind(&block.action, block.actor_index) != Some(block.category)
        {
            return Err("Source replay did not reproduce the blocked input.".into());
        }
        self.resume_blocked_input();
        self.record_block(block);
        Ok(())
    }

    fn record_block(&mut self, block: &RotationBlock) {
        let category = block.category;
        let groups = &mut self.rotation_warnings;
        let group = match groups.iter_mut().find(|row| row.category == category) {
            Some(row) => row,
            None => {
                groups.push(RotationWarning {
                    category,
                    affected_trials: 1,
                    actors: Vec::new(),
                });
                groups.last_mut().unwrap()
            }
        };
        let actor_index = block.actor_index;
        let row = match group
            .actors
            .iter_mut()
            .find(|row| row.actor_index == actor_index)
        {
            Some(row) => row,
            None => {
                group.actors.push(ActorWarning {
                    actor_index,
                    affected_trials: 1,
                    wait_us: 0,
                    skipped: 0,
                    lines: Vec::new(),
                    more_lines: false,
                    example: block.message.clone(),
                });
                group.actors.last_mut().unwrap()
            }
        };
        row.record_line(block.line);
        row.wait_us += block.wait_us;
        row.skipped += u64::from(block.skipped);
    }
}

impl Trial<'_> {
    /// A pending hit can fund an Ultimate. Try queued work on a private clock
    /// so an impossible threshold never consumes the rest of the rotation.
    fn queued_energy(&mut self, actor: usize, required: u64) -> Result<Option<u64>, String> {
        if self.execution.queue.peek().is_none()
            || required > self.execution.state.actors[actor].combat_energy_capacity()
        {
            return Ok(None);
        }
        let mut probe = PreparedExecution::new_with_timeline_option(
            &self.program.request,
            self.request.seed,
            &[],
            &[],
            false,
            Some(&self.program.party),
        )?;
        probe.live_source = true;
        probe.batch = None;
        probe.state = self.execution.state.clone();
        probe.queue = self.execution.queue.clone();
        probe.seq = self.execution.seq;
        probe.events_processed = self.execution.events_processed;
        probe.rng = self.execution.rng.clone();
        probe.hit_receipts = self.execution.hit_receipts.for_forecast();
        while let Some(head) = probe.queue.peek() {
            let at = head.time_us;
            if at >= probe.stop_deadline(&self.request)? {
                break;
            }
            probe.advance_to(&self.request, &self.program.limits, &self.packets, at)?;
            if !probe.success || !probe.execution_completed || probe.all_targets_defeated() {
                break;
            }
            if probe.state.actors[actor].combat_energy_whole(at)? >= required {
                return Ok(Some(at));
            }
        }
        // A successful wait replays the forecast under the live group guards.
        // A skipped input can depend on a predicted kill or proc that never
        // occurs in the live rotation. Other seeds must make their own choice.
        if probe.events_processed != self.execution.events_processed {
            self.execution.hit_receipts.group = None;
        }
        Ok(None)
    }

    // A queued effect can shorten a cooldown or move a custom energy threshold.
    // Follow the live deadline without issuing a new press at every event.
    fn wait_for_ability(&mut self, block: &RotationBlock, mut at: u64) -> Result<(), String> {
        let actor = block.actor_index;
        let index = block.command_index;
        while let Some(event) = self
            .execution
            .queue
            .peek()
            .filter(|event| event.time_us < at)
        {
            self.advance(event.time_us)?;
            if !self.execution.success
                || !self.execution.execution_completed
                || self.victory()
                || self.time_completed()
            {
                return Ok(());
            }
            let state = &self.execution.state;
            if block.category != Kind::InsufficientEnergy {
                let remaining = self
                    .observation()
                    .ability_availability(actor, &block.action)?
                    .cooldown_us;
                if remaining == 0 {
                    return Ok(());
                }
                at = state.current_time_us + remaining;
                continue;
            }
            let GameActionCommand::InvokeAbility { ability_id, .. } = &self.request.actions[index]
            else {
                return Err("Missing ability for custom energy recovery.".into());
            };
            let failure = crate::registry::resource_admission_failure(
                &self.request,
                index,
                &self.request.actors[actor],
                &state.actors[actor],
                ability_id,
                state.current_time_us,
                state.combat_stamina.as_ref(),
            );
            match failure.map(|error| error.reason) {
                Some(Reason::RotationBlock {
                    category: Kind::InsufficientEnergy,
                    until_us: Some(next),
                    ..
                }) if next > state.current_time_us => at = next,
                _ => return Ok(()),
            }
        }
        self.advance(at)
    }

    pub(super) fn recover_block(
        &mut self,
        actor: usize,
        name: &str,
        params: &Parameters,
        loc: &SourceLocation,
    ) -> Result<Recovery, String> {
        if self.program.config.options.strict
            || self.execution.party_defeated
            || params.after_us.is_some()
        {
            return Ok(Recovery::Halt);
        }
        let Some(category) = self.execution.block_kind(name, actor) else {
            return Ok(Recovery::Halt);
        };
        let rejected = self
            .execution
            .rejected_action
            .as_ref()
            .expect("blocked admission");
        let index = rejected.command_index;
        let now = rejected.time_us;
        let live_ability = match rejected.reason {
            Reason::Cooldown { .. } => matches!(name, "skill" | "burst"),
            Reason::RotationBlock { .. } => category == Kind::InsufficientEnergy,
            _ => false,
        };
        let recovery = matches!(rejected.reason, Reason::Recovery { .. });
        let deadline = match rejected.reason {
            Reason::Cooldown { until_us } | Reason::Recovery { until_us } => Some(until_us),
            Reason::RotationBlock { until_us, .. } => until_us,
            Reason::Stamina { required, .. } => self
                .execution
                .state
                .combat_stamina
                .as_ref()
                .ok_or("Missing stamina profile.")?
                .recovery_deadline(required)?,
            Reason::Energy { required, .. } => self.queued_energy(actor, required)?,
            _ => None,
        };
        if deadline.is_some_and(|at| at <= now) {
            return Ok(Recovery::Halt);
        }
        let mut block = RotationBlock {
            command_index: index,
            event_ordinal: self.execution.events_processed,
            category,
            actor_index: actor,
            action: name.into(),
            time_us: now,
            wait_us: 0,
            line: loc.line,
            skipped: deadline.is_none(),
            message: self.rejection_detail(),
        };
        self.execution.resume_blocked_input();
        let mut result = Recovery::Skip;
        if let Some(at) = deadline {
            let context = self.begin_time_context(GameTimeContextKind::InputDelay, loc);
            let waited = if live_ability {
                self.wait_for_ability(&block, at)
            } else if recovery {
                // A skipped input can leave the preceding animation active.
                // Keep following its live gate, including early cancellation.
                let active = self.execution.state.active_actor_index;
                let next = NextAction {
                    actor: &self.program.config.actors[actor].name,
                    name,
                    hold: params.hold,
                    direction: params.direction,
                    approach: params.approach,
                };
                self.advance_to_followup(active, Continuation::Known(next))
                    .and_then(|()| {
                        if self.execution.state.current_time_us == now
                            && self.execution.success
                            && self.execution.execution_completed
                        {
                            self.advance(at)
                        } else {
                            Ok(())
                        }
                    })
            } else {
                self.advance(at)
            };
            self.end_time_context(context);
            waited?;
            let end = self.execution.state.current_time_us;
            block.wait_us = end - now;
            if self.execution.success
                && self.execution.execution_completed
                && !self.victory()
                && !self.time_completed()
            {
                self.last_press_us = Some(end);
                result = Recovery::Retry;
            }
        }
        self.execution.record_block(&block);
        if self.execution.state.record_detail {
            self.request.rotation_blocks.insert(index, block);
        }
        Ok(result)
    }
}
