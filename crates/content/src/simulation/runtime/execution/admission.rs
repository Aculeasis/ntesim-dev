use super::{GameScenarioRequest, PreparedExecution};
use crate::simulation::GameEventReceipt;
impl PreparedExecution {
    pub(super) fn admit_action(
        &mut self,
        request: &GameScenarioRequest,
        prepared_packets: &[Option<crate::simulation::metadata::SharedPacketMetadata>],
        command_index: usize,
    ) -> Result<bool, String> {
        let mut ctx = self.event_context(request, prepared_packets);
        if let Some(error) = crate::simulation::admission::admit(&mut ctx, command_index)? {
            let actor_index = match request.actions[command_index] {
                crate::simulation::GameActionCommand::TargetGauge { .. } => {
                    self.state.active_actor_index
                }
                crate::simulation::GameActionCommand::InvokeAbility { actor_index, .. }
                | crate::simulation::GameActionCommand::SetMenacingGaze { actor_index, .. }
                | crate::simulation::GameActionCommand::SetCycleEnergy { actor_index, .. }
                | crate::simulation::GameActionCommand::PlayerInput { actor_index, .. } => {
                    actor_index
                }
                _ => unreachable!(),
            };
            self.reject_action(command_index, actor_index, error);
            Ok(false)
        } else {
            Ok(true)
        }
    }

    pub(in crate::simulation::runtime) fn reject_action(
        &mut self,
        command_index: usize,
        actor_index: usize,
        error: crate::simulation::rejection::AdmissionFailure,
    ) {
        self.rejected_action = Some(crate::simulation::GameRejectedAction {
            command_index,
            time_us: self.state.current_time_us,
            actor_index,
            reason: error.reason,
        });
        self.halt_diagnostic = Some(error.message);
        self.success = false;
        self.execution_completed = false;
    }
    pub(crate) fn switch_actor(
        &mut self,
        request: &GameScenarioRequest,
        prepared_packets: &[Option<crate::simulation::metadata::SharedPacketMetadata>],
        command_index: usize,
        target_actor_index: usize,
        cooldown_us: u64,
    ) -> Result<bool, String> {
        let old_actor = self.state.active_actor_index;
        use crate::runtime_api::SwitchPlan;
        let plan = crate::registry::switch_plan(request, &self.state, target_actor_index)?;
        let revive = match plan {
            SwitchPlan::Ordinary => None,
            SwitchPlan::Restore(restore) => Some(restore),
            SwitchPlan::Rejected(error) => {
                self.reject_action(command_index, old_actor, error);
                return Ok(false);
            }
            SwitchPlan::Substitute(substitute) => {
                if self.action_parries.contains_key(&command_index) {
                    self.reject_entry_parry(command_index);
                    return Ok(false);
                }
                let (reaction, receipt) = substitute.commit(
                    &mut crate::runtime_api::CallbackContext {
                        request,
                        state: &mut self.state,
                        queue: &mut self.queue,
                        sequence: &mut self.seq,
                        trace: &mut self.trace,
                    },
                    command_index,
                    old_actor,
                    target_actor_index,
                )?;
                crate::simulation::reactions::admit_substitute_reaction(
                    &mut self.state.reactions,
                    command_index,
                    old_actor,
                    target_actor_index,
                    reaction,
                );
                self.trace.detail(|| receipt);
                return Ok(true);
            }
        };
        if self.state.actors[target_actor_index].hp == 0 && revive.is_none() {
            self.reject_action(
                command_index,
                old_actor,
                crate::simulation::rejection::AdmissionFailure {
                    reason: crate::simulation::GameAdmissionReason::Other {
                        message: "target actor is defeated".into(),
                    },
                    message: format!(
                        "DEFEATED_ACTOR: cannot switch to actor {target_actor_index} at zero HP"
                    ),
                },
            );
            return Ok(false);
        }
        if old_actor == target_actor_index {
            if self.action_parries.contains_key(&command_index) {
                self.reject_entry_parry(command_index);
                return Ok(false);
            }
            if request.uses_source_admission() {
                let message = "This character is already active.";
                self.reject_action(
                    command_index,
                    old_actor,
                    crate::simulation::rejection::AdmissionFailure {
                        reason: crate::simulation::GameAdmissionReason::RotationBlock {
                            category: crate::simulation::RotationWarningKind::RedundantSwap,
                            until_us: None,
                            message: message.into(),
                        },
                        message: message.into(),
                    },
                );
                return Ok(false);
            }
            self.trace.detail(|| GameEventReceipt {
                time_us: self.state.current_time_us,
                phase: "ActionAdmission".into(),
                event_kind: "switch_actor_noop".into(),
                active_actor: old_actor,
                hit_index: None,
                from_actor: Some(old_actor),
                to_actor: Some(target_actor_index),
                energy_change: None,
                energy_fanout: None,
                data: None,
            });
            return Ok(true);
        }
        let (recovery_override, continue_redirect) = crate::registry::switch_recovery(
            request,
            &request.actors[old_actor],
            &self.state.actors[old_actor],
            self.state.current_time_us,
        )?;
        let timing = match self.state.prepare_switch_admission(
            target_actor_index,
            cooldown_us,
            recovery_override,
        ) {
            Ok(timing) => timing,
            Err(error) => {
                self.reject_action(command_index, old_actor, error);
                return Ok(false);
            }
        };
        // Entry eligibility depends on the restored ally. Keep the revival and
        // its cancelled lamb timers private until all switch checks pass.
        let mut revival = if let Some(restore) = revive {
            let mut state = self.state.clone();
            let mut queue = self.queue.clone();
            restore(
                request,
                &mut state,
                &mut queue,
                old_actor,
                target_actor_index,
            )?;
            Some((state, queue))
        } else {
            None
        };
        let (state, queue) = match &mut revival {
            Some((state, queue)) => (state, queue),
            None => (&mut self.state, &mut self.queue),
        };
        let reaction = crate::simulation::reactions::validate_on_switch(
            request,
            state,
            old_actor,
            target_actor_index,
            request.aim_target(command_index),
        )?;
        let owner_entry = crate::registry::entry_action(
            request,
            state,
            old_actor,
            target_actor_index,
            reaction.is_some(),
        )?;
        if self.action_parries.contains_key(&command_index)
            && !super::super::parry::entry_ready(
                request,
                state,
                target_actor_index,
                owner_entry.as_ref(),
            )
        {
            self.reject_entry_parry(command_index);
            return Ok(false);
        }
        state.actors[old_actor].switch_cooldown_until_us = timing.ready_at_us;
        crate::simulation::pause::leave_field(state, queue, old_actor, continue_redirect)?;
        state.active_actor_index = target_actor_index;
        if let Some((state, queue)) = revival {
            self.state = state;
            self.queue = queue;
        }
        self.trace.detail(|| GameEventReceipt {
            time_us: self.state.current_time_us,
            phase: "ActionAdmission".into(),
            event_kind: "switch_actor".into(),
            active_actor: self.state.active_actor_index,
            hit_index: None,
            from_actor: Some(old_actor),
            to_actor: Some(target_actor_index),
            energy_change: None,
            energy_fanout: None,
            data: None,
        });
        {
            let mut context = crate::runtime_api::CallbackContext {
                state: &mut self.state,
                request,
                queue: &mut self.queue,
                sequence: &mut self.seq,
                trace: &mut self.trace,
            };
            crate::registry::on_field_exit(&mut context, old_actor, continue_redirect)?;
            crate::registry::on_field_entry(
                &mut context,
                target_actor_index,
                crate::simulation::GameCausalTrigger::FieldEntry { command_index },
            )?;
            crate::gear::on_switch(&mut context, old_actor)?;
        }
        let mut ctx = self.event_context(request, prepared_packets);
        let support_admitted = if let Some(entry) = owner_entry {
            crate::simulation::support::dispatch_owner_entry(
                &mut ctx,
                command_index,
                target_actor_index,
                entry,
            )?
        } else {
            false
        };
        crate::simulation::reactions::admit_on_switch(
            &mut ctx,
            command_index,
            old_actor,
            target_actor_index,
            reaction,
            support_admitted,
        )?;
        Ok(true)
    }
}
