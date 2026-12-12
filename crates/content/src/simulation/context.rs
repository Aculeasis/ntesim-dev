use super::state::GameSimulatorState;
use super::{ActionMetadataOccurrence, GameScenarioRequest, hit_history::HitHistory};
use crate::rng::Rng;
use crate::simulation::timer_queue::EventQueue as BinaryHeap;

pub(super) struct EventContext<'a> {
    pub request: &'a GameScenarioRequest,
    pub prepared_packets: &'a [Option<super::metadata::SharedPacketMetadata>],
    pub state: &'a mut GameSimulatorState,
    pub queue: &'a mut BinaryHeap,
    pub sequence: &'a mut u64,
    pub trace: &'a mut crate::simulation::GameTrace,
    pub rng: &'a mut Option<Rng>,
    pub hits: &'a mut HitHistory,
    pub action_metadata_ledger: &'a mut ActionAdmissions,
}

#[derive(Default)]
pub(in crate::simulation) struct ActionAdmissions {
    pub detail: Vec<ActionMetadataOccurrence>,
    /// One (actor, category) per invocation counted independently of player controls.
    pub compact: Vec<(usize, &'static str)>,
}

impl ActionAdmissions {
    pub(super) fn len(&self) -> usize {
        self.detail.len() + self.compact.len()
    }

    pub(super) fn truncate(&mut self, len: usize) {
        self.detail.truncate(len);
        self.compact.truncate(len);
    }
}
