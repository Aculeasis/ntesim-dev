mod admission;
mod expiration;
mod packets;
mod summaries;

use super::super::metadata::{DamageElement, InputActionRole};
use super::actor::*;
use super::status::*;
use super::target::*;
use crate::simulation::{
    ExactFraction, GameActorStateSummary, GameEventPayload, GameEventReceipt, GameScenarioRequest,
    GameTargetStateSummary,
};
use std::collections::{BTreeMap, BTreeSet};
use std::hash::BuildHasher;
use std::sync::Arc;

pub(crate) struct HitPacketView<'a> {
    pub effect: &'a str,
    pub tags: &'a BTreeSet<String>,
    pub role: Option<InputActionRole>,
    pub element: Option<&'a DamageElement>,
}

type PacketMetadataIds =
    ntesim_core::FastHashMap<u64, Vec<(crate::simulation::metadata::SharedPacketMetadata, usize)>>;

#[derive(Clone, Copy, Default)]
pub(crate) struct AbilityTimingOverrides {
    pub(crate) replace_skill_pause: bool,
    pub(crate) recovery_lock: Option<u64>,
    pub(crate) ready_at: Option<u64>,
}

impl AbilityTimingOverrides {
    pub(crate) fn recovery(lock: Option<u64>) -> Self {
        Self {
            recovery_lock: lock,
            ..Self::default()
        }
    }
}

#[derive(Clone, Debug)]
pub(crate) struct GameSimulatorState {
    pub(crate) record_detail: bool,
    pub(crate) healing_receipts: Vec<crate::simulation::GameHealingReceipt>,
    /// Alternate base amounts for a contiguous set of heals in this event.
    pub(crate) companion_heals: Vec<(std::ops::Range<usize>, Vec<ExactFraction>)>,
    pub(crate) seed: u64,
    pub(crate) damage_bonuses: Option<Arc<[crate::simulation::hit::PreparedDamageBonuses]>>,
    pub(crate) origins: crate::simulation::origin::Origins,
    pub(crate) combat_stamina: Option<crate::simulation::CombatStaminaReport>,
    pub(crate) input_receipts: Vec<crate::simulation::PlayerInputReceipt>,
    // Support admission snapshots share the catalogs until either state adds a row.
    pub(crate) evidence_catalog: Arc<Vec<ntesim_data::native_action_metadata::NativeEvidence>>,
    pub(crate) metadata_catalog:
        Arc<Vec<crate::simulation::metadata::NormalizedActionPacketMetadata>>,
    pub(crate) compact_packets: Arc<Vec<crate::simulation::metadata::SharedPacketMetadata>>,
    // Per-run normalized IDs are assigned on first use. The lookup key keeps
    // the complete source metadata except for the separately returned group.
    packet_metadata_ids: Arc<PacketMetadataIds>,
    pub(crate) current_time_us: u64,
    action_timing: crate::simulation::GameActionTiming,
    pub(crate) mode_clock: ntesim_core::kernel::timing::RuntimeModeClock,
    pub(crate) cinematic_casts: BTreeMap<usize, crate::simulation::pause::CinematicCast>,
    pub(crate) replay_clocks: BTreeMap<
        ntesim_core::kernel::timing::PauseOwner,
        crate::characters::replay_clock::ReplayClock,
    >,
    pub(crate) timer_bindings: BTreeMap<usize, String>,
    pub(crate) active_actor_index: usize,
    /// Authored composition does not depend on which members are still alive.
    team_has_three_elements: Result<bool, String>,
    pub(crate) actors: Vec<ActorRuntime>,
    pub(crate) targets: Vec<TargetRuntime>,
    pub(crate) hits_settled: usize,
    pub(crate) rounded_damage_total: u128,
    pub(crate) structural_hp_changes: Vec<crate::simulation::GameStructuralHpChange>,
    pub(crate) atk_transfers: Vec<crate::simulation::model::GameAtkTransferReceipt>,
    pub(crate) max_proc_depth_reached: usize,
    pub(crate) buffs: ntesim_core::buffs::dispatch::BuffManager,
    pub(crate) reactions: crate::simulation::reactions::ReactionRuntime,
    #[cfg(test)]
    pub(crate) active_actor_energy_gain_observations: usize,
}

/// Shared by trials of the same compiled source. Mutable combat state,
/// including RNG streams for equipment, is initialized per seed below.
pub(crate) struct PreparedParty {
    gear: Vec<Arc<crate::gear::PreparedGear>>,
    damage_bonuses: Arc<[crate::simulation::hit::PreparedDamageBonuses]>,
    three_elements: Result<bool, String>,
}

impl PreparedParty {
    pub(crate) fn new(request: &GameScenarioRequest) -> Self {
        Self {
            gear: request
                .actors
                .iter()
                .map(crate::gear::PreparedGear::new)
                .collect(),
            damage_bonuses: request
                .actors
                .iter()
                .map(crate::simulation::hit::PreparedDamageBonuses::new)
                .collect(),
            three_elements: crate::gear::source_stats::team_has_three_elements(request),
        }
    }
}

impl GameSimulatorState {
    pub(crate) fn living_target_count(&self) -> usize {
        self.targets
            .iter()
            .filter(|target| target.hp_current > 0)
            .count()
    }

    pub(crate) fn team_has_three_elements(&self) -> Result<bool, String> {
        self.team_has_three_elements
            .as_ref()
            .copied()
            .map_err(Clone::clone)
    }

    pub(crate) fn add_rounded_damage(&mut self, amount: u64) -> Result<(), String> {
        self.rounded_damage_total = self
            .rounded_damage_total
            .checked_add(u128::from(amount))
            .ok_or("rounded damage total overflow")?;
        Ok(())
    }
    pub(crate) fn apply_buff(
        &mut self,
        owner_actor: usize,
        declaration: TimedBuffDeclaration,
    ) -> Result<(), String> {
        apply_timed_buff(
            &mut self.buffs,
            declaration,
            owner_actor,
            self.mode_clock.relative_us(),
        )
    }
    pub(crate) fn apply_stat_stack(
        &mut self,
        owner_actor: usize,
        stack: ntesim_core::buffs::dispatch::StatStack<'_>,
    ) -> Result<(), String> {
        self.buffs
            .apply_stat_stack(stack, owner_actor, self.mode_clock.relative_us())
            .map_err(|error| format!("buff application failed: {error:?}"))
    }

    pub(crate) fn verify_invariants(&self) -> Result<(), String> {
        if let Some(stamina) = &self.combat_stamina {
            stamina.verify()?;
        }
        if self.active_actor_index >= self.actors.len() {
            return Err(format!(
                "active actor index {} exceeds team size {}",
                self.active_actor_index,
                self.actors.len()
            ));
        }

        let modifiers = HpMaxModifiers::new(&self.buffs);
        for (i, a) in self.actors.iter().enumerate() {
            let max_hp = modifiers.for_actor(i, a)?;
            if a.hp > max_hp {
                return Err(format!("actor {i} HP {} exceeds max {max_hp}", a.hp));
            }
            if !a.energy_conserved() {
                return Err(format!(
                    "actor {i} energy conservation violated: initial ({}) + granted ({}) != current ({}) + spent ({}) + overflow ({})",
                    a.initial_energy,
                    a.granted_energy,
                    a.energy.current(),
                    a.spent_energy,
                    a.overflow_energy
                ));
            }
        }

        for (j, t) in self.targets.iter().enumerate() {
            if t.hp_current > t.hp_max {
                return Err(format!(
                    "target {j} HP {} exceeds max {}",
                    t.hp_current, t.hp_max
                ));
            }
        }

        Ok(())
    }
}

impl GameSimulatorState {
    #[cfg(test)]
    pub(crate) fn new(request: &GameScenarioRequest) -> Self {
        Self::new_with_seed(request, request.seed, true, None)
    }

    pub(crate) fn new_with_seed(
        request: &GameScenarioRequest,
        seed: u64,
        record_detail: bool,
        party: Option<&PreparedParty>,
    ) -> Self {
        let observes_vitals = crate::registry::observes_vitals(request);
        let mut actors = Vec::with_capacity(request.actors.len());
        for a in &request.actors {
            let (hp_max_base, hp_max_static_bonus) = super::actor::initial_hp_projection(a)
                .expect("validated actor HP projection must remain representable");
            let (ordinary_energy, ordinary_capacity) =
                if crate::registry::lookup_kit(&a.character_id)
                    .and_then(|kit| kit.energy_capacity())
                    .is_some()
                {
                    (0, 0)
                } else {
                    (a.initial_energy, a.energy_capacity)
                };
            actors.push(ActorRuntime {
                combat_hp_losses: observes_vitals.then(Vec::new),
                aiming: false,
                hp: a.initial_hp,
                hp_max: a.initial_hp_max,
                hp_max_base,
                hp_max_static_bonus,
                shields: Vec::new(),
                energy: ntesim_core::kernel::state::Pool::new(ordinary_energy, ordinary_capacity)
                    .expect("scenario validation requires a legal initial energy pool"),
                cycle: ntesim_core::kernel::state::Pool::new(
                    a.initial_cycle,
                    crate::simulation::reactions::CYCLE_CAPACITY,
                )
                .expect("scenario validation requires a legal initial Cycle pool"),
                locked_until_us: 0,
                action_clock: None,
                interruptible_cast: false,
                redirect_cast: None,
                world_time_us: 0,
                cycle_ledger: crate::simulation::cycle::Ledger::new(a.initial_cycle),
                switch_cooldown_until_us: 0,
                switch_action_locked_until_us: 0,
                ability_cooldowns: Default::default(),
                last_action_start_us: 0,
                field_time_absolute_us: 0,
                field_time_relative_us: 0,
                character: crate::characters::RuntimeState::new(&a.character_id),
                // Report unsupported elements only when a grant needs them.
                element: ntesim_data::character::definition(&a.character_id).map(|row| row.element),
                equipment: crate::gear::initialize_runtime(
                    a,
                    actors.len(),
                    seed,
                    record_detail,
                    party.map(|p| &p.gear[actors.len()]),
                )
                .expect("validated equipment runtime initialization must succeed"),
                initial_energy: ordinary_energy,
                packet_energy_groups: Default::default(),
                single_support_contact: None,
                single_support_start_us: None,
                packet_group_ordinal: 0,
                granted_energy: 0,
                spent_energy: 0,
                overflow_energy: 0,
                charge_multiplier: a.base_charge_efficiency(),
                charge_remainder: ExactFraction {
                    numerator: 0,
                    denominator: 1,
                },
            });
        }

        let mut targets = Vec::with_capacity(request.targets.len());
        for t in &request.targets {
            targets.push(TargetRuntime {
                original_attack: t.original_atk,
                attack: t.original_atk.map(|value| ExactFraction {
                    numerator: value.into(),
                    denominator: 1,
                }),
                control_immune: t.control_immune,
                base_defense: t.base_defense,
                is_boss: t.is_boss,
                hp_current: t.hp_current,
                group_damage_limit: t.hp_current.saturating_sub(t.hp_max / 2),
                hp_max: t.hp_max,
                hp_reductions: Default::default(),
                defense: t.defense,
                resistance: t.resistance,
                airborne_until_us: t.airborne_until_us,
                break_state: t.break_profile.as_ref().map(|profile| TargetBreakRuntime {
                    original_capacity: ExactFraction::from_ratio(profile.capacity)
                        .expect("validated target original break capacity"),
                    incoming_efficiency_multiplier: ExactFraction {
                        numerator: 1,
                        denominator: 1,
                    },
                    capacity: ExactFraction::from_ratio(profile.capacity)
                        .expect("validated target break capacity"),
                    gauge: ExactFraction::from_ratio(profile.current_gauge)
                        .expect("validated target break gauge"),
                    broken_duration_us: profile.broken_duration_us,
                    broken_until_us: None,
                    generation: 0,
                    broken_by_actor: None,
                    rose_extension_used: false,
                }),
            });
        }

        Self {
            record_detail,
            healing_receipts: Vec::new(),
            companion_heals: Vec::new(),
            seed,
            damage_bonuses: party.map(|p| p.damage_bonuses.clone()),
            origins: crate::simulation::origin::Origins::default(),
            input_receipts: Vec::new(),
            evidence_catalog: Default::default(),
            metadata_catalog: Default::default(),
            compact_packets: Default::default(),
            packet_metadata_ids: Default::default(),
            combat_stamina: request
                .combat_stamina
                .as_ref()
                .map(|profile| crate::simulation::CombatStaminaReport::new(profile, record_detail)),
            current_time_us: 0,
            action_timing: request.action_timing,
            mode_clock: ntesim_core::kernel::timing::RuntimeModeClock::new(record_detail),
            cinematic_casts: Default::default(),
            replay_clocks: Default::default(),
            timer_bindings: Default::default(),
            active_actor_index: request.active_actor_index,
            team_has_three_elements: party.map_or_else(
                || crate::gear::source_stats::team_has_three_elements(request),
                |p| p.three_elements.clone(),
            ),
            actors,
            targets,
            hits_settled: 0,
            rounded_damage_total: 0,
            structural_hp_changes: Vec::new(),
            atk_transfers: Vec::new(),
            max_proc_depth_reached: 0,
            buffs: ntesim_core::buffs::dispatch::BuffManager::default(),
            reactions: crate::simulation::reactions::ReactionRuntime::new(seed),
            #[cfg(test)]
            active_actor_energy_gain_observations: 0,
        }
    }

    pub(crate) fn energy_threshold_us(
        &self,
        index: usize,
        threshold: u64,
    ) -> Result<Option<u64>, String> {
        if self.mode_clock.is_paused() {
            return Ok(None);
        }
        match self.actors[index].owner_energy() {
            Some(pool) => pool.threshold(self.current_time_us, threshold),
            None => Ok(None),
        }
    }
}
