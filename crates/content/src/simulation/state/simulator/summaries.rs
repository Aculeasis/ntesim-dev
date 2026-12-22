use super::*;

impl GameSimulatorState {
    pub(crate) fn actor_summaries(
        &self,
        request: &GameScenarioRequest,
    ) -> Result<Vec<GameActorStateSummary>, String> {
        let mut summaries = Vec::with_capacity(self.actors.len());
        self.write_actor_summaries(request, &mut summaries)?;
        Ok(summaries)
    }

    pub(crate) fn write_actor_summaries(
        &self,
        request: &GameScenarioRequest,
        summaries: &mut Vec<GameActorStateSummary>,
    ) -> Result<(), String> {
        let modifiers = HpMaxModifiers::new(&self.buffs);
        summaries.truncate(self.actors.len());
        for (i, a) in self.actors.iter().enumerate() {
            let (
                mut character_id,
                mut attack_mode,
                mut resources,
                mut fractional_resources,
                mut active_fireflies_stacks,
                mut active_shields,
            ) = summaries
                .get_mut(i)
                .map(|old| {
                    (
                        std::mem::take(&mut old.character_id),
                        std::mem::take(&mut old.attack_mode),
                        std::mem::take(&mut old.resources),
                        std::mem::take(&mut old.fractional_resources),
                        std::mem::take(&mut old.active_fireflies_stacks),
                        std::mem::take(&mut old.active_shields),
                    )
                })
                .unwrap_or_default();
            crate::registry::write_resource_summaries(
                a,
                self.current_time_us,
                &mut resources,
                &mut fractional_resources,
            )?;
            let energy = a.energy_totals(self.current_time_us)?;
            character_id.clone_from(&request.actors[i].character_id);
            crate::characters::player_inputs::attack_mode(a).clone_into(&mut attack_mode);
            let fireflies_stacks =
                crate::gear::write_fireflies_stacks(&self.buffs, i, &mut active_fireflies_stacks)?;
            active_shields.clear();
            active_shields.extend(
                a.shields
                    .iter()
                    .filter(|shield| shield.expires_at_us > self.current_time_us)
                    .map(|shield| crate::simulation::GameActorShieldSummary {
                        clock_basis: ntesim_core::kernel::timing::ClockDomain::World,
                        id: shield.id.clone(),
                        source: shield.source.clone(),
                        remaining_hp: shield.remaining_hp,
                        max_hp: shield.max_hp,
                        expires_at_us: shield.expires_at_us,
                    }),
            );
            let summary = GameActorStateSummary {
                slot: i,
                character_id,
                attack_mode,
                hp: a.hp,
                hp_max: modifiers.for_actor(i, a).unwrap_or(a.hp_max),
                energy: energy.current,
                energy_capacity: a.combat_energy_capacity(),
                active_shields,
                fireflies_stacks,
                active_fireflies_stacks,
                energy_conserved: energy.conserved,
                initial_energy: energy.initial,
                granted_energy: energy.granted,
                spent_energy: energy.spent,
                overflow_energy: energy.overflow,
                charge_remainder: (!a.charge_remainder.is_zero()).then_some(a.charge_remainder),
                cycle: a.cycle_ledger.summary(&a.cycle),
                resources,
                fractional_resources,
            };
            if let Some(slot) = summaries.get_mut(i) {
                *slot = summary;
            } else {
                summaries.push(summary);
            }
        }
        Ok(())
    }

    pub(crate) fn target_summaries(&self) -> Result<Vec<GameTargetStateSummary>, String> {
        (0..self.targets.len())
            .map(|index| self.target_summary(index, true))
            .collect()
    }

    pub(crate) fn update_target_summaries(
        &self,
        previous: &mut [GameTargetStateSummary],
        buffs_changed: bool,
    ) -> Result<Vec<GameTargetStateSummary>, String> {
        let mut changes = Vec::new();
        for (index, prev) in previous.iter_mut().enumerate() {
            let mut next = self.target_summary(index, buffs_changed)?;
            // Statuses project stored instances only. Live attack, HP and
            // break state still need to be sampled at every event boundary.
            if !buffs_changed {
                let statuses = std::mem::take(&mut prev.statuses);
                if *prev == next {
                    prev.statuses = statuses;
                    continue;
                }
                next.statuses = statuses;
            } else if *prev == next {
                continue;
            }
            if changes.is_empty() {
                changes.reserve_exact(1);
            }
            *prev = next;
            changes.push(prev.clone());
        }
        Ok(changes)
    }

    fn target_summary(
        &self,
        j: usize,
        include_statuses: bool,
    ) -> Result<GameTargetStateSummary, String> {
        use ntesim_core::buffs::dispatch::BuffDuration;
        let t = &self.targets[j];
        let statuses = if include_statuses {
            self.buffs
                .target_instances(j)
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
                .collect::<Result<Vec<_>, String>>()?
        } else {
            Vec::new()
        };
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
        Ok(GameTargetStateSummary {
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
        })
    }
}
