use super::*;

impl GameSimulatorState {
    pub(crate) fn expire_buffs(&mut self, trace: &mut crate::simulation::GameTrace) {
        let mut expired_shields = Vec::new();
        for (actor_index, actor) in self.actors.iter_mut().enumerate() {
            actor.expire_shields(self.current_time_us, |shield_id, expires_at_us| {
                if self.record_detail {
                    expired_shields.push((expires_at_us, actor_index, shield_id.to_owned()));
                }
            });
        }
        expired_shields.sort();
        for (time_us, actor_index, shield_id) in expired_shields {
            trace.detail(|| GameEventReceipt {
                time_us,
                phase: "BuffTickOrExpiry".into(),
                event_kind: "actor_shield_expired".into(),
                active_actor: self.active_actor_index,
                hit_index: None,
                from_actor: None,
                to_actor: Some(actor_index),
                energy_change: None,
                energy_fanout: None,
                data: Some(GameEventPayload {
                    shield_id: Some(shield_id),
                    ..Default::default()
                }),
            });
        }
        let world_us = self.mode_clock.relative_us();
        if !self.buffs.has_due_expiry(world_us) {
            return;
        }
        let gear_tracker = self
            .record_detail
            .then(|| crate::gear::pre_expire_gear_buffs(&self.buffs, self.actors.len()));
        let has_hp_suit_buff = self
            .buffs
            .instances()
            .iter()
            .any(|b| b.id == crate::sets::hp_suit::BUFF_ID);
        let mut max_hp_before = [0u64; 4];
        if has_hp_suit_buff {
            let count = self.actors.len().min(4);
            for (actor, hp_before) in max_hp_before.iter_mut().enumerate().take(count) {
                *hp_before = effective_hp_max(
                    &self.buffs,
                    self.actors[actor].hp_max_base,
                    &self.actors[actor].hp_max_static_bonus,
                    actor,
                    self.actors[actor].hp_max,
                )
                .unwrap_or(0);
            }
        }
        self.buffs.advance_time(world_us);
        if let Some(gear_tracker) = gear_tracker {
            crate::gear::post_expire_gear_buffs(
                gear_tracker,
                &self.buffs,
                self.current_time_us,
                self.active_actor_index,
                trace,
            );
        }
        if has_hp_suit_buff {
            let count = self.actors.len().min(4);
            for (actor, &before) in max_hp_before.iter().enumerate().take(count) {
                let effective = match effective_hp_max(
                    &self.buffs,
                    self.actors[actor].hp_max_base,
                    &self.actors[actor].hp_max_static_bonus,
                    actor,
                    self.actors[actor].hp_max,
                ) {
                    Ok(effective) => effective,
                    Err(_) => continue,
                };
                if effective < before && self.actors[actor].hp > effective {
                    self.actors[actor].hp = effective;
                    trace.detail(|| GameEventReceipt {
                        time_us: self.current_time_us,
                        phase: "BuffTickOrExpiry".into(),
                        event_kind: "max_hp_stack_expired".into(),
                        active_actor: self.active_actor_index,
                        hit_index: None,
                        from_actor: None,
                        to_actor: Some(actor),
                        energy_change: None,
                        energy_fanout: None,
                        data: Some(GameEventPayload {
                            hp_max_before: Some(before),
                            hp_max: Some(effective),
                            reason: Some("hp_clamped".into()),
                            ..Default::default()
                        }),
                    });
                }
            }
        }
    }
}
