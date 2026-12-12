use super::*;

impl GameSimulatorState {
    pub(crate) fn actor_summaries(
        &self,
        request: &GameScenarioRequest,
    ) -> Result<Vec<GameActorStateSummary>, String> {
        let mut actor_summaries = Vec::with_capacity(self.actors.len());
        for (i, a) in self.actors.iter().enumerate() {
            let fractional_resources =
                crate::registry::fractional_resource_summaries(a, self.current_time_us)?;
            let energy = a.energy_totals(self.current_time_us)?;
            actor_summaries.push(GameActorStateSummary {
                slot: i,
                character_id: request.actors[i].character_id.clone(),
                attack_mode: crate::characters::player_inputs::attack_mode(
                    &request.actors[i].character_id,
                    a,
                )
                .into(),
                hp: a.hp,
                hp_max: effective_hp_max(
                    &self.buffs,
                    a.hp_max_base,
                    &a.hp_max_static_bonus,
                    i,
                    a.hp_max,
                )
                .unwrap_or(a.hp_max),
                energy: energy.current,
                energy_capacity: a.combat_energy_capacity(),
                active_shields: a
                    .shields
                    .iter()
                    .filter(|shield| shield.expires_at_us > self.current_time_us)
                    .map(|shield| crate::simulation::GameActorShieldSummary {
                        clock_basis: ntesim_core::kernel::timing::ClockDomain::World,
                        id: shield.id.clone(),
                        source: shield.source.clone(),
                        remaining_hp: shield.remaining_hp,
                        max_hp: shield.max_hp,
                        expires_at_us: shield.expires_at_us,
                    })
                    .collect(),
                fireflies_stacks: crate::gear::active_stacks(&self.buffs, i),
                active_fireflies_stacks: crate::gear::stacks(&self.buffs, i)?,
                energy_conserved: energy.conserved,
                initial_energy: energy.initial,
                granted_energy: energy.granted,
                spent_energy: energy.spent,
                overflow_energy: energy.overflow,
                charge_remainder: (!a.charge_remainder.is_zero()).then_some(a.charge_remainder),
                cycle: a.cycle_ledger.summary(&a.cycle),
                resources: crate::registry::resource_summaries(a),
                fractional_resources,
            });
        }
        Ok(actor_summaries)
    }

    pub(crate) fn target_summaries(&self) -> Result<Vec<GameTargetStateSummary>, String> {
        use ntesim_core::buffs::dispatch::BuffDuration;
        let mut target_summaries = Vec::with_capacity(self.targets.len());
        for (j, t) in self.targets.iter().enumerate() {
            let statuses = self
                .buffs
                .instances()
                .iter()
                .filter(|buff| buff.recipient.matches_target_index(j))
                .map(|buff| {
                    let expires_at_us = match &buff.duration {
                        BuffDuration::Timed { expires_at_us, .. } => *expires_at_us,
                        BuffDuration::Permanent => {
                            return Err("target status cannot have permanent duration".into());
                        }
                    };
                    let resistance_reductions = buff
                        .stat_modifiers
                        .iter()
                        .filter_map(|(key, value)| {
                            key.strip_prefix("resistance_reduction:").map(|element| {
                                (
                                    element.to_owned(),
                                    ExactFraction {
                                        numerator: value.numerator.into(),
                                        denominator: value.denominator.into(),
                                    },
                                )
                            })
                        })
                        .collect();
                    Ok(crate::simulation::model::GameTargetStatusSummary {
                        clock_basis: ntesim_core::kernel::timing::ClockDomain::World,
                        source_actor_index: buff.owner_actor,
                        id: buff.id.clone(),
                        expires_at_us,
                        semantic_tags: buff.semantic_tags.clone(),
                        stacks: buff.stacks,
                        resistance_reductions,
                    })
                })
                .collect::<Result<Vec<_>, String>>()?;
            let attack = t
                .attack
                .zip(t.original_attack)
                .map(|(attack, original)| {
                    let reduction = crate::runtime_api::target_stat_modifier(
                        &self.buffs,
                        j,
                        self.mode_clock.relative_us(),
                        "atk_percent_reduction",
                    )?;
                    attack.sub(ExactFraction::new(original.into(), 1)?.mul(reduction)?)
                })
                .transpose()?;
            target_summaries.push(GameTargetStateSummary {
                attack,
                control_immune: t.control_immune,
                base_defense: t.base_defense,
                target_index: j,
                is_boss: t.is_boss,
                hp_current: t.hp_current,
                hp_max: t.hp_max,
                defense: t.defense,
                airborne_until_us: t.airborne_until_us,
                statuses,
                break_state: t.break_state.as_ref().map(|break_state| {
                    crate::simulation::model::GameTargetBreakStateSummary {
                        capacity: break_state.capacity,
                        gauge: break_state.gauge,
                        broken_duration_us: break_state.broken_duration_us,
                        broken_until_us: break_state.broken_until_us,
                        generation: break_state.generation,
                    }
                }),
            });
        }
        Ok(target_summaries)
    }
}
