use super::{GameEnergyGrantReceipt, GameEnergyReceipt, GameEnergySource, GameEventReceipt};
use std::borrow::Cow;

/// The batch observer consumes only these grant fields, in receipt order.
pub(super) struct BatchGrant {
    pub kind: Cow<'static, str>,
    pub recipient_actor_index: usize,
    pub source: GameEnergySource,
    pub gross: u64,
    pub retained: u64,
    pub overflow: u64,
}

// Producers construct optional fields inline. Only detailed traces allocate
// them, so an ordinary event pays no space for an unused grant or payload.
pub(crate) type PendingEvent =
    GameEventReceipt<super::GameEventPayload, GameEnergyReceipt, super::GameEnergyFanoutReceipt>;

/// Keeps audit events for playback and the energy inputs for compact trials.
pub struct GameTrace {
    detailed: bool,
    events: Vec<GameEventReceipt>,
    grants: Vec<BatchGrant>,
}

impl GameTrace {
    pub(crate) fn new(detailed: bool) -> Self {
        Self {
            detailed,
            events: Vec::new(),
            grants: Vec::new(),
        }
    }

    #[inline]
    fn append(&mut self, event: PendingEvent) {
        self.events.push(GameEventReceipt {
            time_us: event.time_us,
            phase: event.phase,
            event_kind: event.event_kind,
            active_actor: event.active_actor,
            hit_index: event.hit_index,
            from_actor: event.from_actor,
            to_actor: event.to_actor,
            energy_change: event.energy_change.map(Box::new),
            energy_fanout: event.energy_fanout.map(Box::new),
            data: event.data.map(|payload| Box::new(payload.into_recorded())),
        });
    }

    pub(crate) fn detail(&mut self, event: impl FnOnce() -> PendingEvent) {
        if self.detailed {
            self.append(event());
        }
    }

    pub(crate) fn try_detail(
        &mut self,
        event: impl FnOnce() -> Result<PendingEvent, String>,
    ) -> Result<(), String> {
        if self.detailed {
            self.append(event()?);
        }
        Ok(())
    }

    pub(crate) fn detailed(&self) -> bool {
        self.detailed
    }

    pub(crate) fn extend_details(&mut self, events: Vec<PendingEvent>) {
        for event in events {
            self.append(event);
        }
    }

    pub(crate) fn push(&mut self, event: PendingEvent) {
        if self.detailed {
            self.append(event);
        } else if event.energy_fanout.is_some() {
            for grant in event.iter_energy_grants() {
                self.batch_grant(event.event_kind.clone().into(), &grant);
            }
        } else if let Some(GameEnergyReceipt::Grant(grant)) = event.energy_change {
            self.batch_grant(event.event_kind.into(), &grant);
        }
    }

    fn batch_grant(&mut self, kind: Cow<'static, str>, grant: &GameEnergyGrantReceipt) {
        self.record_grant(BatchGrant {
            kind,
            recipient_actor_index: grant.recipient_actor_index,
            source: grant.source,
            gross: grant.gross,
            retained: grant.retained,
            overflow: grant.overflow,
        });
    }

    pub(super) fn record_grant(&mut self, grant: BatchGrant) {
        debug_assert!(!self.detailed);
        self.grants.push(grant);
    }

    pub(super) fn drain_grants(&mut self) -> std::vec::Drain<'_, BatchGrant> {
        self.grants.drain(..)
    }

    pub(super) fn checkpoint(&self) -> usize {
        if self.detailed {
            self.events.len()
        } else {
            self.grants.len()
        }
    }

    pub(super) fn truncate(&mut self, len: usize) {
        if self.detailed {
            self.events.truncate(len);
        } else {
            self.grants.truncate(len);
        }
    }

    pub(crate) fn into_events(self) -> Vec<GameEventReceipt> {
        self.events
    }
}

impl std::ops::Deref for GameTrace {
    type Target = [GameEventReceipt];

    fn deref(&self) -> &Self::Target {
        &self.events
    }
}
