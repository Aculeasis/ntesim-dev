mod child_cache;
mod healing;
mod target_hp;
use std::sync::Arc;
mod packets;

use super::actions::*;
use super::modifiers::HealingSettlement;
use crate::simulation::ExactFraction;
use crate::simulation::timer_queue::EventQueue as BinaryHeap;
use crate::simulation::{
    GameActorConfig, GameScenarioRequest,
    events::{GameEventData, ScheduledGameEvent},
    state::{ActorRuntime, GameSimulatorState, TargetRuntime},
};

pub(crate) fn schedule_buff_expiry(
    queue: &mut BinaryHeap,
    sequence: &mut u64,
    limit_us: u64,
    deadline: u64,
) -> Result<(), String> {
    if deadline <= limit_us {
        enqueue_content(
            queue,
            sequence,
            deadline,
            crate::execution::CausalPriority::BuffTickOrExpiry,
            crate::callbacks::ContentEvent::BuffLifecycleExpiry,
        )?;
    }
    Ok(())
}

fn enqueue_content(
    queue: &mut BinaryHeap,
    sequence: &mut u64,
    time_us: u64,
    priority: crate::execution::CausalPriority,
    event: crate::callbacks::ContentEvent,
) -> Result<(), String> {
    super::increment_sequence(sequence)?;
    queue.push(ScheduledGameEvent {
        time_us,
        priority,
        seq: *sequence,
        data: GameEventData::Content(event),
    });
    Ok(())
}

/// Regression preserves party HP and passives without exposing a healing target.
#[derive(Clone, Copy, Default)]
pub(crate) struct TeamMemberHp {
    pub current: u64,
    pub max: u64,
    pub body_present: bool,
}

impl TeamMemberHp {
    pub(crate) fn can_receive_healing(self) -> bool {
        self.current > 0 && self.body_present
    }
}

pub struct CastContext<'a> {
    pub(crate) world_time_us: u64,
    pub(crate) origins: &'a mut crate::simulation::Origins,
    pub(crate) command_index: usize,
    /// Effective coordinate of the admitted native action, which may be an
    /// automatic Support owned by a switch rather than the source command.
    pub(crate) native_array_index: Option<usize>,
    pub(crate) config: &'a GameActorConfig,
    pub(crate) request: &'a crate::simulation::GameScenarioRequest,
    pub(crate) actor_index: usize,
    pub(crate) active_actor_index: usize,
    pub(crate) target_index: usize,
    pub(crate) ability_id: &'a str,
    pub(crate) action_metadata: &'a Arc<crate::simulation::metadata::ActionMetadata>,
    pub(crate) packet_metadata: Option<&'a crate::simulation::metadata::PacketMetadata>,
    pub(crate) hit_time_us: u64,
    pub(crate) time_us: u64,
    pub(crate) buffs: &'a mut ntesim_core::buffs::dispatch::BuffManager,
    pub(crate) actor: &'a mut ActorRuntime,
    pub(crate) stamina: Option<&'a mut crate::simulation::CombatStaminaReport>,
    pub(crate) team_hp_snapshot: &'a [TeamMemberHp],
    pub(crate) targets: &'a [crate::simulation::state::TargetRuntime],
    pub(crate) queue: &'a mut BinaryHeap,
    pub(crate) sequence: &'a mut u64,
}

impl CastContext<'_> {
    pub(crate) fn is_playback(&self) -> bool {
        self.queue
            .cast_id(self.actor_index, self.command_index)
            .playback
    }

    pub(crate) fn refresh_buff(
        &mut self,
        id: &str,
        recipient: ntesim_core::buffs::dispatch::BuffRecipient,
        duration_us: u64,
        stat_modifiers: std::collections::BTreeMap<String, ExactFraction>,
    ) -> Result<(), String> {
        crate::simulation::state::apply_timed_buff(
            self.buffs,
            crate::simulation::state::TimedBuffDeclaration::reset(
                id,
                &self.config.character_id,
                recipient,
                duration_us,
                ntesim_core::buffs::dispatch::BuffStackingScope::PerSource,
                stat_modifiers,
            ),
            self.actor_index,
            self.world_time_us,
        )
        .map_err(|error| format!("buff refresh failed: {error}"))
    }
}

/// Source and recipient at a direct hit or Break capture, independent of the triggering skill.
pub(crate) struct DamageSourceContext<'a> {
    pub time_us: u64,
    pub world_time_us: u64,
    pub config: &'a GameActorConfig,
    pub actor: &'a ActorRuntime,
    pub actor_index: usize,
    pub target_index: usize,
    pub buffs: &'a ntesim_core::buffs::dispatch::BuffManager,
}

#[derive(Clone, Copy, Debug)]
pub enum BuffStats<'a> {
    Borrowed(&'a [(&'a str, ntesim_core::formula::Ratio)]),
    Cached(&'a [(String, ntesim_core::formula::Ratio)]),
    Map(&'a std::collections::BTreeMap<String, ntesim_core::formula::Ratio>),
}

impl Default for BuffStats<'_> {
    fn default() -> Self {
        Self::Borrowed(&[])
    }
}

impl<'a> BuffStats<'a> {
    #[inline]
    pub fn new(entries: &'a [(&'a str, ntesim_core::formula::Ratio)]) -> Self {
        Self::Borrowed(entries)
    }

    #[inline]
    pub fn get(&self, key: &str) -> Option<&ntesim_core::formula::Ratio> {
        match self {
            Self::Borrowed(entries) => entries
                .iter()
                .find_map(|(name, ratio)| (*name == key).then_some(ratio)),
            Self::Cached(entries) => entries
                .iter()
                .find_map(|(name, ratio)| (name == key).then_some(ratio)),
            Self::Map(map) => map.get(key),
        }
    }
}

impl<'a> From<&'a [(&'a str, ntesim_core::formula::Ratio)]> for BuffStats<'a> {
    fn from(entries: &'a [(&'a str, ntesim_core::formula::Ratio)]) -> Self {
        Self::new(entries)
    }
}

impl<'a> From<&'a std::collections::BTreeMap<String, ntesim_core::formula::Ratio>>
    for BuffStats<'a>
{
    fn from(map: &'a std::collections::BTreeMap<String, ntesim_core::formula::Ratio>) -> Self {
        Self::Map(map)
    }
}

pub trait BuffStatsView {
    fn get(&self, key: &str) -> Option<&ntesim_core::formula::Ratio>;
}

impl BuffStatsView for std::collections::BTreeMap<String, ntesim_core::formula::Ratio> {
    fn get(&self, key: &str) -> Option<&ntesim_core::formula::Ratio> {
        self.get(key)
    }
}

impl BuffStatsView for BuffStats<'_> {
    fn get(&self, key: &str) -> Option<&ntesim_core::formula::Ratio> {
        self.get(key)
    }
}

pub struct DamageContext<'a> {
    pub(crate) world_time_us: u64,
    /// Live attached DoT stacks held by owners rather than BuffManager statuses.
    pub(crate) foreign_dot_stacks: u32,
    pub(crate) packet_group_id: Option<&'a str>,
    pub(crate) command_index: usize,
    pub(crate) config: &'a GameActorConfig,
    pub(crate) ability_id: &'a str,
    pub(crate) action_metadata: &'a crate::simulation::metadata::ActionMetadata,
    pub(crate) target: &'a TargetRuntime,
    pub(crate) actor: &'a ActorRuntime,
    pub(crate) time_us: u64,
    pub(crate) damage_effect_id: &'a str,
    pub(crate) actor_index: usize,
    pub(crate) active_actor_index: usize,
    pub(crate) target_count: usize,
    pub(crate) target_index: usize,
    pub(crate) buffs: &'a ntesim_core::buffs::dispatch::BuffManager,
    pub(crate) buff_stats: BuffStats<'a>,
    /// Counts of live target statuses owned by this actor. Content owners query
    /// the status IDs they define; shared settlement does not know kit IDs.
    pub(crate) owned_status_counts: &'a std::collections::BTreeMap<String, usize>,
    pub(crate) team_has_three_elements: bool,
}

impl DamageContext<'_> {
    pub(crate) fn source(&self) -> DamageSourceContext<'_> {
        DamageSourceContext {
            time_us: self.time_us,
            world_time_us: self.world_time_us,
            config: self.config,
            actor: self.actor,
            actor_index: self.actor_index,
            target_index: self.target_index,
            buffs: self.buffs,
        }
    }

    pub(crate) fn has_status(&self, id: &str) -> bool {
        self.source().has_status(id)
    }

    pub(crate) fn debuff_count(&self) -> usize {
        crate::simulation::state::target_status_count(self.buffs, self.target_index)
    }
}

/// Actor-wide critical modifiers can be inspected without fabricating a damage packet.
pub struct CriticalContext<'a> {
    pub(crate) actor: &'a ActorRuntime,
    pub(crate) config: &'a GameActorConfig,
    pub(crate) time_us: u64,
    pub(crate) target_count: usize,
    pub(crate) packet: Option<&'a DamageContext<'a>>,
}

impl<'a> From<&'a DamageContext<'a>> for CriticalContext<'a> {
    fn from(ctx: &'a DamageContext<'a>) -> Self {
        Self {
            actor: ctx.actor,
            config: ctx.config,
            time_us: ctx.time_us,
            target_count: ctx.target_count,
            packet: Some(ctx),
        }
    }
}

pub struct RecipientContext<'a> {
    pub source_index: usize,
    pub source_config: &'a GameActorConfig,
    pub source_actor: &'a ActorRuntime,
    pub team_actors: &'a [ActorRuntime],
    pub time_us: u64,
    pub target_count: usize,
    pub packet: Option<&'a crate::simulation::metadata::PacketMetadata>,
}
pub struct HitContext<'a> {
    pub(crate) world_time_us: u64,
    pub(crate) config: &'a GameActorConfig,
    pub(crate) actor_index: usize,
    pub(crate) ability_id: &'a str,
    pub(crate) damage_effect_id: &'a str,
    pub(crate) target_index: usize,
    pub(crate) buffs: &'a mut ntesim_core::buffs::dispatch::BuffManager,
}
pub(crate) struct CallbackContext<'a> {
    pub(crate) state: &'a mut GameSimulatorState,
    pub(crate) request: &'a GameScenarioRequest,
    pub(crate) queue: &'a mut BinaryHeap,
    pub(crate) sequence: &'a mut u64,
    pub(crate) trace: &'a mut crate::simulation::GameTrace,
}

#[derive(Clone, Copy, Debug)]
pub(crate) struct IncomingDamageShare {
    pub(crate) actor_index: usize,
    pub(crate) amount: u64,
    pub(crate) hp_floor: u64,
}

pub(crate) struct IncomingDamagePlan {
    pub(crate) primary: IncomingDamageShare,
    pub(crate) redirected: Vec<IncomingDamageShare>,
}
impl IncomingDamagePlan {
    pub(crate) fn single(actor_index: usize, amount: u64) -> Self {
        Self {
            primary: IncomingDamageShare {
                actor_index,
                amount,
                hp_floor: 0,
            },
            redirected: Vec::new(),
        }
    }
}

pub(crate) struct IncomingHpContext<'a> {
    pub request: &'a GameScenarioRequest,
    pub state: &'a mut GameSimulatorState,
    pub queue: &'a mut BinaryHeap,
    pub trace: &'a mut crate::simulation::GameTrace,
    pub actor_index: usize,
    pub hp_before: u64,
    pub residual: u64,
}

pub(crate) struct IncomingHpSettlement {
    pub actual_hp_loss: u64,
    pub overflow: u64,
    pub defeated: bool,
}

pub(crate) struct FinishHitContext<'a> {
    pub request: &'a GameScenarioRequest,
    pub state: &'a GameSimulatorState,
    pub parent_actor: usize,
    pub parent_command: usize,
    pub target_index: usize,
    pub applied_hp_loss: u64,
    pub metadata: &'a crate::simulation::metadata::ActionPacketMetadata,
}

pub(crate) struct FinishDamage {
    pub owner: usize,
    pub ability_id: &'static str,
    pub damage_effect_id: &'static str,
}

impl CallbackContext<'_> {
    pub(crate) fn enqueue_content(
        &mut self,
        time_us: u64,
        priority: crate::execution::CausalPriority,
        event: crate::callbacks::ContentEvent,
    ) -> Result<(), String> {
        enqueue_content(self.queue, self.sequence, time_us, priority, event)
    }
}

pub struct ActorHitContext<'a> {
    pub(crate) world_time_us: u64,
    pub(crate) hit_index: usize,
    pub(crate) packet_group_id: Option<&'a str>,
    pub(crate) resource_multiplier: u32,
    pub(crate) authored_command_index: Option<usize>,
    pub(crate) autonomous_event_index: Option<usize>,
    pub(crate) target_alive: bool,
    pub(crate) controls: &'a mut super::HitControls,
    pub(crate) applied_hp_loss: u64,
    pub(crate) active_actor_index: usize,
    pub(crate) command_index: usize,
    pub(crate) request: &'a GameScenarioRequest,
    pub(crate) action_metadata: &'a Arc<crate::simulation::metadata::ActionMetadata>,
    pub(crate) target_level: u32,
    pub(crate) queue: &'a mut BinaryHeap,
    pub(crate) sequence: &'a mut u64,
    pub(crate) config: &'a GameActorConfig,
    pub(crate) actor_index: usize,
    pub(crate) ability_id: &'a str,
    pub(crate) damage_effect_id: &'a str,
    pub(crate) time_us: u64,
    pub(crate) target_index: usize,
    pub(crate) target_airborne: bool,
    pub(crate) buffs: &'a mut ntesim_core::buffs::dispatch::BuffManager,
    pub(crate) actor: &'a mut ActorRuntime,
    pub(crate) trace: &'a mut crate::simulation::GameTrace,
}

impl DamageSourceContext<'_> {
    pub(crate) fn has_status(&self, id: &str) -> bool {
        crate::simulation::state::target_has_status(
            self.buffs,
            self.actor_index,
            &self.config.character_id,
            self.target_index,
            id,
        )
    }
}

impl HitContext<'_> {
    pub(crate) fn preview_status(
        &mut self,
        id: &str,
        duration_us: u64,
        reductions: impl IntoIterator<Item = (&'static str, ExactFraction)>,
        policy: ntesim_core::buffs::dispatch::RefreshPolicy,
    ) -> Result<Option<ntesim_core::buffs::dispatch::BuffPreview>, String> {
        let definition = crate::simulation::state::target_status_definition(
            crate::simulation::state::TargetStatusDeclaration {
                source_actor: self.actor_index,
                source: self.config.character_id.clone(),
                target_index: self.target_index,
                id: id.into(),
                now_us: self.world_time_us,
                duration_us,
                reductions,
            },
            policy,
        )?;
        self.buffs
            .preview_buff(definition, self.actor_index, self.world_time_us)
            .map(Some)
            .map_err(|error| {
                format!("target status application failed: buff application failed: {error:?}")
            })
    }
}

impl ActorHitContext<'_> {
    pub(crate) fn refresh_buff(
        &mut self,
        id: &str,
        recipient: ntesim_core::buffs::dispatch::BuffRecipient,
        duration_us: u64,
        stat_modifiers: std::collections::BTreeMap<String, ExactFraction>,
    ) -> Result<(), String> {
        crate::simulation::state::apply_timed_buff(
            self.buffs,
            crate::simulation::state::TimedBuffDeclaration::reset(
                id,
                &self.config.character_id,
                recipient,
                duration_us,
                ntesim_core::buffs::dispatch::BuffStackingScope::PerSource,
                stat_modifiers,
            ),
            self.actor_index,
            self.world_time_us,
        )
    }

    pub(crate) fn refresh_status(
        &mut self,
        id: &str,
        duration_us: u64,
        reductions: std::collections::BTreeMap<String, ExactFraction>,
    ) -> Result<(), String> {
        crate::simulation::state::apply_target_status(
            self.buffs,
            crate::simulation::state::TargetStatusDeclaration {
                source_actor: self.actor_index,
                source: self.config.character_id.clone(),
                target_index: self.target_index,
                id: id.into(),
                now_us: self.world_time_us,
                duration_us,
                reductions,
            },
        )
    }
}
