use crate::simulation::state::ActorRuntime;
use crate::simulation::timer_queue::EventQueue as BinaryHeap;
use crate::simulation::{GameScenarioRequest, events::GameEventData};

pub(crate) fn next_packet_group(
    actor_index: usize,
    actor: &mut ActorRuntime,
) -> Result<String, String> {
    actor.packet_group_ordinal = actor
        .packet_group_ordinal
        .checked_add(1)
        .ok_or("native packet group ordinal overflow")?;
    // Owner-local identity is independent of future authored commands.
    let id = ((actor_index as u128) << 64) | u128::from(actor.packet_group_ordinal);
    Ok(format!("packet:{id}"))
}

/// Live owner selection for an authored ability. Readiness and follow-up
/// queries borrow the identifiers. Only a submitted command owns strings.
pub(crate) struct SourceAbility<'a> {
    actor_index: usize,
    array_index: usize,
    atk_rate: crate::formula::Ratio,
    scaling_stat: crate::simulation::NativeScalingStat,
    pub(crate) timestamp_us: u64,
    pub(crate) ability_id: &'a str,
    pub(crate) damage_effect_id: &'a str,
    pub(crate) energy_cost: u64,
    pub(crate) recovery_us: u64,
    pub(crate) cooldown_us: u64,
    pub(crate) hit_delay_us: u64,
}

impl<'a> SourceAbility<'a> {
    pub(crate) fn from_command(command: &'a crate::simulation::GameActionCommand) -> Option<Self> {
        let crate::simulation::GameActionCommand::InvokeAbility {
            actor_index,
            array_index,
            atk_rate,
            scaling_stat,
            timestamp_us,
            ability_id,
            damage_effect_id,
            energy_cost,
            recovery_us,
            cooldown_us,
            hit_delay_us,
        } = command
        else {
            return None;
        };
        Some(Self {
            actor_index: *actor_index,
            array_index: *array_index,
            atk_rate: *atk_rate,
            scaling_stat: *scaling_stat,
            timestamp_us: *timestamp_us,
            ability_id,
            damage_effect_id,
            energy_cost: *energy_cost,
            recovery_us: *recovery_us,
            cooldown_us: *cooldown_us,
            hit_delay_us: *hit_delay_us,
        })
    }

    pub(crate) fn into_command(self) -> crate::simulation::GameActionCommand {
        crate::simulation::GameActionCommand::InvokeAbility {
            timestamp_us: self.timestamp_us,
            actor_index: self.actor_index,
            array_index: self.array_index,
            atk_rate: self.atk_rate,
            scaling_stat: self.scaling_stat,
            ability_id: self.ability_id.into(),
            damage_effect_id: self.damage_effect_id.into(),
            energy_cost: self.energy_cost,
            recovery_us: self.recovery_us,
            cooldown_us: self.cooldown_us,
            hit_delay_us: self.hit_delay_us,
        }
    }
}

#[derive(Clone, Copy)]
pub(crate) struct NormalActionOverride {
    pub(crate) packet: &'static str,
    pub(crate) role: Option<crate::simulation::metadata::InputActionRole>,
    /// Conservative recovery and primary impact delay in real microseconds.
    pub(crate) timing: Option<(u64, u64)>,
}

/// Captured by a newly created Blossom generation; later party changes do not
/// rewrite already scheduled emissions.
pub(crate) struct BlossomEmissionProfile {
    pub(crate) count: u32,
    pub(crate) interval_us: u64,
}

/// A non-damaging replacement of an authored ability input. Its own gate
/// replaces the ordinary cooldown query without overwriting that cooldown.
#[derive(Clone, Copy)]
pub(crate) struct UtilityInvocation {
    pub(crate) ability_id: &'static str,
    pub(crate) ready_at_us: u64,
    pub(crate) recovery_us: u64,
}

pub(crate) struct PlungeInputContext<'a> {
    pub(crate) metadata: &'a crate::simulation::metadata::ActionPacketMetadata,
    pub(crate) input: &'a crate::simulation::GamePlungeInput,
    pub(crate) timestamp_us: u64,
}

impl PlungeInputContext<'_> {
    pub(crate) fn validate_recovery(
        &self,
        recovery_us: u64,
        overflow: &'static str,
    ) -> Result<(), String> {
        self.timestamp_us
            .checked_add(self.input.landing_delay_us)
            .and_then(|landing| landing.checked_add(recovery_us))
            .ok_or(overflow)?;
        Ok(())
    }

    pub(crate) fn validate_landing(&self, packet: &str, owner: &str) -> Result<(), String> {
        if self.metadata.packet.damage_effect_id != packet
            || self.input.height_bonus.numerator > self.input.height_bonus.denominator
        {
            return Err(format!(
                "{owner} plunge requires the native landing packet and height in 0..1"
            ));
        }
        Ok(())
    }
}

pub(crate) struct HeldAbilityContext<'a> {
    pub(crate) request: &'a GameScenarioRequest,
    pub(crate) command: usize,
    pub(crate) input: &'a crate::simulation::GameHoldInput,
    pub(crate) ability_id: &'a str,
    pub(crate) damage_effect_id: &'a str,
    pub(crate) timestamp_us: u64,
    pub(crate) metadata: Option<&'a crate::simulation::metadata::ActionPacketMetadata>,
}

#[derive(Default)]
pub(crate) struct RecoveryInput<'a> {
    pub(crate) approach: bool,
    pub(crate) ability: &'a str,
    pub(crate) hold: Option<crate::simulation::GameHoldInput>,
    pub(crate) direction: Option<crate::simulation::GameDashDirection>,
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) enum RecoveryPhase {
    Lookahead,
    Admission,
}

/// A reached owner decision needs settled equal-time HP before extending
/// recovery or spending resources. Its two-phase callback uses this barrier
/// once, then commits in ProcCallback before these ordinary inputs resume.
pub(crate) fn defer_current_admissions(queue: &mut BinaryHeap, now: u64) {
    let _ = queue.update_events_in_place(
        |event| {
            matches!(
                event.data,
                GameEventData::ActionAdmission { .. } | GameEventData::SwitchActor { .. }
            )
        },
        |projected, event| {
            if projected == now {
                event.priority = ntesim_core::execution::CausalPriority::Observation;
            }
            Ok(None)
        },
    );
}

pub(crate) enum OwnerEntryAction {
    Attack(OwnerEntryAttack),
    Support(&'static SupportEntry),
    Effect {
        source_actor_index: usize,
        support: Option<&'static SupportEntry>,
        apply:
            fn(&mut super::context::CallbackContext<'_>, usize, usize, usize) -> Result<(), String>,
    },
}

pub(crate) struct SupportEntry {
    pub ability_id: &'static str,
    pub damage_effect_id: &'static str,
    pub hit_delay_us: u64,
    pub recovery_us: u64,
    pub extra_damage_effects: &'static [&'static str],
}

impl SupportEntry {
    pub(crate) fn available(actor: &ActorRuntime, now_us: u64, qualified: bool) -> bool {
        actor.locked_until_us <= now_us && qualified
    }
}

pub(crate) struct SinglePacketSupport {
    pub(crate) entry: SupportEntry,
    pub(crate) switch_gate_us: u64,
    pub(crate) connected_pause_us: u64,
    pub(crate) target_cap: usize,
}

impl SinglePacketSupport {
    pub(crate) const fn new(
        ability: &'static str,
        effect: &'static str,
        impact_us: u64,
        recovery_us: u64,
        switch_gate_us: u64,
        connected_pause_us: u64,
    ) -> Self {
        Self {
            entry: SupportEntry {
                ability_id: ability,
                damage_effect_id: effect,
                hit_delay_us: impact_us,
                recovery_us,
                extra_damage_effects: &[],
            },
            switch_gate_us,
            connected_pause_us,
            target_cap: usize::MAX,
        }
    }

    pub(crate) const fn with_target_cap(mut self, target_cap: usize) -> Self {
        self.target_cap = target_cap;
        self
    }

    /// Switch delivery already expands the Support packet in the registry.
    pub(crate) fn scope_explicit_cast(
        &self,
        ctx: &mut crate::runtime_api::CastContext<'_>,
    ) -> Result<(), String> {
        if ctx.ability_id == self.entry.ability_id
            && matches!(
                ctx.request.actions.get(ctx.command_index),
                Some(crate::simulation::GameActionCommand::InvokeAbility { .. })
            )
            && ctx
                .packet_metadata
                .is_some_and(|packet| packet.damage_effect_id == self.entry.damage_effect_id)
        {
            ctx.scope_primary_capped_aoe_group(self.entry.damage_effect_id, self.target_cap)?;
        }
        Ok(())
    }
}

pub(crate) struct OwnerEntryAttack {
    pub(crate) ability: &'static str,
    pub(crate) effect: &'static str,
    pub(crate) coordinate: usize,
    pub(crate) hit_delay_us: u64,
    pub(crate) recovery_us: u64,
}

pub(crate) fn increment_sequence(sequence: &mut u64) -> Result<(), String> {
    *sequence = sequence.checked_add(1).ok_or("event sequence overflow")?;
    Ok(())
}

/// Native authoring defaults. An owner may bind a static advance distinct
/// from the live recovery when no chain stage is available.
pub(crate) struct ActionTiming {
    pub recovery_us: u64,
    pub cooldown_us: u64,
    pub hit_delay_us: u64,
    pub energy_cost: u64,
    pub advance_us: Option<u64>,
}

/// Read-only access to a clock-backed account. Writes stay in the owner.
pub(crate) trait OwnerEnergy {
    fn current(&self, now: u64) -> Result<crate::simulation::ExactFraction, String>;
    fn cost(&self, ability: &str) -> u64;
    fn totals(&self, now: u64) -> Result<crate::simulation::state::CombatEnergyTotals, String>;
    fn threshold(&self, now: u64, threshold: u64) -> Result<Option<u64>, String>;
    fn source(&self) -> (crate::simulation::GameEnergySource, &'static str);
}

pub(crate) type RestoreAlly = fn(
    &crate::simulation::GameScenarioRequest,
    &mut crate::simulation::state::GameSimulatorState,
    &mut crate::simulation::timer_queue::EventQueue,
    usize,
    usize,
) -> Result<bool, String>;

pub(crate) enum SwitchPlan {
    Ordinary,
    Restore(RestoreAlly),
    Substitute(Box<dyn SwitchSubstitution>),
    Rejected(crate::simulation::rejection::AdmissionFailure),
}

pub(crate) trait SwitchSubstitution {
    fn commit(
        self: Box<Self>,
        ctx: &mut super::CallbackContext<'_>,
        command: usize,
        outgoing: usize,
        incoming: usize,
    ) -> Result<
        (
            ntesim_data::reaction_values::ReactionResult,
            crate::simulation::GameEventReceipt,
        ),
        String,
    >;
}

pub(crate) type GazeSetter =
    fn(&crate::simulation::GameActorConfig, &mut ActorRuntime, bool, u64) -> Result<(), String>;
