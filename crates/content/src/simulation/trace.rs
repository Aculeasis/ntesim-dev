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
    fn append(&mut self, event: GameEventReceipt) {
        // Each detailed receipt carries a large optional payload inline.
        // Split large doublings in two to limit unused slots without
        // repeatedly moving the trace when the allocator cannot grow in place.
        let len = self.events.len();
        if len >= 4096 && len == self.events.capacity() {
            let extra = if len.is_power_of_two() {
                len / 2
            } else {
                len.next_power_of_two() - len
            };
            self.events.reserve_exact(extra);
        }
        self.events.push(event);
    }

    pub(crate) fn detail(&mut self, event: impl FnOnce() -> GameEventReceipt) {
        if self.detailed {
            self.append(event());
        }
    }

    pub(crate) fn try_detail(
        &mut self,
        event: impl FnOnce() -> Result<GameEventReceipt, String>,
    ) -> Result<(), String> {
        if self.detailed {
            self.append(event()?);
        }
        Ok(())
    }

    pub(crate) fn detailed(&self) -> bool {
        self.detailed
    }

    pub(crate) fn extend_details(&mut self, events: Vec<GameEventReceipt>) {
        self.events.extend(events);
    }

    pub(crate) fn push(&mut self, event: GameEventReceipt) {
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

    pub(super) fn batch_grant(&mut self, kind: Cow<'static, str>, grant: &GameEnergyGrantReceipt) {
        debug_assert!(!self.detailed);
        self.grants.push(BatchGrant {
            kind,
            recipient_actor_index: grant.recipient_actor_index,
            source: grant.source,
            gross: grant.gross,
            retained: grant.retained,
            overflow: grant.overflow,
        });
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
