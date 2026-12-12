use crate::registry::traits::{ActionPolicy, CharacterKit, EnergyPolicy, FieldPolicy};
use crate::runtime_api::{ActorHitContext, CastContext, DamageContext, HitModifiers};
use crate::simulation::state::ActorRuntime;
use crate::simulation::{GameActorConfig, GameScenarioRequest};

pub(crate) struct Kit;

impl ActionPolicy for Kit {
    fn inputs(&self) -> crate::registry::traits::InputBindings {
        crate::registry::traits::InputBindings {
            jump: true,
            stamina: crate::registry::traits::StaminaProfile::Dash(
                "Zankou paid Dodge requires explicit combat stamina",
            ),
            back_dash: true,
            hold_window: true,
            ..Default::default()
        }
    }
    fn source_cinematic_release(
        &self,
        actor: &ActorRuntime,
        _ability: &str,
    ) -> Option<crate::characters::cinematics::Release> {
        super::clock::cinematic_release(actor)
    }
    fn held_starts_with_normal(&self, ability: &str) -> bool {
        ability == "GA_Zankou_Melee"
    }
    fn validate_held_opener(
        &self,
        actor: &ActorRuntime,
        hold: crate::simulation::GameHoldInput,
        now: u64,
    ) -> Result<(), String> {
        super::normal::validate_held_opener(actor.character.zankou()?, hold, now)
    }
    fn validate_held_ability(
        &self,
        _ctx: &crate::runtime_api::HeldAbilityContext<'_>,
    ) -> Result<(), String> {
        // The reached Normal opener validates its form and held input.
        Ok(())
    }
    fn validate_packet_admission(
        &self,
        _config: &GameActorConfig,
        _actor: &ActorRuntime,
        ability: &str,
        packet: &str,
        _now: u64,
    ) -> Result<(), String> {
        if ability == "GA_Zankou_Skill" && packet != "GE_Player_Zankou_Skill2_Damage" {
            return Err("unsupported Zankou Skill variant: submit the canonical Skill2 input; the owner derives the earned variant".into());
        }
        Ok(())
    }
    fn validate_plunge(
        &self,
        ctx: &crate::runtime_api::PlungeInputContext<'_>,
    ) -> Result<(), String> {
        super::secondary::validate_plunge(ctx)
    }
    fn normal_action_override(
        &self,
        actor: &ActorRuntime,
        _now: u64,
    ) -> Option<crate::runtime_api::NormalActionOverride> {
        super::secondary::replacement(actor)
    }
    fn on_critical_dodge(&self, ctx: &mut CastContext<'_>) -> Result<(), String> {
        super::secondary::critical(ctx)
    }
    fn resource_admission_failure(
        &self,
        req: &GameScenarioRequest,
        command: usize,
        actor: &ActorRuntime,
        ability: &str,
        now: u64,
        _stamina: Option<&crate::simulation::CombatStaminaReport>,
    ) -> Option<crate::simulation::rejection::AdmissionFailure> {
        super::forms::admission(req, command, ability)
            .or_else(|| super::secondary::admission(req, command, actor, ability))
            .or_else(|| super::burst::admission(req, command, actor, ability, now))
    }
    fn recovery_lock_override(
        &self,
        request: &GameScenarioRequest,
        actor: &ActorRuntime,
        input: &str,
        now: u64,
    ) -> Option<u64> {
        super::clock::recovery(request, actor, input, now)
    }
    fn select_source_command(
        &self,
        _request: &GameScenarioRequest,
        actor: &ActorRuntime,
        command: &mut crate::simulation::GameActionCommand,
    ) -> Result<(), String> {
        super::forms::select(actor, command);
        super::burst::select(actor, command);
        Ok(())
    }
    fn primary_packet(&self, ability: &str) -> Option<&'static str> {
        super::primary_packet(ability)
    }
    fn held_normal(
        &self,
        _request: &GameScenarioRequest,
        _command: usize,
        actor: &ActorRuntime,
        input: crate::simulation::GameHoldInput,
        now: u64,
    ) -> Result<Option<crate::runtime_api::NormalActionOverride>, String> {
        super::normal::held(actor, input, now)
    }
    fn held_recovery(
        &self,
        request: &GameScenarioRequest,
        actor: &ActorRuntime,
        ability: &str,
        _input: crate::simulation::GameHoldInput,
        now: u64,
    ) -> Result<Option<u64>, String> {
        Ok(if ability == "GA_Zankou_Melee" {
            super::clock::recovery(request, actor, "held_normal", now)
        } else {
            None
        })
    }
    fn held_input_window(
        &self,
        _request: &GameScenarioRequest,
        actor: &ActorRuntime,
        now: u64,
    ) -> Option<Result<u64, String>> {
        Some(Ok(actor.locked_until_us.max(now)))
    }
    fn committed_input(
        &self,
        ctx: &mut crate::runtime_api::CallbackContext<'_>,
        command_index: usize,
        actor: usize,
        input: crate::simulation::PlayerInput,
    ) -> Result<(), String> {
        super::secondary::committed(ctx, actor, command_index, input)?;
        Ok(())
    }
    fn project_action(
        &self,
        kind: &str,
        _ability: &str,
        timing: &mut crate::runtime_api::ActionTiming,
    ) {
        if kind == "skill" {
            (timing.recovery_us, timing.cooldown_us, timing.hit_delay_us) =
                super::skill::public_skill_timing();
        }
    }
    fn normal_plunge(&self) -> Option<(&'static str, Option<(u64, u64)>)> {
        Some((super::secondary::PLUNGE, None))
    }
}

impl FieldPolicy for Kit {
    fn entry_action(
        &self,
        req: &GameScenarioRequest,
        state: &crate::simulation::state::GameSimulatorState,
        _old: usize,
        new: usize,
        qualified_support: bool,
    ) -> Result<Option<crate::runtime_api::OwnerEntryAction>, String> {
        Ok(
            super::secondary::select(req, state, new, qualified_support)?
                .map(crate::runtime_api::OwnerEntryAction::Support),
        )
    }
    fn on_defeat(&self, actor: &mut ActorRuntime) {
        if let Ok(state) = actor.character.zankou_mut() {
            state.form = super::state::Form::Reality;
            state.form_until_us = 0;
            state.pending_skill = None;
            state.clock = None;
            state.bloodfeast_ready = false;
            state.free_inferno_until_us = 0;
            state.kindling_active_for_ultra = false;
            state.kindling_stacks = 0;
            state.healing_next_us = None;
            state.r6_enhancement_until_us = 0;
            state.hunt_until_us = 0;
            state.hunt_retained_until_us = 0;
            state.delusion_until_us = 0;
            state.delusion_retained_until_us = 0;
            state.normal_stage = 0;
            state.normal_started_us = None;
        }
    }
    fn on_field_exit(
        &self,
        ctx: &mut crate::runtime_api::CallbackContext<'_>,
        owner: usize,
        continue_redirect: bool,
    ) -> Result<(), String> {
        super::forms::field_exit(ctx, owner, continue_redirect)
    }
    fn validate_interrupt(&self, _request: &GameScenarioRequest) -> Result<(), String> {
        Ok(())
    }
    fn interrupt(
        &self,
        ctx: &mut crate::runtime_api::CallbackContext<'_>,
        owner: usize,
        event: usize,
    ) -> Result<crate::simulation::GameActorInterruptReceipt, String> {
        super::forms::interrupt(ctx, owner, event)
    }
    fn supports_combat_transition(&self) -> bool {
        true
    }
    fn combat_transition(
        &self,
        ctx: &mut crate::runtime_api::CallbackContext<'_>,
        actor: usize,
        event: usize,
    ) -> Result<crate::simulation::GameActorCombatTransitionReceipt, String> {
        let zankou = ctx.state.actors[actor].character.zankou_mut()?;
        zankou.a5_targets.clear();
        zankou.kindling_stacks = 0;
        zankou.kindling_active_for_ultra = false;
        Ok(crate::simulation::GameActorCombatTransitionReceipt {
            event_index: event,
            actor_index: actor,
            time_us: ctx.state.current_time_us,
            leaving: ctx.request.combat_transition_events[event].leaving,
            malice_granted: crate::simulation::ExactFraction::new(0, 1)?,
            leave_grant_due_us: None,
            resource_deposits: Default::default(),
        })
    }
    fn supports_armor_pressure(&self) -> bool {
        true
    }
    fn absorb_interrupt(
        &self,
        ctx: &mut crate::runtime_api::CallbackContext<'_>,
        actor_index: usize,
        event_index: usize,
        pressure: crate::formula::Ratio,
    ) -> Result<Option<crate::simulation::GameActorInterruptReceipt>, String> {
        if super::combat_passives::armor_pressure(ctx, actor_index, pressure)? {
            return Ok(None);
        }
        let actor = &ctx.state.actors[actor_index];
        Ok(Some(
            crate::simulation::GameActorInterruptReceipt::unchanged(
                event_index,
                actor_index,
                ctx.state.current_time_us,
                actor.locked_until_us,
                actor.ability_cooldowns.get("GA_Zankou_Skill").copied(),
            ),
        ))
    }
}

impl EnergyPolicy for Kit {
    fn direct_packet_energy(
        &self,
        ability: &str,
        packet: &str,
    ) -> Option<crate::runtime_api::DirectPacketEnergyPolicy> {
        super::skill::direct_packet_energy(ability, packet)
    }
    fn hit_energy(&self) -> &'static crate::runtime_api::HitEnergy {
        &crate::runtime_api::HitEnergy {
            display_name: "Zankou",
            abilities: &["GA_Zankou_Melee"],
            source: crate::simulation::GameEnergySource::ZankouHit,
            event_kind: "zankou_ordinary_hit_energy_grant",
        }
    }
}

impl CharacterKit for Kit {
    fn active_dot_effects(&self, actor: &ActorRuntime, target: usize, now: u64) -> usize {
        super::vile_ash::active_trains(actor, target, now).count()
    }
    fn dot_spread_donors(
        &self,
        _owner: usize,
        actor: &ActorRuntime,
        target: usize,
        now: u64,
        donors: &mut Vec<crate::registry::DotSpreadDonor>,
    ) {
        donors.extend(
            super::vile_ash::carriers(actor, target, now)
                .map(crate::registry::DotSpreadDonor::VileAsh),
        );
    }
    fn observe_cycle_hit(
        &self,
        ctx: &mut crate::runtime_api::CallbackContext<'_>,
        owner: usize,
        hit_index: usize,
        hits: &[crate::simulation::hit_history::SettledHit],
    ) -> Result<(), String> {
        if hits[hit_index].actor_index == owner
            && ctx.request.actors[owner].awakening.has_resonance_6()
        {
            super::combat_passives::schedule_resonance_atk(
                &mut ctx.state.actors[owner],
                owner,
                ctx.state.current_time_us,
                ctx.queue,
                ctx.sequence,
            )?;
        }
        Ok(())
    }
    fn observes_vitals(&self, _req: &GameScenarioRequest, _config: &GameActorConfig) -> bool {
        true
    }
    fn on_vitals_changed(
        &self,
        ctx: &mut crate::runtime_api::CallbackContext<'_>,
        owner: usize,
        _changes: &[crate::simulation::vitals::HpChange],
        _trigger: crate::simulation::GameCausalTrigger,
    ) -> Result<(), String> {
        super::vile_ash::owner_defeated(ctx, owner)?;
        super::modifiers::vitals(ctx, owner)
    }
    fn initialize(
        &self,
        _request: &GameScenarioRequest,
        config: &GameActorConfig,
        actor: &mut ActorRuntime,
    ) -> Result<(), String> {
        actor.character.zankou_mut()?.a4 = config.awakening.has_effect(4);
        actor.character.zankou_mut()?.a1 = config.awakening.has_effect(1);

        let state = actor.character.zankou_mut()?;
        state.kindling_stacks =
            super::passives::initial_kindling(config.initial_resources.kindling)?;
        super::passives::initialize_actor(actor)
    }
    fn on_cast(&self, ctx: &mut CastContext<'_>) -> Result<(), String> {
        super::skill::on_cast(ctx)
    }
    fn damage_bonus(
        &self,
        ctx: &DamageContext<'_>,
        bonus: HitModifiers,
    ) -> Result<HitModifiers, String> {
        super::awakenings::damage_bonus(ctx, bonus)
    }
    fn cast_buff_duration(&self, _config: &GameActorConfig, ability: &str) -> Option<u64> {
        super::buff_duration(ability)
    }
    fn on_hit(&self, ctx: &mut ActorHitContext<'_>) -> Result<(), String> {
        super::skill::on_hit(ctx)
    }
    fn validate_unmodeled_scorch_dot_delivery(&self, actor: &ActorRuntime) -> Result<(), String> {
        super::skill::validate_unmodeled_scorch_dot_delivery(actor)
    }
    fn cancel_after_defeat(&self, effect_id: &str) -> bool {
        super::vile_ash::is_vile_ash_packet(effect_id)
    }
    fn on_zero_periodic_delivery(
        &self,
        ctx: &mut crate::runtime_api::CallbackContext<'_>,
        actor: usize,
        target: usize,
        effect: &str,
    ) -> Result<(), String> {
        super::vile_ash::continue_zero_packet(ctx, actor, target, effect)
    }
}
