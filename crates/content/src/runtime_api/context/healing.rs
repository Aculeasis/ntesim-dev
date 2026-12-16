use super::*;

impl CallbackContext<'_> {
    pub(crate) fn settle_healing(
        &mut self,
        source_actor: usize,
        recipient_actor: usize,
        base_heal: ExactFraction,
    ) -> Result<HealingSettlement, String> {
        let recipient = self
            .state
            .actors
            .get(recipient_actor)
            .ok_or("healing recipient actor is out of bounds")?;
        let before_hp = recipient.hp;
        if !crate::registry::body_present(self.state, recipient_actor) {
            // A stored HP balance is not a healing target, even for an overheal.
            return Ok(HealingSettlement {
                gross: 0,
                applied: 0,
                excess: 0,
                before_hp,
                after_hp: before_hp,
            });
        }
        let (healing_bonus, incoming_healing_bonus) =
            self.live_healing_bonuses(source_actor, recipient_actor)?;
        let gross = ntesim_core::combat::exact::exact_healing(
            base_heal,
            healing_bonus,
            incoming_healing_bonus,
        )?
        .round_u64()?;
        if before_hp == 0 {
            self.state
                .healing_receipts
                .push(crate::simulation::GameHealingReceipt {
                    time_us: self.state.current_time_us,
                    source_actor_index: source_actor,
                    recipient_actor_index: recipient_actor,
                    base: base_heal,
                    outgoing_bonus: healing_bonus,
                    incoming_bonus: incoming_healing_bonus,
                    gross,
                    applied: 0,
                    excess: gross,
                    hp_before: before_hp,
                    hp_after: before_hp,
                });
            return Ok(HealingSettlement {
                gross,
                applied: 0,
                excess: gross,
                before_hp,
                after_hp: before_hp,
            });
        }
        let recipient_hp_max = crate::simulation::state::effective_hp_max(
            &self.state.buffs,
            recipient.hp_max_base,
            &recipient.hp_max_static_bonus,
            recipient_actor,
            recipient.hp_max,
        )?;
        let recipient = self
            .state
            .actors
            .get_mut(recipient_actor)
            .ok_or("healing recipient actor is out of bounds")?;
        let mut vitals = ntesim_core::state::VitalState::new(
            before_hp,
            recipient_hp_max,
            ntesim_core::state::ShieldOrder::OldestFirst,
        )
        .map_err(|error| format!("healing recipient vitals failed: {error:?}"))?;
        let settlement = vitals
            .heal(gross)
            .map_err(|error| format!("healing settlement failed: {error:?}"))?;
        recipient.hp = vitals.hp();
        let after_hp = recipient.hp;
        self.state
            .healing_receipts
            .push(crate::simulation::GameHealingReceipt {
                time_us: self.state.current_time_us,
                source_actor_index: source_actor,
                recipient_actor_index: recipient_actor,
                base: base_heal,
                outgoing_bonus: healing_bonus,
                incoming_bonus: incoming_healing_bonus,
                gross,
                applied: settlement.applied,
                excess: settlement.excess,
                hp_before: before_hp,
                hp_after: after_hp,
            });
        Ok(HealingSettlement {
            gross,
            applied: settlement.applied,
            excess: settlement.excess,
            before_hp,
            after_hp,
        })
    }

    pub(crate) fn live_healing_bonuses(
        &self,
        source_actor: usize,
        recipient_actor: usize,
    ) -> Result<(ExactFraction, ExactFraction), String> {
        let living_sources = self
            .state
            .actors
            .iter()
            .enumerate()
            .filter_map(|(index, actor)| (actor.hp > 0).then_some(index))
            .collect::<std::collections::BTreeSet<_>>();
        let query = |actor_index, key| -> Result<ExactFraction, String> {
            let modifiers = self
                .state
                .buffs
                .get_stat_modifiers_for_actor_with_living_sources(
                    actor_index,
                    self.state.active_actor_index,
                    self.state.mode_clock.relative_us(),
                    &living_sources,
                )
                .map_err(|error| format!("healing modifier query failed: {error:?}"))?;
            modifiers
                .get(key)
                .copied()
                .map(ExactFraction::from_ratio)
                .transpose()
                .map(|value| {
                    value.unwrap_or(ExactFraction {
                        numerator: 0,
                        denominator: 1,
                    })
                })
        };
        let outgoing = query(source_actor, "healing_bonus")?.add(ExactFraction::from_ratio(
            self.request.actors[source_actor].static_stats.healing_bonus,
        )?)?;
        let incoming = query(recipient_actor, "incoming_healing_bonus")?;
        Ok((outgoing, incoming))
    }
}
