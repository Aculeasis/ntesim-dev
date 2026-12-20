use super::{GameScenarioRequest, PreparedExecution};
use crate::simulation::events::{GameEventData, HitPacket};
impl PreparedExecution {
    fn settle_dummy_combat(
        &mut self,
        request: &GameScenarioRequest,
        event_index: usize,
    ) -> Result<(), String> {
        crate::simulation::dummy::settle(
            &mut crate::runtime_api::CallbackContext {
                state: &mut self.state,
                request,
                queue: &mut self.queue,
                sequence: &mut self.seq,
                trace: &mut self.trace,
            },
            event_index,
        )
    }

    pub(crate) fn process_event(
        &mut self,
        event: GameEventData,
        request: &GameScenarioRequest,
        prepared_packets: &[Option<crate::simulation::metadata::SharedPacketMetadata>],
        branches: &[crate::simulation::GameLiveBranch],
        energy_waits: &[crate::simulation::GameLiveEnergyWait],
    ) -> Result<bool, String> {
        match event {
            GameEventData::CinematicRelease { context } => {
                crate::simulation::pause::release_cinematic(
                    &mut self.state,
                    &mut self.queue,
                    &mut self.seq,
                    context,
                )?;
            }
            GameEventData::DummyCombat { event_index } => {
                self.settle_dummy_combat(request, event_index)?;
            }
            GameEventData::ActionAdmission { command_index } => {
                if !self.admit_action(request, prepared_packets, command_index)? {
                    return Ok(false);
                }
                self.record_active_input(request, command_index);
                self.queue_action_parry(command_index)?;
            }
            GameEventData::HitDelivery {
                command_index,
                actor_index,
                target_index,
                ability_id,
                damage_effect_id,
                atk_rate,
                scaling_stat,
                metadata,
            } => self.settle_hit(
                request,
                prepared_packets,
                HitPacket {
                    command_index,
                    actor_index,
                    target_index,
                    ability_id,
                    damage_effect_id,
                    atk_rate,
                    scaling_stat,
                    resource_multiplier: 1,
                    metadata,
                },
                None,
            )?,
            GameEventData::FollowupHit {
                parent_hit_index,
                packet,
            } => {
                self.settle_hit(request, prepared_packets, *packet, Some(parent_hit_index))?;
            }
            GameEventData::TargetUnbalance {
                trigger,
                actor_index,
                target_index,
                unbal_value,
                owner_efficiency_bonus,
            } => {
                if crate::simulation::break_state::apply_unbalance(
                    request,
                    &mut self.state,
                    &mut self.queue,
                    &mut self.seq,
                    &mut self.trace,
                    actor_index,
                    target_index,
                    crate::simulation::break_state::GaugeChange {
                        unbal_value,
                        owner_efficiency_bonus,
                    },
                )? {
                    crate::simulation::break_damage::schedule(
                        request,
                        &mut self.state,
                        &mut self.queue,
                        &mut self.seq,
                        trigger,
                        target_index,
                    )?;
                }
            }
            GameEventData::TargetBreakDamage(packet) => crate::simulation::break_damage::settle(
                &mut self.event_context(request, prepared_packets),
                *packet,
            )?,
            GameEventData::TargetBreakRecovery {
                target_index,
                generation,
            } => crate::simulation::break_state::recover(
                &mut self.state,
                &mut self.trace,
                target_index,
                generation,
            )?,
            GameEventData::Content(event) => crate::callbacks::apply(
                event,
                &mut crate::runtime_api::CallbackContext {
                    state: &mut self.state,
                    request,
                    queue: &mut self.queue,
                    sequence: &mut self.seq,
                    trace: &mut self.trace,
                },
            )?,
            GameEventData::FollowUpAfterSupport { owner, command } => {
                if let Some(kit) = crate::registry::lookup_kit(&request.actors[owner].character_id)
                    && let Some(step) = kit.after_support(
                        request,
                        &mut self.state,
                        &mut self.queue,
                        owner,
                        command,
                    )?
                {
                    crate::simulation::support::dispatch_owner_entry(
                        &mut self.event_context(request, prepared_packets),
                        command,
                        owner,
                        crate::runtime_api::OwnerEntryAction::Attack(step),
                    )?;
                }
            }
            GameEventData::IncomingDamage {
                event_index,
                actor_index,
                delivered_damage,
            } => {
                self.settle_incoming_damage(request, event_index, actor_index, delivered_damage)?
            }
            GameEventData::ActorInterrupt { event_index } => {
                self.settle_interrupt(request, event_index)?;
            }
            GameEventData::ActorParry { event_index } => {
                self.settle_owner_event(request, event_index, true)?
            }
            GameEventData::CombatTransition { event_index } => {
                self.settle_owner_event(request, event_index, false)?
            }
            GameEventData::HpCost { event_index } => {
                let receipt = crate::simulation::hp_cost::settle(
                    &mut crate::runtime_api::CallbackContext {
                        state: &mut self.state,
                        request,
                        queue: &mut self.queue,
                        sequence: &mut self.seq,
                        trace: &mut self.trace,
                    },
                    event_index,
                )?;
                self.hp_cost_receipts.extend(receipt);
            }
            GameEventData::LiveBranch { branch_index } => {
                self.process_branch(branches, energy_waits, branch_index)?
            }
            GameEventData::LiveEnergyWait { wait_index } => {
                self.begin_live_energy_wait(wait_index, energy_waits, branches)?;
            }
            GameEventData::ResumeLiveEnergyWait => {
                self.resume_live_energy_wait(energy_waits, branches)?;
            }
            GameEventData::SwitchActor {
                command_index,
                target_actor_index,
                cooldown_us,
            } => {
                if !self.switch_input(
                    request,
                    prepared_packets,
                    command_index,
                    target_actor_index,
                    cooldown_us,
                )? {
                    return Ok(false);
                }
                self.queue_action_parry(command_index)?;
            }
            event @ (GameEventData::ReactionPistil(_)
            | GameEventData::ReactionPistilImpact(_)
            | GameEventData::ReactionScorchTick(_)
            | GameEventData::ReactionNovaDetonate(_)
            | GameEventData::ReactionNovaEnd(_)
            | GameEventData::ReactionRemoraEnd { .. }
            | GameEventData::ReactionScorchRefresh { .. }) => {
                self.settle_reaction_event(request, prepared_packets, event)?;
            }
        }
        if let Err(error) = self.state.verify_invariants() {
            self.halt_diagnostic = Some(format!("INVARIANT_VIOLATION: {error}"));
            self.success = false;
            self.execution_completed = false;
            return Ok(false);
        }
        self.queue_energy_resume()?;
        Ok(true)
    }

    fn settle_owner_event(
        &mut self,
        request: &GameScenarioRequest,
        event_index: usize,
        parry: bool,
    ) -> Result<(), String> {
        let mut ctx = crate::runtime_api::CallbackContext {
            state: &mut self.state,
            request,
            queue: &mut self.queue,
            sequence: &mut self.seq,
            trace: &mut self.trace,
        };
        if parry {
            let receipt = crate::simulation::parry::settle(&mut ctx, event_index)?;
            self.parry_receipts.extend(receipt);
        } else {
            let receipt = crate::simulation::combat::settle(&mut ctx, event_index)?;
            self.combat_transition_receipts.extend(receipt);
        }
        Ok(())
    }

    fn settle_interrupt(
        &mut self,
        request: &GameScenarioRequest,
        event_index: usize,
    ) -> Result<(), String> {
        let receipt = crate::simulation::interrupt::settle(
            &mut crate::runtime_api::CallbackContext {
                state: &mut self.state,
                request,
                queue: &mut self.queue,
                sequence: &mut self.seq,
                trace: &mut self.trace,
            },
            event_index,
        )?;
        self.interrupt_receipts.extend(receipt);
        Ok(())
    }

    fn settle_reaction_event(
        &mut self,
        request: &GameScenarioRequest,
        prepared_packets: &[Option<crate::simulation::metadata::SharedPacketMetadata>],
        event: GameEventData,
    ) -> Result<(), String> {
        let mut ctx = self.event_context(request, prepared_packets);
        match event {
            GameEventData::ReactionPistil(event) => {
                crate::simulation::reactions::launch_pistil(&mut ctx, event)
            }
            GameEventData::ReactionPistilImpact(event) => {
                crate::simulation::reactions::settle_pistil(&mut ctx, *event)
            }
            GameEventData::ReactionScorchTick(event) => {
                crate::simulation::reactions::settle_scorch_tick(&mut ctx, *event)
            }
            GameEventData::ReactionNovaDetonate(event) => {
                crate::simulation::reactions::settle_nova(&mut ctx, *event)
            }
            GameEventData::ReactionNovaEnd(event) => {
                crate::simulation::reactions::end_nova(&mut ctx, *event)
            }
            GameEventData::ReactionRemoraEnd {
                target_index,
                generation,
            } => crate::simulation::reactions::end_remora(&mut ctx, target_index, generation),
            GameEventData::ReactionScorchRefresh {
                source_actor_index,
                target_index,
                word_generation,
            } => crate::simulation::reactions::refresh_scorch_from_word(
                &mut ctx,
                source_actor_index,
                target_index,
                word_generation,
            ),
            _ => unreachable!("reaction dispatcher requires a reaction event"),
        }
    }

    pub(crate) fn event_context<'a>(
        &'a mut self,
        request: &'a GameScenarioRequest,
        prepared_packets: &'a [Option<crate::simulation::metadata::SharedPacketMetadata>],
    ) -> crate::simulation::context::EventContext<'a> {
        crate::simulation::context::EventContext {
            request,
            prepared_packets,
            state: &mut self.state,
            queue: &mut self.queue,
            sequence: &mut self.seq,
            trace: &mut self.trace,
            rng: &mut self.rng,
            hits: &mut self.hit_receipts,
            action_metadata_ledger: &mut self.action_metadata_ledger,
        }
    }

    fn settle_hit(
        &mut self,
        request: &GameScenarioRequest,
        prepared_packets: &[Option<crate::simulation::metadata::SharedPacketMetadata>],
        hit: HitPacket,
        parent_hit_index: Option<usize>,
    ) -> Result<(), String> {
        crate::simulation::hit::settle(
            &mut self.event_context(request, prepared_packets),
            crate::simulation::hit::HitIdentity {
                parent_hit_index,
                command_index: hit.command_index,
                actor_index: hit.actor_index,
                target_index: hit.target_index,
                resource_multiplier: hit.resource_multiplier,
            },
            hit.ability_id,
            hit.damage_effect_id,
            hit.atk_rate,
            hit.scaling_stat,
            hit.metadata,
        )
    }

    fn settle_incoming_damage(
        &mut self,
        request: &GameScenarioRequest,
        event_index: usize,
        actor_index: usize,
        delivered_damage: u64,
    ) -> Result<(), String> {
        let recipient_actor = if actor_index == usize::MAX {
            self.state.active_actor_index
        } else {
            actor_index
        };
        self.incoming_damage_receipts
            .push(crate::simulation::incoming::settle(
                &mut crate::runtime_api::CallbackContext {
                    state: &mut self.state,
                    request,
                    queue: &mut self.queue,
                    sequence: &mut self.seq,
                    trace: &mut self.trace,
                },
                event_index,
                recipient_actor,
                delivered_damage,
            )?);
        Ok(())
    }
}
