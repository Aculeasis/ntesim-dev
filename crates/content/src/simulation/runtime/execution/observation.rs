use super::super::report::source_quality;
use super::{BTreeMap, GameScenarioRequest, PreparedExecution};
use crate::simulation::{ExactFraction, GameScenarioReport};
use ntesim_contracts::{ENGINE_SOURCE_SHA256, ENGINE_VERSION, Quality};
impl PreparedExecution {
    pub(super) fn observe_event(&mut self, request: &GameScenarioRequest) -> Result<(), String> {
        if self.batch.is_some() {
            self.observe_batch()?;
        } else if !self.timeline.frames.is_empty() {
            self.timeline.observe(
                &self.state,
                request,
                crate::simulation::GameStateBoundary::Event {
                    ordinal: self.events_processed,
                },
                self.hit_receipts.len(),
                self.trace.len(),
            )?;
        }
        Ok(())
    }

    pub(in crate::simulation::runtime) fn observe_batch(&mut self) -> Result<(), String> {
        self.batch
            .as_mut()
            .expect("batch execution")
            .observe_boundary(
                &mut self.state,
                &mut self.hit_receipts,
                &mut self.trace,
                &mut self.action_metadata_ledger,
                &mut self.incoming_damage_receipts,
            )
    }

    pub(in crate::simulation::runtime) fn field_times(
        &self,
    ) -> Vec<ntesim_contracts::TimeBasisPair<u64>> {
        self.state
            .actors
            .iter()
            .map(|actor| ntesim_contracts::TimeBasisPair {
                relative: Some(actor.field_time_relative_us),
                absolute: Some(actor.field_time_absolute_us),
            })
            .collect()
    }

    pub(in crate::simulation::runtime) fn available_shield_hp(
        &self,
    ) -> ntesim_contracts::TimeBasisPair<f64> {
        let relative = self.state.mode_clock.relative_us();
        let absolute = self.state.current_time_us;
        ntesim_contracts::TimeBasisPair {
            relative: (relative > 0)
                .then(|| self.accumulated_relative_shield_hp_us as f64 / relative as f64),
            absolute: (absolute > 0)
                .then(|| self.accumulated_shield_hp_us as f64 / absolute as f64),
        }
    }

    pub(in crate::simulation::runtime) fn reaction_counts(&self) -> BTreeMap<String, u32> {
        crate::simulation::ReactionKind::ALL
            .into_iter()
            .filter_map(|kind| {
                let count = self.state.reactions.reaction_counts[kind as usize];
                (count > 0).then(|| (kind.name().to_string(), count))
            })
            .collect()
    }

    pub(in crate::simulation::runtime) fn into_batch(
        mut self,
        request: &GameScenarioRequest,
        seed: u64,
    ) -> Result<Option<super::super::batch::TrialRows>, String> {
        if let Some(stamina) = &mut self.state.combat_stamina {
            stamina.advance(self.state.current_time_us)?;
        }
        let quality = source_quality(request);
        if !self.success
            || !self.execution_completed
            || self.halt_diagnostic.is_some()
            || self.state.verify_invariants().is_err()
            || quality != Quality::Modeled
        {
            return Ok(None);
        }
        self.observe_batch()?;
        self.batch
            .take()
            .expect("batch execution")
            .finish(&mut self, request, seed, quality)
            .map(Some)
    }

    #[cfg(test)]
    pub(crate) fn into_report(
        self,
        request: &GameScenarioRequest,
        seed: u64,
    ) -> Result<GameScenarioReport, String> {
        let identity = request.combat_setup_identity()?;
        self.into_report_with_identity(request, seed, identity.for_seed(seed).into())
    }

    pub(crate) fn into_report_with_identity(
        mut self,
        request: &GameScenarioRequest,
        seed: u64,
        combat_setup_sha256: String,
    ) -> Result<GameScenarioReport, String> {
        if let Some(stamina) = &mut self.state.combat_stamina {
            stamina.advance(self.state.current_time_us)?;
        }
        let mut action_metadata_ledger: Vec<crate::simulation::ActionMetadataOccurrence> =
            Vec::new();
        for entry in self.action_metadata_ledger.detail.drain(..) {
            if let Some(existing) = action_metadata_ledger.iter_mut().find(|existing| {
                existing.switch_origin == entry.switch_origin
                    && existing.actor_index == entry.actor_index
                    && existing.ability_id == entry.ability_id
                    && existing.damage_effect_id == entry.damage_effect_id
                    && existing.metadata_id == entry.metadata_id
                    && existing.energy_group_id == entry.energy_group_id
            }) {
                existing.command_indices.extend(entry.command_indices);
            } else {
                action_metadata_ledger.push(entry);
            }
        }
        let proc_rng = crate::gear::proc_rng_receipts(request, &self.state.actors)?;
        self.timeline.observe(
            &self.state,
            request,
            crate::simulation::GameStateBoundary::Final,
            self.hit_receipts.len(),
            self.trace.len(),
        )?;
        let proc_selection_receipts =
            crate::gear::take_proc_selection_receipts(&mut self.state.actors);
        let invariants_passed = self.state.verify_invariants().is_ok();
        self.input_time.finish();
        let quality = source_quality(request);
        let game_dps_computed = quality == Quality::Modeled
            && self.success
            && self.execution_completed
            && invariants_passed
            && self.state.mode_clock.relative_us() > 0;
        let final_buffs = self.timeline.encode_buffs(self.state.buffs.instances());
        let reaction_counts = self.reaction_counts();
        let available_shield_hp = self.available_shield_hp();
        let field_times = self.field_times();
        let report = GameScenarioReport {
            dps_unavailable_reason: if self.state.mode_clock.relative_us() == 0 {
                Some(crate::simulation::model::GameDpsUnavailableReason::ZeroRelativeDuration)
            } else if !self.success || !self.execution_completed || !invariants_passed {
                Some(crate::simulation::model::GameDpsUnavailableReason::IncompleteExecution)
            } else if !game_dps_computed {
                Some(crate::simulation::model::GameDpsUnavailableReason::UnassessedModel)
            } else {
                None
            },
            clock_contract: request.clock_contract,
            timer_policy: request.timer_policy,
            timer_bindings: std::mem::take(&mut self.state.timer_bindings),
            timer_catalog: Some(self.timeline.timer_catalog),
            absolute_limit_us: request.absolute_limit_us,
            relative_elapsed_us: self.state.mode_clock.relative_us(),
            timer_pauses: Some(
                self.state
                    .mode_clock
                    .observed_pauses(self.state.current_time_us)
                    .map_err(|e| e.to_string())?,
            ),
            state_timeline: self.timeline.frames,
            healing_receipts: std::mem::take(&mut self.state.healing_receipts),
            limit_reached: self.limit_reached,
            input_time: self.input_time,
            autonomous_events: self.state.origins.receipts(),
            combat_stamina: self.state.combat_stamina.take(),
            player_input_receipts: std::mem::take(&mut self.state.input_receipts),
            schema_version: 1,
            content_id: request.content_id.clone(),
            status: if self.success { "ok" } else { "failed" }.into(),
            quality,
            game_dps_computed,
            evidence_catalog: std::sync::Arc::unwrap_or_clone(std::mem::take(
                &mut self.state.evidence_catalog,
            )),
            metadata_catalog: std::sync::Arc::unwrap_or_clone(std::mem::take(
                &mut self.state.metadata_catalog,
            )),
            buff_catalog: self.timeline.buff_catalog,
            success: self.success,
            execution_completed: self.execution_completed,
            pending_events: self.pending_events,
            relative_duration_us: request.relative_duration_us,
            absolute_elapsed_us: self.state.current_time_us,
            seed,
            stochastic_crit: request.stochastic_crit.clone(),
            rng: self
                .rng
                .map(serde_json::to_value)
                .transpose()
                .map_err(|e| e.to_string())?,
            proc_rng: (!proc_rng.is_empty()).then_some(serde_json::Value::Array(proc_rng)),
            reaction_rng: self.state.reactions.rng_audit()?,
            reaction_counts,
            invariants_passed,
            total_events_processed: self.events_processed,
            hits_settled: self.state.hits_settled,
            max_proc_depth_reached: self.state.max_proc_depth_reached,
            total_damage_dealt: self.state.rounded_damage_total as f64,
            total_damage_exact: ExactFraction::new(self.state.rounded_damage_total, 1)?,
            crit_overcap: std::mem::take(&mut self.hit_receipts.crit_overcap),
            hit_receipts: self.hit_receipts.into_receipts(),
            live_branch_receipts: self.live_branch_receipts,
            live_energy_wait_receipts: self.live_energy_wait_receipts,
            incoming_damage_receipts: self.incoming_damage_receipts,
            hp_cost_receipts: self.hp_cost_receipts,
            interrupt_receipts: self.interrupt_receipts,
            parry_receipts: self.parry_receipts,
            combat_transition_receipts: self.combat_transition_receipts,
            proc_selection_receipts,
            action_metadata_ledger,
            talent_projection_receipts: Vec::new(),
            final_actor_states: self.state.actor_summaries(request)?,
            structural_hp_changes: std::mem::take(&mut self.state.structural_hp_changes),
            atk_transfers: std::mem::take(&mut self.state.atk_transfers),
            final_target_states: self.state.target_summaries()?,
            final_buff_state: crate::simulation::model::GameBuffStateSummary {
                time_us: self.state.current_time_us,
                active_actor_index: self.state.active_actor_index,
                instances: final_buffs,
            },
            trace: self.trace.into_events(),
            halt_diagnostic: self.halt_diagnostic,
            rotation_warnings: self.rotation_warnings,
            rotation_blocks: request.rotation_blocks.values().cloned().collect(),
            rejected_action: self.rejected_action.map(|mut rejected| {
                // Keep the original strict admission diagnostic on the wire.
                use crate::simulation::GameAdmissionReason;
                if let GameAdmissionReason::RotationBlock { message, .. } = rejected.reason {
                    rejected.reason = GameAdmissionReason::Other { message };
                }
                rejected
            }),
            available_shield_hp,
            field_times,
            engine_version: ENGINE_VERSION.into(),
            engine_source_sha256: ENGINE_SOURCE_SHA256.into(),
            combat_setup_sha256,
        };
        report.validate_damage_parentage()?;
        report.validate_state_timeline()?;
        report.input_time.validate(report.absolute_elapsed_us)?;
        Ok(report)
    }
}
