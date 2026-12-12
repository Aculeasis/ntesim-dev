//! Timed equipment buffs and their shared trace receipt.

use crate::runtime_api::CallbackContext;
use crate::simulation::state::TimedBuffDeclaration;
use crate::simulation::{ExactFraction, GameEventPayload, GameEventReceipt};
use ntesim_core::buffs::dispatch::{BuffRecipient, BuffStackingScope};
use ntesim_core::execution::CausalPriority;
use ntesim_core::formula::Ratio;
use std::collections::BTreeMap;

#[cfg(test)]
mod tests;

/// Unified data-driven timed buff grant.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct TimedBuffGrant {
    actor_index: usize,
    declarations: Vec<TimedBuffDeclaration>,
    event_kind: String,
    data: GameEventPayload,
    pub(crate) phase: CausalPriority,
}

impl TimedBuffGrant {
    pub(crate) fn into_event(self) -> crate::callbacks::ContentEvent {
        crate::callbacks::ContentEvent::TimedBuffGrant(Box::new(self))
    }

    /// Applies all declared buffs to the simulation state and records a single trace receipt.
    pub(crate) fn apply(&self, ctx: &mut CallbackContext<'_>) -> Result<(), String> {
        ctx.state.max_proc_depth_reached = ctx.state.max_proc_depth_reached.max(1);
        for decl in &self.declarations {
            ctx.state.apply_buff(self.actor_index, decl.clone())?;
        }
        ctx.trace.detail(|| GameEventReceipt {
            time_us: ctx.state.current_time_us,
            phase: format!("{:?}", self.phase),
            event_kind: self.event_kind.clone(),
            active_actor: ctx.state.active_actor_index,
            hit_index: None,
            from_actor: Some(self.actor_index),
            to_actor: None,
            energy_change: None,
            energy_fanout: None,
            data: Some(self.data.clone()),
        });
        Ok(())
    }
}

/// Fluent builder for constructing structured timed buff grants.
#[derive(Clone, Debug)]
pub(crate) struct BuffGrantBuilder {
    actor_index: usize,
    primary: TimedBuffDeclaration,
    extra_declarations: Vec<TimedBuffDeclaration>,
}

impl BuffGrantBuilder {
    pub(crate) fn new(actor_index: usize, id: &str, source: &str) -> Self {
        Self {
            actor_index,
            primary: TimedBuffDeclaration::reset(
                id,
                source,
                BuffRecipient::SelfActor,
                0,
                BuffStackingScope::PerSource,
                BTreeMap::new(),
            ),
            extra_declarations: Vec::new(),
        }
    }

    pub(crate) fn recipient(mut self, recipient: BuffRecipient) -> Self {
        self.primary.recipient = recipient;
        self
    }

    pub(crate) fn duration_us(mut self, duration_us: u64) -> Self {
        self.primary.duration_us = duration_us;
        self
    }

    pub(crate) fn stacking_scope(mut self, scope: BuffStackingScope) -> Self {
        self.primary.stacking_scope = scope;
        self
    }

    pub(crate) fn stat(mut self, key: impl Into<String>, value: ExactFraction) -> Self {
        self.primary.stat_modifiers.insert(key.into(), value);
        self
    }

    pub(crate) fn stat_ratio(self, key: impl Into<String>, ratio: Ratio) -> Result<Self, String> {
        Ok(self.stat(key, ExactFraction::from_ratio(ratio)?))
    }

    pub(crate) fn add_declaration(mut self, declaration: TimedBuffDeclaration) -> Self {
        self.extra_declarations.push(declaration);
        self
    }

    pub(crate) fn receipt(
        self,
        event_kind: impl Into<String>,
        data: GameEventPayload,
    ) -> TimedBuffGrant {
        let mut declarations = Vec::with_capacity(1 + self.extra_declarations.len());
        declarations.push(self.primary);
        declarations.extend(self.extra_declarations);

        TimedBuffGrant {
            actor_index: self.actor_index,
            declarations,
            event_kind: event_kind.into(),
            data,
            phase: CausalPriority::BuffTickOrExpiry,
        }
    }
}
