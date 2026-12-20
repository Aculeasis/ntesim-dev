use super::*;

impl GameSimulatorState {
    pub(in crate::simulation) fn first_living_target(&self) -> Option<usize> {
        self.targets.iter().position(|target| target.hp_current > 0)
    }

    pub(in crate::simulation) fn prepare_ability_admission(
        &self,
        actor_index: usize,
        ability_id: &str,
        energy_cost: u64,
        recovery_us: u64,
        cooldown_us: u64,
    ) -> Result<
        ntesim_core::kernel::action::TimingAdmission,
        crate::simulation::rejection::AdmissionFailure,
    > {
        self.prepare_ability_with_timing(
            actor_index,
            ability_id,
            energy_cost,
            recovery_us,
            cooldown_us,
            AbilityTimingOverrides::default(),
        )
    }

    pub(in crate::simulation) fn prepare_ability_with_timing(
        &self,
        actor_index: usize,
        ability_id: &str,
        energy_cost: u64,
        recovery_us: u64,
        cooldown_us: u64,
        overrides: AbilityTimingOverrides,
    ) -> Result<
        ntesim_core::kernel::action::TimingAdmission,
        crate::simulation::rejection::AdmissionFailure,
    > {
        if actor_index != self.active_actor_index {
            return Err(crate::simulation::rejection::AdmissionFailure {
                reason: crate::simulation::GameAdmissionReason::ActorNotActive {
                    active_actor_index: self.active_actor_index,
                },
                message: format!(
                    "ACTOR_NOT_ACTIVE: actor {actor_index} cannot invoke ability while actor {} is on field",
                    self.active_actor_index
                ),
            });
        }
        let actor = &self.actors[actor_index];
        if actor.hp == 0 {
            return Err(crate::simulation::rejection::AdmissionFailure {
                reason: crate::simulation::GameAdmissionReason::Other {
                    message: "actor is defeated".into(),
                },
                message: format!("DEFEATED_ACTOR: actor {actor_index} cannot act at zero HP"),
            });
        }
        let ready_at_us = overrides.ready_at.unwrap_or_else(|| {
            actor
                .ability_cooldowns
                .get(ability_id)
                .copied()
                .unwrap_or(0)
        });
        let timing = ntesim_core::kernel::action::TimingState {
            last_start_us: actor.last_action_start_us,
            // Owner gates describe this input family. A live continuation may
            // gate a hold/Jump after the general next-action recovery is ready.
            locked_until_us: if overrides.replace_skill_pause && self.cinematic_casts.len() == 1 {
                self.current_time_us
            } else {
                self.player_recovery_deadline(
                    actor,
                    overrides.recovery_lock.unwrap_or(actor.locked_until_us),
                )?
            },
            ready_at_us,
        }
        .prepare(ability_id, self.current_time_us, recovery_us, cooldown_us)
        .map_err(|error| {
            let reason = crate::simulation::rejection::timing_reason(&error);
            let message = match error {
            ntesim_core::kernel::action::ActionError::RecoveryLock { until } => {
                format!("ACTOR_LOCKED: actor {actor_index} is locked until {until}")
            }
            ntesim_core::kernel::action::ActionError::Cooldown { action, until } => {
                format!("ABILITY_ON_COOLDOWN: {action} on cooldown until {until}")
            }
            ntesim_core::kernel::action::ActionError::TimeReversal { last, now } => {
                format!(
                    "TIME_REVERSAL: actor {actor_index} last acted at {last}, current time is {now}"
                )
            }
            ntesim_core::kernel::action::ActionError::Overflow => {
                "actor action timing deadline overflow".into()
            }
            other => format!("ability timing admission failed: {other:?}"),
            };
            crate::simulation::rejection::AdmissionFailure { reason, message }
        })?;
        if actor.energy.current() < energy_cost {
            return Err(crate::simulation::rejection::AdmissionFailure {
                reason: crate::simulation::GameAdmissionReason::Energy {
                    required: energy_cost,
                    available: actor.energy.current(),
                },
                message: format!(
                    "RESOURCE_SHORTAGE: actor {actor_index} energy {} is insufficient for cost {energy_cost}",
                    actor.energy.current()
                ),
            });
        }
        Ok(timing)
    }

    pub(crate) fn player_recovery_deadline(
        &self,
        actor: &ActorRuntime,
        recovery_us: u64,
    ) -> Result<u64, crate::simulation::rejection::AdmissionFailure> {
        // A caller-timed packet can have no live animation. Live source and its
        // replays still wait for cinematic release after ordinary recovery ends.
        if self.action_timing == crate::simulation::GameActionTiming::Explicit
            && actor.locked_until_us <= self.current_time_us
        {
            return Ok(recovery_us);
        }
        crate::simulation::pause::player_input_deadline(self, recovery_us).map_err(|message| {
            crate::simulation::rejection::AdmissionFailure {
                reason: crate::simulation::GameAdmissionReason::TimingOverflow,
                message,
            }
        })
    }

    pub(in crate::simulation) fn prepare_switch_admission(
        &self,
        target_actor_index: usize,
        cooldown_us: u64,
        recovery_override: Option<u64>,
    ) -> Result<
        ntesim_core::kernel::action::TimingAdmission,
        crate::simulation::rejection::AdmissionFailure,
    > {
        let actor = &self.actors[self.active_actor_index];
        ntesim_core::kernel::action::TimingState {
            last_start_us: actor.last_action_start_us,
            locked_until_us: self.player_recovery_deadline(
                actor,
                recovery_override.unwrap_or(actor.locked_until_us),
            )?,
            ready_at_us: self.actors[target_actor_index]
                .switch_cooldown_until_us
                .max(actor.switch_action_locked_until_us),
        }
        .prepare("switch_actor", self.current_time_us, 0, cooldown_us)
        .map_err(|error| {
            let reason = crate::simulation::rejection::timing_reason(&error);
            let message = match error {
                ntesim_core::kernel::action::ActionError::RecoveryLock { until } => {
                    format!(
                        "ACTOR_LOCKED: cannot switch while active actor is locked until {until}"
                    )
                }
                ntesim_core::kernel::action::ActionError::Cooldown { until, .. } => {
                    format!("SWITCH_ON_COOLDOWN: switch on cooldown until {until}")
                }
                ntesim_core::kernel::action::ActionError::TimeReversal { last, now } => {
                    format!("TIME_REVERSAL: actor last acted at {last}, current time is {now}")
                }
                other => format!("switch timing admission failed: {other:?}"),
            };
            crate::simulation::rejection::AdmissionFailure { reason, message }
        })
    }
}
