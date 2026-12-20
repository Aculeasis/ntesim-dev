use super::*;

use super::child_cache::resolve_child_packet;
impl CastContext<'_> {
    /// Queue iteration is heap order. Anchor each causal group by its first sequence,
    /// retaining all recipients for clocks that project individual deliveries.
    pub(crate) fn primary_packet_groups(
        &self,
        missing: &str,
    ) -> Result<Vec<(String, Vec<u64>)>, String> {
        let mut groups = std::collections::BTreeMap::<String, Vec<u64>>::new();
        for (_, event) in self.queue.raw_iter() {
            if let GameEventData::HitDelivery {
                command_index,
                actor_index,
                ability_id,
                metadata,
                ..
            } = &event.data
                && *command_index == self.command_index
                && *actor_index == self.actor_index
                && ability_id == self.ability_id
            {
                let id = metadata.binding.energy_group_id.as_ref().ok_or(missing)?;
                groups.entry(id.clone()).or_default().push(event.seq);
            }
        }
        let mut groups: Vec<_> = groups.into_iter().collect();
        groups.sort_by_key(|(_, sequences)| sequences.iter().copied().min());
        Ok(groups)
    }

    pub(crate) fn packet_anchors(
        &self,
        owner: &str,
        offsets: &[u64],
    ) -> Result<std::collections::BTreeMap<String, u64>, String> {
        let groups =
            self.primary_packet_groups(&format!("{owner} clock requires grouped primary packets"))?;
        if groups.len() != offsets.len() && self.targets.iter().any(|target| target.hp_current > 0)
        {
            return Err(format!(
                "{owner} source clock packet count mismatch: {} groups vs {} offsets",
                groups.len(),
                offsets.len()
            ));
        }
        Ok(groups
            .into_iter()
            .map(|(id, _)| id)
            .zip(offsets.iter().copied())
            .collect())
    }

    pub(crate) fn enqueue_content(
        &mut self,
        time_us: u64,
        priority: crate::execution::CausalPriority,
        event: crate::callbacks::ContentEvent,
    ) -> Result<(), String> {
        enqueue_content(self.queue, self.sequence, time_us, priority, event)
    }
    pub(crate) fn set_primary_timing(&mut self, delay: u64, recovery: u64) -> Result<(), String> {
        let ready = self
            .time_us
            .checked_add(recovery)
            .ok_or("primary recovery overflow")?;
        self.set_primary_impact(delay)?;
        self.actor.locked_until_us = ready;
        Ok(())
    }

    fn set_primary_impact(&mut self, delay: u64) -> Result<(), String> {
        let impact = self
            .time_us
            .checked_add(delay)
            .ok_or("primary impact overflow")?;
        let sequence = self
            .queue
            .raw_iter()
            .find(|(_, event)| {
                matches!(&event.data, GameEventData::HitDelivery { command_index, actor_index, target_index, .. }
                    if *command_index == self.command_index && *actor_index == self.actor_index && *target_index == self.target_index)
            })
            .ok_or("admitted primary delivery missing")?
            .1
            .seq;
        self.queue.mutate_by_seq(sequence, |event| {
            event.time_us = impact;
            Ok(())
        })?;
        self.hit_time_us = impact;
        Ok(())
    }

    /// Explicit research timelines keep the caller's primary impact for the train.
    pub(crate) fn contact_time(&self, offset_us: u64) -> Result<u64, String> {
        if self.request.uses_source_timing() {
            self.time_us
                .checked_add(offset_us)
                .ok_or_else(|| "contact deadline overflow".into())
        } else {
            Ok(self.hit_time_us)
        }
    }

    pub(crate) fn set_source_contact(&mut self, offset_us: u64) -> Result<(), String> {
        if self.request.uses_source_timing() {
            self.set_primary_impact(offset_us)?;
        }
        Ok(())
    }

    /// The aimed primary is already admitted. Ungrouped copies keep the original
    /// target-major order and only the aim earns energy for each contact.
    pub(crate) fn schedule_aimed_train(
        &mut self,
        contacts: &[(&str, u64)],
        cap: usize,
    ) -> Result<u64, String> {
        let &(_, first) = contacts.first().ok_or("missing first contact")?;
        self.set_source_contact(first)?;
        let aim = self.target_index;
        let targets = self.targets;
        let reserve_aim = cap == 1 || targets[aim].hp_current > 0;
        let others = (0..targets.len())
            .filter(|&i| i != aim && targets[i].hp_current > 0)
            .take(cap.saturating_sub(usize::from(reserve_aim)));
        let mut last = self.hit_time_us;
        for target in std::iter::once(aim).chain(others) {
            for &(packet, offset) in &contacts[usize::from(target == aim)..] {
                last = self.contact_time(offset)?;
                self.schedule_native_child_packet(packet, target, last)?;
            }
        }
        Ok(last)
    }

    pub(crate) fn scale_primary_coefficient(
        &mut self,
        effect: &str,
        factor: ExactFraction,
    ) -> Result<(), String> {
        let (sequence, rate) = self
            .queue
            .raw_iter()
            .find_map(|(_, event)| match &event.data {
                GameEventData::HitDelivery {
                    command_index,
                    actor_index,
                    target_index,
                    damage_effect_id,
                    atk_rate,
                    ..
                } if *command_index == self.command_index
                    && *actor_index == self.actor_index
                    && *target_index == self.target_index
                    && damage_effect_id == effect =>
                {
                    Some((event.seq, *atk_rate))
                }
                _ => None,
            })
            .ok_or("native primary coefficient missing")?;
        let scaled = ExactFraction::from_ratio(rate)?.mul(factor)?;
        let replacement = ntesim_core::formula::Ratio {
            numerator: scaled
                .numerator
                .try_into()
                .map_err(|_| "primary coefficient numerator overflow")?,
            denominator: scaled
                .denominator
                .try_into()
                .map_err(|_| "primary coefficient denominator overflow")?,
        };
        self.queue.mutate_by_seq(sequence, |event| {
            if let GameEventData::HitDelivery { atk_rate, .. } = &mut event.data {
                *atk_rate = replacement;
            }
            Ok(())
        })?;
        Ok(())
    }
    /// Replace the admitted primary with an owner-selected native chain packet.
    /// Preserve its causal sequence; admission metadata continues to describe the input.
    pub(crate) fn replace_native_primary_packet(
        &mut self,
        damage_effect_id: &str,
    ) -> Result<(), String> {
        let old_sequence = self
            .queue
            .raw_iter()
            .find_map(|(_, event)| match &event.data {
                crate::simulation::events::GameEventData::HitDelivery {
                    command_index,
                    actor_index,
                    target_index,
                    damage_effect_id,
                    ..
                } if *command_index == self.command_index
                    && *actor_index == self.actor_index
                    && *target_index == self.target_index
                    && self
                        .packet_metadata
                        .is_some_and(|packet| packet.damage_effect_id == *damage_effect_id) =>
                {
                    Some(event.seq)
                }
                _ => None,
            })
            .ok_or("admitted primary delivery missing")?;
        let array_index = self
            .native_array_index
            .ok_or("native child requires an admitted native coordinate")?;
        if self.target_index >= self.request.targets.len() {
            return Err("native child target/time is outside the admitted scope".into());
        }
        let array_index_u32 = array_index
            .try_into()
            .map_err(|_| "native child coordinate exceeds u32")?;
        let entry = resolve_child_packet(
            &self.request.content_id,
            &self.config.character_id,
            self.action_metadata,
            damage_effect_id,
            array_index_u32,
        )?;
        let metadata = std::sync::Arc::new(crate::simulation::metadata::ActionPacketMetadata {
            action: self.action_metadata.clone(),
            packet: entry.packet.clone(),
            binding: entry.binding.clone(),
        });
        increment_sequence(self.sequence)?;
        let new_data = crate::simulation::events::GameEventData::HitDelivery {
            command_index: self.command_index,
            actor_index: self.actor_index,
            target_index: self.target_index,
            ability_id: self.ability_id.to_owned(),
            damage_effect_id: damage_effect_id.to_owned(),
            atk_rate: entry.base_atk_rate,
            scaling_stat: entry.scaling_stat,
            metadata,
        };
        let hit_time_us = self.hit_time_us;
        if !self.queue.mutate_by_seq(old_sequence, |event| {
            event.time_us = hit_time_us;
            event.data = new_data;
            Ok(())
        })? {
            return Err("replacement primary delivery missing".into());
        }
        Ok(())
    }

    pub(crate) fn cancel_primary_delivery(&mut self) -> Result<(), String> {
        let command_idx = self.command_index;
        let actor_idx = self.actor_index;
        let target_idx = self.target_index;
        let packet_id = self
            .packet_metadata
            .map(|packet| packet.damage_effect_id.as_str());
        self.queue.retain_raw(|_, event| {
            !matches!(&event.data,
                crate::simulation::events::GameEventData::HitDelivery {
                    command_index,
                    actor_index,
                    target_index,
                    damage_effect_id,
                    ..
                } if *command_index == command_idx
                    && *actor_index == actor_idx
                    && *target_index == target_idx
                    && packet_id == Some(damage_effect_id.as_str())
            )
        });
        Ok(())
    }

    /// Deliver an owner-selected child using the admitted action's native coordinate.
    /// Talent projection has already resolved purchased levels and resonance here.
    pub(crate) fn schedule_native_child_packet(
        &mut self,
        damage_effect_id: &str,
        target_index: usize,
        time_us: u64,
    ) -> Result<(), String> {
        self.schedule_native_packet(damage_effect_id, target_index, time_us, None)
    }

    fn schedule_native_packet(
        &mut self,
        damage_effect_id: &str,
        target_index: usize,
        time_us: u64,
        energy_group_id: Option<&str>,
    ) -> Result<(), String> {
        let array_index = self
            .native_array_index
            .ok_or("native child requires an admitted native coordinate")?;
        if target_index >= self.request.targets.len() || time_us < self.time_us {
            return Err("native child target/time is outside the admitted scope".into());
        }
        let array_index_u32 = array_index
            .try_into()
            .map_err(|_| "native child coordinate exceeds u32")?;
        let entry = resolve_child_packet(
            &self.request.content_id,
            &self.config.character_id,
            self.action_metadata,
            damage_effect_id,
            array_index_u32,
        )?;
        let atk_rate = entry.base_atk_rate;
        let scaling_stat = entry.scaling_stat;
        let mut metadata = crate::simulation::metadata::ActionPacketMetadata {
            action: self.action_metadata.clone(),
            packet: entry.packet.clone(),
            binding: entry.binding.clone(),
        };
        metadata.binding.energy_group_id = energy_group_id.map(str::to_owned);
        increment_sequence(self.sequence)?;
        self.queue.push(ScheduledGameEvent {
            time_us,
            priority: ntesim_core::execution::CausalPriority::HitDelivery,
            seq: *self.sequence,
            data: crate::simulation::events::GameEventData::HitDelivery {
                command_index: self.command_index,
                actor_index: self.actor_index,
                target_index,
                ability_id: self.ability_id.to_owned(),
                damage_effect_id: damage_effect_id.to_owned(),
                atk_rate,
                scaling_stat,
                metadata: std::sync::Arc::new(metadata),
            },
        });
        Ok(())
    }

    /// One energy opportunity across all recipients of a native AoE packet.
    pub(crate) fn schedule_native_aoe_packet(
        &mut self,
        effect: &str,
        time_us: u64,
    ) -> Result<(), String> {
        self.schedule_native_aoe_group(effect, time_us).map(|_| ())
    }

    /// Capped AoE packet aiming at self.target_index first, then other targets up to max_targets.
    pub(crate) fn schedule_native_capped_aoe_packet(
        &mut self,
        effect: &str,
        time_us: u64,
        max_targets: usize,
    ) -> Result<String, String> {
        increment_sequence(self.sequence)?;
        let group = self.next_packet_group()?;
        let mut count = 0;
        if self.target_index < self.targets.len() && self.targets[self.target_index].hp_current > 0
        {
            self.schedule_native_packet(effect, self.target_index, time_us, Some(&group))?;
            count += 1;
        }
        for target_index in 0..self.targets.len() {
            if count >= max_targets {
                break;
            }
            if target_index != self.target_index && self.targets[target_index].hp_current > 0 {
                self.schedule_native_packet(effect, target_index, time_us, Some(&group))?;
                count += 1;
            }
        }
        Ok(group)
    }

    /// Autonomous capped AoE packet hitting living targets in declaration order up to max_targets.
    pub(crate) fn schedule_native_autonomous_capped_aoe_packet(
        &mut self,
        effect: &str,
        time_us: u64,
        max_targets: usize,
    ) -> Result<String, String> {
        increment_sequence(self.sequence)?;
        let group = self.next_packet_group()?;
        let mut count = 0;
        for target_index in 0..self.targets.len() {
            if count >= max_targets {
                break;
            }
            if self.targets[target_index].hp_current > 0 {
                self.schedule_native_packet(effect, target_index, time_us, Some(&group))?;
                count += 1;
            }
        }
        Ok(group)
    }

    /// Return the causal identity even when this finite request has no living recipient.
    pub(crate) fn schedule_native_aoe_group(
        &mut self,
        effect: &str,
        time_us: u64,
    ) -> Result<String, String> {
        increment_sequence(self.sequence)?;
        let group = self.next_packet_group()?;
        for target_index in 0..self.targets.len() {
            if self.targets[target_index].hp_current > 0 {
                self.schedule_native_packet(effect, target_index, time_us, Some(&group))?;
            }
        }
        Ok(group)
    }

    /// Keep a locked contact on the action clock even if the designated target
    /// has fallen. Delivery checks eligibility at the contact time, like the primary.
    pub(crate) fn schedule_native_target_group(
        &mut self,
        effect: &str,
        target: usize,
        time_us: u64,
    ) -> Result<String, String> {
        if target >= self.targets.len() {
            return Err("native projectile target is outside the admitted scope".into());
        }
        increment_sequence(self.sequence)?;
        let group = self.next_packet_group()?;
        self.schedule_native_packet(effect, target, time_us, Some(&group))?;
        Ok(group)
    }

    /// Retain the admitted primary's causal sequence and expand its live scope.
    pub(crate) fn scope_primary_aoe(&mut self, effect: &str) -> Result<(), String> {
        self.scope_primary_aoe_group(effect).map(|_| ())
    }

    pub(crate) fn scope_primary_aoe_group(&mut self, effect: &str) -> Result<String, String> {
        self.scope_primary_capped_aoe_group(effect, usize::MAX)
    }

    pub(crate) fn scope_primary_target_group(&mut self, effect: &str) -> Result<String, String> {
        self.scope_primary_capped_aoe_group(effect, 1)
    }

    /// Retain the primary and fill the remaining slots with living targets in declaration order.
    pub(crate) fn scope_primary_capped_aoe_group(
        &mut self,
        effect: &str,
        max_targets: usize,
    ) -> Result<String, String> {
        let sequence = self
            .queue
            .raw_iter()
            .find_map(|(_, event)| match &event.data {
                GameEventData::HitDelivery {
                    command_index,
                    actor_index,
                    target_index,
                    damage_effect_id,
                    ..
                } if *command_index == self.command_index
                    && *actor_index == self.actor_index
                    && *target_index == self.target_index
                    && damage_effect_id == effect =>
                {
                    Some(event.seq)
                }
                _ => None,
            })
            .ok_or("native AoE primary delivery missing")?;
        increment_sequence(self.sequence)?;
        let group = self.next_packet_group()?;
        // A single-target input stays bound to its designated recipient. An
        // AoE cap counts living recipients only.
        let reserve_primary = max_targets == 1 || self.targets[self.target_index].hp_current > 0;
        let other_targets = max_targets.saturating_sub(usize::from(reserve_primary));
        let has_other_targets = other_targets > 0
            && self
                .targets
                .iter()
                .enumerate()
                .any(|(index, target)| index != self.target_index && target.hp_current > 0);
        let primary = self.queue.mutate_by_seq_and_clone(
            sequence,
            |primary| {
                if let GameEventData::HitDelivery { metadata, .. } = &mut primary.data {
                    std::sync::Arc::make_mut(metadata).binding.energy_group_id =
                        Some(group.clone());
                }
                Ok(())
            },
            has_other_targets,
        )?;
        if let Some(primary) = primary {
            for (target_index, _) in self
                .targets
                .iter()
                .enumerate()
                .filter(|(index, target)| *index != self.target_index && target.hp_current > 0)
                .take(other_targets)
            {
                // Expand this packet's recipients without compiling a different
                // coefficient from baseline tables or replacing captured metadata.
                increment_sequence(self.sequence)?;
                let mut recipient = primary.clone();
                recipient.seq = *self.sequence;
                if let GameEventData::HitDelivery {
                    target_index: target,
                    ..
                } = &mut recipient.data
                {
                    *target = target_index;
                }
                self.queue.push(recipient);
            }
        }
        Ok(group)
    }

    fn next_packet_group(&mut self) -> Result<String, String> {
        next_packet_group(self.actor_index, self.actor)
    }

    pub(crate) fn child_packet_metadata(
        &self,
        damage_effect_id: &str,
    ) -> Result<crate::simulation::metadata::ActionPacketMetadata, String> {
        let mut metadata = crate::simulation::metadata::resolve_packet_for_action(
            &self.request.content_id,
            ntesim_data::skill_levels::frozen::tables(),
            &self.config.character_id,
            self.action_metadata,
            damage_effect_id,
        )?;
        metadata.binding.retained_playback = self.is_playback();
        Ok(metadata)
    }
}
