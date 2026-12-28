use crate::runtime_api::{
    ActorHitContext, BreakModifiers, CastContext, DamageContext, DamageSourceContext,
    HeldAbilityContext, HitContext, HitModifiers, RecipientContext,
};
use crate::simulation::metadata::{ActionPacketMetadata, PacketMetadata};
use crate::simulation::state::ActorRuntime;
use crate::simulation::{ExactFraction, GameActorConfig, GameScenarioRequest};
use ntesim_data::reaction_values::ReactionResult;
use std::sync::Arc;

// Invalid owners historically ignore taps and reject long holds at 200 ms.
pub(crate) fn unsupported_hold(
    input: crate::simulation::GameHoldInput,
) -> Result<Option<crate::runtime_api::NormalActionOverride>, String> {
    if input.duration_us < 200_000 {
        Ok(None)
    } else {
        Err("unsupported held-input owner".into())
    }
}

/// Every non-optional profile is required for a critical dodge. Ordinary
/// controls can require the same profile without spending stamina on a jump.
#[derive(Default)]
pub(crate) enum StaminaProfile {
    #[default]
    Optional,
    CriticalOnly,
    Dash(&'static str),
    DashAndJump(&'static str),
}

impl StaminaProfile {
    pub(crate) fn validate(
        &self,
        request: &GameScenarioRequest,
        input: crate::simulation::PlayerInput,
    ) -> Result<(), String> {
        use crate::simulation::PlayerInput::{Dash, Jump};
        if request.combat_stamina.is_some() {
            return Ok(());
        }
        match (self, input) {
            (Self::Dash(message), Dash) | (Self::DashAndJump(message), Dash | Jump) => {
                Err((*message).into())
            }
            _ => Ok(()),
        }
    }
}

#[derive(Default)]
pub(crate) struct InputBindings {
    pub jump: bool,
    pub stamina: StaminaProfile,
    pub back_dash: bool,
    pub held_passthrough: bool,
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) enum UltimateInterrupt {
    Blocked,
    Animation,
    SkillPause,
}

pub(crate) trait ActionPolicy {
    fn inputs(&self) -> InputBindings {
        InputBindings::default()
    }
    fn select_source_ability(
        &self,
        _request: &GameScenarioRequest,
        _actor: &ActorRuntime,
        _command: &mut crate::runtime_api::SourceAbility<'_>,
    ) -> Result<(), String> {
        Ok(())
    }
    fn utility_invocation(
        &self,
        _actor: &ActorRuntime,
        _ability: &str,
        _now: u64,
    ) -> Option<crate::runtime_api::UtilityInvocation> {
        None
    }
    fn validate_hold_stock_selection(
        &self,
        input: &crate::simulation::GameHoldInput,
    ) -> Result<(), String> {
        if input.reserved_stocks.is_some() {
            Err("hold reserved_stocks has no supported owner binding".into())
        } else {
            Ok(())
        }
    }
    fn validate_held_ability(&self, ctx: &HeldAbilityContext<'_>) -> Result<(), String> {
        Err(format!(
            "hold_inputs index {} has no supported owner binding",
            ctx.command
        ))
    }
    fn validate_held_entry(
        &self,
        _request: &GameScenarioRequest,
        command: usize,
    ) -> Result<(), String> {
        Err(format!(
            "hold_inputs index {command} must identify an InvokeAbility"
        ))
    }
    fn held_starts_with_normal(
        &self,
        _ability: &str,
        _actor: &ActorRuntime,
        _hold: crate::simulation::GameHoldInput,
        _now: u64,
    ) -> bool {
        false
    }
    fn validate_held_opener(
        &self,
        _actor: &ActorRuntime,
        _hold: crate::simulation::GameHoldInput,
        _now: u64,
    ) -> Result<(), String> {
        Ok(())
    }
    fn recovery_for_input(
        &self,
        request: &GameScenarioRequest,
        actor: &ActorRuntime,
        input: &crate::runtime_api::RecoveryInput<'_>,
        now: u64,
    ) -> Option<u64> {
        self.recovery_lock_override(request, actor, input.ability, now)
    }
    fn action_stop_policy(
        &self,
        _actor: &ActorRuntime,
        _ultimate: bool,
        _now: u64,
    ) -> (bool, Option<u64>) {
        (false, None)
    }
    fn source_cinematic_release(
        &self,
        _actor: &ActorRuntime,
        _ability: &str,
    ) -> Option<crate::characters::cinematics::Release> {
        None
    }
    fn resource_admission_failure(
        &self,
        _request: &GameScenarioRequest,
        _command: usize,
        _actor: &ActorRuntime,
        _ability: &str,
        _now: u64,
        _stamina: Option<&crate::simulation::CombatStaminaReport>,
    ) -> Option<crate::simulation::rejection::AdmissionFailure> {
        None
    }
    fn validate_player_input_state(
        &self,
        _request: &GameScenarioRequest,
        _actor: &ActorRuntime,
    ) -> Result<(), String> {
        Ok(())
    }
    fn aim_packet(&self) -> Option<&'static str> {
        None
    }
    fn supports_special_input(&self) -> bool {
        self.aim_packet().is_some()
    }
    fn special_input(&self, _actor: &ActorRuntime) -> Option<(&'static str, &'static str)> {
        None
    }
    fn input_mode(&self, _actor: &ActorRuntime) -> Option<&'static str> {
        None
    }
    fn commit_input_mode(
        &self,
        _request: &GameScenarioRequest,
        _actor: &mut ActorRuntime,
        _input: crate::simulation::PlayerInput,
    ) -> Result<(), String> {
        Ok(())
    }
    fn validate_plunge(
        &self,
        _ctx: &crate::runtime_api::PlungeInputContext<'_>,
    ) -> Result<(), String> {
        Err("no supported owner plunge binding".into())
    }
    fn on_player_input(
        &self,
        _request: &GameScenarioRequest,
        _actor: &mut ActorRuntime,
        _input: crate::simulation::PlayerInput,
    ) -> Result<(), String> {
        Ok(())
    }
    /// Some actions launch a train whose remaining pulses survive cancellation.
    fn producer_release(&self, _actor: &ActorRuntime) -> Option<u64> {
        None
    }
    /// Individually launched hits can survive while the rest of the cast stops.
    fn launched_contact(&self, _effect: &str, _remaining_us: u64) -> bool {
        false
    }
    /// Buffered presses leave the current producer running.
    fn buffers_followup(
        &self,
        _request: &GameScenarioRequest,
        _actor: &ActorRuntime,
        _ability: &str,
        _now: u64,
    ) -> bool {
        false
    }
    fn ultimate_interrupt(&self, _actor: &ActorRuntime) -> UltimateInterrupt {
        UltimateInterrupt::Animation
    }
    fn recovery_lock_override(
        &self,
        _request: &GameScenarioRequest,
        _actor: &ActorRuntime,
        _ability_id: &str,
        _now_us: u64,
    ) -> Option<u64> {
        None
    }
    fn validate_player_input(
        &self,
        request: &GameScenarioRequest,
        input: crate::simulation::PlayerInput,
    ) -> Result<(), String> {
        self.inputs().stamina.validate(request, input)
    }
    fn normal_action_override(
        &self,
        _actor: &ActorRuntime,
        _now: u64,
    ) -> Option<crate::runtime_api::NormalActionOverride> {
        None
    }
    /// Override the Normal talent for both the selected primary and its children.
    fn normal_replacement_coordinate(&self, _actor: &ActorRuntime, _packet: &str) -> Option<usize> {
        None
    }
    fn on_critical_dodge(&self, _ctx: &mut CastContext<'_>) -> Result<(), String> {
        Ok(())
    }
    fn validate_ability_admission(
        &self,
        _request: &GameScenarioRequest,
        _config: &GameActorConfig,
        _actor: &ActorRuntime,
        _ability: &str,
        _now: u64,
    ) -> Result<(), String> {
        Ok(())
    }
    fn validate_packet_admission(
        &self,
        _config: &GameActorConfig,
        _actor: &ActorRuntime,
        _ability: &str,
        _packet_effect: &str,
        _time_us: u64,
    ) -> Result<(), String> {
        Ok(())
    }
    fn primary_packet(&self, _ability: &str) -> Option<&'static str> {
        None
    }
    fn configured_primary_packet(
        &self,
        _config: &GameActorConfig,
        ability: &str,
    ) -> Option<&'static str> {
        self.primary_packet(ability)
    }
    fn cooldown_override(
        &self,
        _actor: &ActorRuntime,
        _ability: &str,
        _effect: &str,
    ) -> Option<u64> {
        None
    }
    fn preserves_cooldown(&self, _ability: &str, _effect: &str) -> bool {
        false
    }
    fn plunge_override(
        &self,
        _actor: &ActorRuntime,
        _input: crate::simulation::GamePlungeInput,
        _now: u64,
    ) -> Result<Option<crate::runtime_api::NormalActionOverride>, String> {
        Ok(None)
    }
    fn plunge_packet(&self, _effect: &str) -> bool {
        false
    }
    fn held_normal(
        &self,
        _request: &GameScenarioRequest,
        _command: usize,
        _actor: &ActorRuntime,
        input: crate::simulation::GameHoldInput,
        _now: u64,
    ) -> Result<Option<crate::runtime_api::NormalActionOverride>, String> {
        if self.inputs().held_passthrough {
            Ok(None)
        } else {
            unsupported_hold(input)
        }
    }
    fn held_recovery(
        &self,
        _request: &GameScenarioRequest,
        _actor: &ActorRuntime,
        _ability: &str,
        _input: crate::simulation::GameHoldInput,
        _now: u64,
    ) -> Result<Option<u64>, String> {
        Ok(None)
    }
    fn held_input_window(
        &self,
        _request: &GameScenarioRequest,
        _actor: &ActorRuntime,
        _now: u64,
    ) -> Option<Result<u64, String>> {
        None
    }
    fn back_dash(&self, request: &GameScenarioRequest) -> Result<bool, String> {
        if !self.inputs().back_dash {
            return Ok(false);
        }
        self.validate_player_input(request, crate::simulation::PlayerInput::Dash)?;
        Ok(true)
    }
    fn committed_input(
        &self,
        _ctx: &mut crate::runtime_api::CallbackContext<'_>,
        _command_index: usize,
        _actor: usize,
        _input: crate::simulation::PlayerInput,
    ) -> Result<(), String> {
        Ok(())
    }
    fn cancel_recovery(
        &self,
        _request: &GameScenarioRequest,
        _actor: &ActorRuntime,
        _ability: &str,
        _now: u64,
    ) -> Result<Option<u64>, String> {
        Ok(None)
    }
    fn project_action(
        &self,
        _kind: &str,
        _ability: &str,
        _timing: &mut crate::runtime_api::ActionTiming,
    ) {
    }
    fn public_plunge(&self) -> Option<crate::build::PublicAction> {
        None
    }
    fn normal_plunge(&self) -> Option<(&'static str, Option<(u64, u64)>)> {
        None
    }
    fn supports_approach(&self, _action: &str) -> bool {
        false
    }
    fn completion_gate(
        &self,
        _actor: &ActorRuntime,
        _now_us: u64,
        _source_timing: bool,
    ) -> Option<u64> {
        None
    }
    fn supports_hp_packet(&self, _ability_id: &str, _effect_id: &str) -> bool {
        false
    }
    fn owns_skill_switch(&self, _actor: &ActorRuntime, _command: usize, _held: bool) -> bool {
        false
    }
}

pub(crate) type InterruptHandler =
    fn(
        &mut crate::runtime_api::CallbackContext<'_>,
        usize,
        usize,
    ) -> Result<crate::simulation::GameActorInterruptReceipt, String>;
pub(crate) type CombatTransitionHandler =
    fn(
        &mut crate::runtime_api::CallbackContext<'_>,
        usize,
        usize,
    ) -> Result<crate::simulation::GameActorCombatTransitionReceipt, String>;
pub(crate) type BeforeHitHandler =
    fn(&mut HitContext<'_>) -> Result<Option<ntesim_core::buffs::dispatch::BuffPreview>, String>;

pub(crate) trait FieldPolicy {
    fn before_field_entry(
        &self,
        _ctx: &mut crate::runtime_api::CallbackContext<'_>,
        _owner: usize,
        _entering: usize,
    ) -> Result<(), String> {
        Ok(())
    }
    fn on_field_entry(
        &self,
        _ctx: &mut crate::runtime_api::CallbackContext<'_>,
        _owner: usize,
    ) -> Result<(), String> {
        Ok(())
    }
    fn on_party_entry(
        &self,
        _ctx: &mut crate::runtime_api::CallbackContext<'_>,
        _owner: usize,
        _entering: usize,
        _trigger: crate::simulation::GameCausalTrigger,
    ) -> Result<(), String> {
        Ok(())
    }
    /// Local expiry and cancellation can only change the outgoing actor and timers.
    fn leave_actor(
        &self,
        _actor: &mut ActorRuntime,
        _owner: usize,
        _queue: &mut crate::simulation::timer_queue::EventQueue,
        _now: u64,
        _continue_redirect: bool,
    ) -> Result<(), String> {
        Ok(())
    }
    /// Override for party effects, buff settlement or scheduled callbacks.
    fn on_field_exit(
        &self,
        ctx: &mut crate::runtime_api::CallbackContext<'_>,
        owner: usize,
        continue_redirect: bool,
    ) -> Result<(), String> {
        self.leave_actor(
            &mut ctx.state.actors[owner],
            owner,
            ctx.queue,
            ctx.state.current_time_us,
            continue_redirect,
        )
    }
    fn entry_action(
        &self,
        request: &GameScenarioRequest,
        _state: &crate::simulation::state::GameSimulatorState,
        _old: usize,
        _new: usize,
        qualified_support: bool,
    ) -> Result<Option<crate::runtime_api::OwnerEntryAction>, String> {
        Ok(self
            .single_packet_support_for(request)
            .filter(|_| qualified_support)
            .map(|profile| crate::runtime_api::OwnerEntryAction::Support(&profile.entry)))
    }
    fn single_packet_support(&self) -> Option<&'static crate::runtime_api::SinglePacketSupport> {
        None
    }
    fn single_packet_support_for(
        &self,
        _request: &GameScenarioRequest,
    ) -> Option<&'static crate::runtime_api::SinglePacketSupport> {
        self.single_packet_support()
    }
    fn on_single_support_contact(&self, _actor: &mut ActorRuntime) -> Result<(), String> {
        Ok(())
    }
    fn interrupt_handler(&self) -> Option<InterruptHandler> {
        None
    }
    fn on_defeat(&self, _actor: &mut ActorRuntime) {}
    fn parry_input(&self) -> Option<crate::characters::parry_inputs::Input> {
        None
    }
    fn entry_parry_charge(&self, _actor: &ActorRuntime, _now: u64) -> bool {
        false
    }
    fn validate_parry(
        &self,
        _request: &GameScenarioRequest,
        _config: &GameActorConfig,
    ) -> Result<(), String> {
        Ok(())
    }
    fn parry_actor(
        &self,
        _ctx: &mut crate::runtime_api::CallbackContext<'_>,
        _actor: usize,
        _event: usize,
    ) -> Result<crate::simulation::GameActorParryReceipt, String> {
        Err("unsupported parry/combat-transition owner".into())
    }
    fn combat_transition_handler(&self) -> Option<CombatTransitionHandler> {
        None
    }
    fn supports_armor_pressure(&self) -> bool {
        false
    }
    fn absorb_interrupt(
        &self,
        _ctx: &mut crate::runtime_api::CallbackContext<'_>,
        _actor_index: usize,
        _event_index: usize,
        _pressure: crate::formula::Ratio,
    ) -> Result<Option<crate::simulation::GameActorInterruptReceipt>, String> {
        Ok(None)
    }
    /// A party member can restrict entry even while another actor is active.
    fn switch_plan(
        &self,
        _request: &GameScenarioRequest,
        _state: &crate::simulation::state::GameSimulatorState,
        _owner: usize,
        _new: usize,
    ) -> Result<crate::runtime_api::SwitchPlan, String> {
        Ok(crate::runtime_api::SwitchPlan::Ordinary)
    }
    fn free_entry(
        &self,
        _request: &GameScenarioRequest,
        _state: &crate::simulation::state::GameSimulatorState,
        _owner: usize,
        _result: ReactionResult,
    ) -> bool {
        false
    }
    fn consume_free_entry(
        &self,
        _ctx: &mut crate::runtime_api::CallbackContext<'_>,
        _owner: usize,
    ) -> Result<(), String> {
        Err("unbound free entry".into())
    }
    fn after_support(
        &self,
        _request: &GameScenarioRequest,
        _state: &mut crate::simulation::state::GameSimulatorState,
        _queue: &mut crate::simulation::timer_queue::EventQueue,
        _owner: usize,
        _command: usize,
    ) -> Result<Option<crate::runtime_api::OwnerEntryAttack>, String> {
        Ok(None)
    }
}

pub(crate) trait EnergyPolicy {
    /// Redirect this hit's ordinary charge to a teammate's native Support packet.
    fn support_charge_actor(
        &self,
        _config: &GameActorConfig,
        _actors: &[ActorRuntime],
        _actor: usize,
        _command: usize,
        _packet: &PacketMetadata,
    ) -> Result<Option<usize>, String> {
        Ok(None)
    }
    fn direct_packet_energy(
        &self,
        _ability: &str,
        _packet: &str,
    ) -> Option<crate::runtime_api::DirectPacketEnergyPolicy> {
        None
    }
    fn hit_energy(&self) -> &'static crate::runtime_api::HitEnergy;
    fn accepts_shared_energy(&self) -> bool {
        true
    }
    fn energy_capacity(&self) -> Option<u64> {
        None
    }
    fn validate_energy(&self, _actor: &GameActorConfig) -> Result<(), String> {
        Ok(())
    }
    fn charge_grant(
        &self,
        _ctx: &mut crate::runtime_api::CallbackContext<'_>,
        _recipient: usize,
        _source: usize,
        _raw: u64,
        _bud_id: u64,
    ) -> Result<Option<bool>, String> {
        Ok(None)
    }
    fn unmodeled_packet_energy(&self, _ability: &str, _packet: &str) -> bool {
        false
    }
}

pub(crate) trait CharacterKit: Sync + ActionPolicy + FieldPolicy + EnergyPolicy {
    fn static_hp(
        &self,
        _awakening: &ntesim_data::AwakeningSelection,
    ) -> Option<crate::build::CharacterStaticHp> {
        None
    }
    /// Live attached carriers outside the shared buff stack manager.
    fn attached_dot_stacks(&self, _actor: &ActorRuntime, _target: usize, _now: u64) -> u32 {
        0
    }
    // Attached stacks count as one active effect. Independent trains can override this.
    fn active_dot_effects(&self, actor: &ActorRuntime, target: usize, now: u64) -> usize {
        usize::from(self.attached_dot_stacks(actor, target, now) != 0)
    }
    fn dot_spread_donors(
        &self,
        _owner: usize,
        _actor: &ActorRuntime,
        _target: usize,
        _now: u64,
        _donors: &mut Vec<super::DotSpreadDonor>,
    ) {
    }
    fn blossom_emission_profile(
        &self,
        _actor: &ActorRuntime,
    ) -> Option<crate::runtime_api::BlossomEmissionProfile> {
        None
    }
    fn skill_gear_trigger_on_finish(&self, _request: &GameScenarioRequest) -> bool {
        false
    }
    fn reads_owned_status_counts(&self) -> bool {
        false
    }
    fn observe_party_hit(
        &self,
        _ctx: &mut crate::runtime_api::CallbackContext<'_>,
        _owner: usize,
        _hit_index: usize,
        _hits: &[crate::simulation::hit_history::SettledHit],
        _packet_group: Option<&str>,
    ) -> Result<(), String> {
        Ok(())
    }
    fn classify_ally_support(
        &self,
        _owner: &ActorRuntime,
        _world_time_us: u64,
        _metadata: &mut Arc<ActionPacketMetadata>,
    ) {
    }
    /// A reaction to settle before the triggering hit checks for Hexed follow-up damage.
    fn hit_reaction(
        &self,
        _request: &GameScenarioRequest,
        _actor: usize,
        _runtime: &ActorRuntime,
        _command: usize,
        _effect: &str,
    ) -> Result<Option<(usize, ReactionResult)>, String> {
        Ok(None)
    }
    fn hexed_modifiers(
        &self,
        _config: &GameActorConfig,
    ) -> Option<crate::runtime_api::HexedModifiers> {
        None
    }
    /// Settled positive Esper Cycle damage, separate from ordinary packet hits.
    fn observe_cycle_hit(
        &self,
        _ctx: &mut crate::runtime_api::CallbackContext<'_>,
        _owner: usize,
        _hit_index: usize,
        _hits: &[crate::simulation::hit_history::SettledHit],
    ) -> Result<(), String> {
        Ok(())
    }
    fn initialize(
        &self,
        _request: &GameScenarioRequest,
        _config: &GameActorConfig,
        _actor: &mut ActorRuntime,
    ) -> Result<(), String> {
        Ok(())
    }
    fn observes_vitals(&self, _request: &GameScenarioRequest, _config: &GameActorConfig) -> bool {
        false
    }
    /// Restart intrinsic timers only when a defeated body actually regains HP.
    fn on_revive(
        &self,
        _ctx: &mut crate::runtime_api::CallbackContext<'_>,
        _owner: usize,
    ) -> Result<(), String> {
        Ok(())
    }
    fn on_vitals_changed(
        &self,
        _ctx: &mut crate::runtime_api::CallbackContext<'_>,
        _owner: usize,
        _changes: &[crate::simulation::vitals::HpChange],
        _trigger: crate::simulation::GameCausalTrigger,
    ) -> Result<(), String> {
        Ok(())
    }
    fn on_connected_packet(
        &self,
        _ctx: &mut crate::runtime_api::CallbackContext<'_>,
        _key: usize,
        _hit: &crate::simulation::hit_history::ConnectedHit<'_>,
    ) -> Result<(), String> {
        Ok(())
    }
    fn source_atk_percent(
        &self,
        _request: &GameScenarioRequest,
        _config: &GameActorConfig,
        _actor: &ActorRuntime,
        _now: u64,
        _world: u64,
    ) -> Result<ExactFraction, String> {
        ExactFraction::new(0, 1)
    }
    fn shield_break_overflow_effect(
        &self,
        _config: &GameActorConfig,
        _owner: usize,
        _shield: &str,
    ) -> Option<&'static str> {
        None
    }
    fn shield_break_overflow_cap(
        &self,
        _request: &GameScenarioRequest,
        _state: &crate::simulation::state::GameSimulatorState,
        _owner: usize,
    ) -> Result<Option<u64>, String> {
        Ok(None)
    }
    /// Registered kits use frozen packet grants unless the owner excludes the effect or group.
    fn grants_packet_cycle(&self, _effect: &str, _group: Option<&str>) -> bool {
        true
    }
    fn packet_cycle_multiplier(&self, _effect: &str, resource_multiplier: u32) -> u64 {
        u64::from(resource_multiplier)
    }
    fn intercept_fatal_hit(
        &self,
        _ctx: &mut crate::runtime_api::IncomingHpContext<'_>,
        _vitals: &mut ntesim_core::state::VitalState,
    ) -> Result<bool, String> {
        Ok(false)
    }
    fn finishing_damage(
        &self,
        _ctx: &crate::runtime_api::FinishHitContext<'_>,
        _owner: usize,
    ) -> Result<Option<crate::runtime_api::FinishDamage>, String> {
        Ok(None)
    }
    fn on_cast(&self, _ctx: &mut CastContext<'_>) -> Result<(), String> {
        Ok(())
    }
    fn damage_bonus(
        &self,
        _ctx: &DamageContext<'_>,
        bonus: HitModifiers,
    ) -> Result<HitModifiers, String> {
        Ok(bonus)
    }
    fn crit_bonus(
        &self,
        _ctx: &crate::runtime_api::CriticalContext<'_>,
    ) -> Result<ExactFraction, String> {
        ExactFraction::new(0, 1)
    }
    fn crit_rate_bonus(
        &self,
        _ctx: &crate::runtime_api::CriticalContext<'_>,
    ) -> Result<ExactFraction, String> {
        ExactFraction::new(0, 1)
    }
    fn defense_ignore(&self, _ctx: &DamageSourceContext<'_>) -> Result<ExactFraction, String> {
        ExactFraction::new(0, 1)
    }
    fn break_efficiency_bonus(
        &self,
        _config: &GameActorConfig,
        _actor: &ActorRuntime,
        _command_index: usize,
        _ability: &str,
        _effect: &str,
    ) -> Result<ExactFraction, String> {
        ExactFraction::new(0, 1)
    }
    fn break_modifiers(&self, _ctx: &DamageSourceContext<'_>) -> Result<BreakModifiers, String> {
        BreakModifiers::neutral()
    }
    fn cast_buff_duration(&self, _config: &GameActorConfig, _ability: &str) -> Option<u64> {
        None
    }
    fn on_hit(&self, _ctx: &mut ActorHitContext<'_>) -> Result<(), String> {
        Ok(())
    }
    fn on_finish(
        &self,
        _ctx: &mut crate::runtime_api::CallbackContext<'_>,
        _owner: usize,
        _target: usize,
    ) -> Result<(), String> {
        Ok(())
    }
    fn validate_unmodeled_scorch_dot_delivery(&self, _actor: &ActorRuntime) -> Result<(), String> {
        Ok(())
    }
    fn on_hp_loss_hit(&self, _ctx: &mut CastContext<'_>) -> Result<(), String> {
        Ok(())
    }
    fn before_hit_handler(&self) -> Option<BeforeHitHandler> {
        None
    }
    fn recipient_modifiers(
        &self,
        _ctx: &RecipientContext<'_>,
        _value: &mut HitModifiers,
    ) -> Result<(), String> {
        Ok(())
    }
    fn cancel_after_defeat(&self, _effect_id: &str) -> bool {
        false
    }
    fn on_target_defeated(
        &self,
        _config: &GameActorConfig,
        _actor: &mut ActorRuntime,
        _time_us: u64,
    ) -> Result<(), String> {
        Ok(())
    }
    fn on_zero_periodic_delivery(
        &self,
        _ctx: &mut crate::runtime_api::CallbackContext<'_>,
        _actor: usize,
        _target: usize,
        _effect: &str,
    ) -> Result<(), String> {
        Ok(())
    }
    fn initialize_combat(
        &self,
        _ctx: &mut crate::runtime_api::CallbackContext<'_>,
        _owner: usize,
    ) -> Result<(), String> {
        Ok(())
    }
    fn nova_removed(
        &self,
        _ctx: &mut crate::runtime_api::CallbackContext<'_>,
        _owner: usize,
        _target: usize,
        _generation: u64,
        _command: usize,
        _ended: bool,
    ) -> Result<Option<crate::runtime_api::NovaEndEffect>, String> {
        Ok(None)
    }
    /// An owner may route a follow-up through an existing ability without
    /// starting another cast for equipment, allies or recording.
    fn triggers_cast_effects(&self, _ability: &str, _effect: &str) -> bool {
        true
    }
    fn menacing_gaze(&self) -> Option<crate::runtime_api::GazeSetter> {
        None
    }
}
