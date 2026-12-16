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

impl EventContext<'_> {
    /// Keep a settled packet's owner distinct from the current field actor.
    pub(super) fn equipment_hit<'a>(
        &'a mut self,
        command_index: usize,
        actor_index: usize,
        target_index: usize,
        ability_id: &'a str,
        metadata: &'a super::metadata::ActionPacketMetadata,
    ) -> crate::runtime_api::CastContext<'a> {
        let state = &mut *self.state;
        crate::runtime_api::CastContext {
            origins: &mut state.origins,
            command_index,
            native_array_index: None,
            config: &self.request.actors[actor_index],
            request: self.request,
            actor_index,
            active_actor_index: state.active_actor_index,
            target_index,
            ability_id,
            action_metadata: &metadata.action,
            packet_metadata: Some(&metadata.packet),
            hit_time_us: state.current_time_us,
            world_time_us: state.mode_clock.relative_us(),
            time_us: state.current_time_us,
            buffs: &mut state.buffs,
            actor: &mut state.actors[actor_index],
            stamina: state.combat_stamina.as_mut(),
            team_hp_snapshot: &[],
            targets: &state.targets,
            queue: self.queue,
            sequence: self.sequence,
        }
    }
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
