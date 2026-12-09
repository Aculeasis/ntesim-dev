use super::{GameEnergyReceipt, GameEventReceipt};

/// Keeps audit events for playback and the energy inputs for compact trials.
pub struct GameTrace {
    detailed: bool,
    events: Vec<GameEventReceipt>,
}

impl GameTrace {
    pub(crate) fn new(detailed: bool) -> Self {
        Self {
            detailed,
            events: Vec::new(),
        }
    }

    pub(crate) fn detail(&mut self, event: impl FnOnce() -> GameEventReceipt) {
        if self.detailed {
            self.events.push(event());
        }
    }

    pub(crate) fn try_detail(
        &mut self,
        event: impl FnOnce() -> Result<GameEventReceipt, String>,
    ) -> Result<(), String> {
        if self.detailed {
            self.events.push(event()?);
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
        if self.detailed
            || matches!(event.energy_change, Some(GameEnergyReceipt::Grant(_)))
            || event.energy_fanout.is_some()
            || (event.event_kind == "invoke_ability" && event.energy_spend().is_some())
        {
            self.events.push(event);
        }
    }

    pub(crate) fn drain(&mut self) -> std::vec::Drain<'_, GameEventReceipt> {
        self.events.drain(..)
    }

    pub(crate) fn truncate(&mut self, len: usize) {
        self.events.truncate(len);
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
