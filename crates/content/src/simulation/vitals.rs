//! Observe actual HP/MaxHP settlements at existing causal events, never by polling.
use super::{GameCausalTrigger, events::GameEventData};
use crate::runtime_api::CallbackContext;

#[derive(Clone, Copy, Debug)]
pub(crate) struct CombatHpLoss {
    pub(crate) hp_before: u64,
    pub(crate) hp_after: u64,
    pub(crate) max_hp: u64,
}

#[derive(Clone)]
pub(crate) struct HpChange {
    pub(crate) actor_index: usize,
    pub(crate) before: u64,
    /// Explicit damage/cost settlements; structural clamps and healing add none.
    pub(crate) combat_losses: Vec<CombatHpLoss>,
    pub(crate) after: u64,
}

#[derive(Default)]
pub(crate) struct Snapshot(Vec<(u64, u64)>);

impl Snapshot {
    pub(crate) fn capture(
        &mut self,
        state: &super::state::GameSimulatorState,
    ) -> Result<(), String> {
        self.0.clear();
        let max_hp = super::state::HpMaxModifiers::new(&state.buffs);
        for (index, actor) in state.actors.iter().enumerate() {
            self.0.push((actor.hp, max_hp.for_actor(index, actor)?));
        }
        Ok(())
    }

    /// Return whether a defeat left only Regression proxies after all callbacks.
    pub(crate) fn settle(
        &self,
        ctx: &mut CallbackContext<'_>,
        trigger: GameCausalTrigger,
    ) -> Result<bool, String> {
        let equality_actor = match trigger {
            GameCausalTrigger::IncomingDamage { event_index } => {
                let actor = ctx.request.incoming_damage_events[event_index].actor_index;
                if actor == usize::MAX {
                    Some(ctx.state.active_actor_index)
                } else {
                    Some(actor)
                }
            }
            GameCausalTrigger::HpCost { event_index } => {
                Some(ctx.request.hp_cost_events[event_index].actor_index)
            }
            _ => None,
        };
        let mut changes = Vec::new();
        let max_hp = super::state::HpMaxModifiers::new(&ctx.state.buffs);
        for (index, &(before, old_max)) in self.0.iter().enumerate() {
            let actor = &mut ctx.state.actors[index];
            let combat_losses = actor
                .combat_hp_losses
                .as_mut()
                .map(std::mem::take)
                .unwrap_or_default();
            let max = max_hp.for_actor(index, actor)?;
            if before != actor.hp
                || old_max != max
                || equality_actor == Some(index)
                || !combat_losses.is_empty()
            {
                changes.push(HpChange {
                    actor_index: index,
                    before,
                    combat_losses,
                    after: actor.hp,
                });
            }
        }
        if changes.is_empty() {
            return Ok(false);
        }
        crate::registry::on_vitals_changed(ctx, &changes, trigger)?;
        Ok(changes
            .iter()
            .any(|change| change.before > 0 && change.after == 0)
            && crate::registry::party_defeated(ctx.state))
    }
}

pub(crate) fn trigger(event: &GameEventData, sequence: u64) -> GameCausalTrigger {
    match event {
        GameEventData::ActionAdmission { command_index } => GameCausalTrigger::Action {
            command_index: *command_index,
        },
        GameEventData::SwitchActor { command_index, .. } => GameCausalTrigger::FieldEntry {
            command_index: *command_index,
        },
        GameEventData::IncomingDamage { event_index, .. } => GameCausalTrigger::IncomingDamage {
            event_index: *event_index,
        },
        GameEventData::HpCost { event_index } => GameCausalTrigger::HpCost {
            event_index: *event_index,
        },
        _ => GameCausalTrigger::VitalChange {
            event_sequence: sequence,
        },
    }
}
