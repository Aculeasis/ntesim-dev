use crate::registry::traits::{ActionPolicy, CharacterKit, EnergyPolicy, FieldPolicy};
use crate::runtime_api::{ActorHitContext, CastContext, DamageContext, HitModifiers};
use crate::simulation::state::ActorRuntime;
use crate::simulation::{GameActorConfig, GameScenarioRequest};

pub(crate) struct Kit;

impl ActionPolicy for Kit {
    fn inputs(&self) -> crate::registry::traits::InputBindings {
        crate::registry::traits::InputBindings {
            jump: true,
            stamina: crate::registry::traits::StaminaProfile::DashAndJump(
                "Haniel Dodge/Jump requires an explicit stamina profile",
            ),
            back_dash: true,
            ..Default::default()
        }
    }
    fn validate_held_ability(
        &self,
        _ctx: &crate::runtime_api::HeldAbilityContext<'_>,
    ) -> Result<(), String> {
        // The ordinary clock validates the canonical Cannon or plunge binding.
        Ok(())
    }
    fn held_normal(
        &self,
        request: &GameScenarioRequest,
        _command: usize,
        actor: &ActorRuntime,
        input: crate::simulation::GameHoldInput,
        now: u64,
    ) -> Result<Option<crate::runtime_api::NormalActionOverride>, String> {
        let crate::characters::RuntimeState::Haniel(state) = &actor.character else {
            return Err("Haniel runtime extension unavailable".into());
        };
        if input.moving || input.reserved_stocks.is_some() {
            return Err("Haniel Cannon requires a stationary unreserved Normal hold".into());
        }
        if super::clock::controls::riposte_available(state, now) {
            return Err("Haniel Riposte requires a tap".into());
        }
        if input.duration_us >= super::cannon::CHARGE_START_US
            && super::clock::controls::normal_stage(state, now, request.uses_source_timing()) != 0
        {
            return Err("Haniel Cannon charge requires Normal 1 or entry".into());
        }
        Ok(None)
    }
    fn recovery_lock_override(
        &self,
        req: &GameScenarioRequest,
        actor: &ActorRuntime,
        input: &str,
        now: u64,
    ) -> Option<u64> {
        super::clock::recovery(req, actor, input, now)
    }
    fn validate_player_input_state(
        &self,
        _req: &GameScenarioRequest,
        actor: &ActorRuntime,
    ) -> Result<(), String> {
        if matches!(&actor.character,crate::characters::RuntimeState::Haniel(s) if s.out_of_combat)
        {
            return Err("Haniel cannot act outside combat".into());
        }
        Ok(())
    }
    fn validate_plunge(
        &self,
        ctx: &crate::runtime_api::PlungeInputContext<'_>,
    ) -> Result<(), String> {
        ctx.validate_landing(super::secondary::PLUNGE, "Haniel")?;
        ctx.validate_recovery(175_616, "Haniel plunge deadline overflow")
    }
    fn on_critical_dodge(&self, ctx: &mut CastContext<'_>) -> Result<(), String> {
        ctx.actor.character.haniel_mut()?.riposte_ready_us = Some(ctx.time_us);
        Ok(())
    }
    fn on_player_input(
        &self,
        _req: &GameScenarioRequest,
        actor: &mut ActorRuntime,
        _input: crate::simulation::PlayerInput,
    ) -> Result<(), String> {
        actor.character.haniel_mut()?.riposte_ready_us = None;
        Ok(())
    }
    fn validate_packet_admission(
        &self,
        _config: &GameActorConfig,
        actor: &crate::simulation::state::ActorRuntime,
        _ability: &str,
        packet: &str,
        time: u64,
    ) -> Result<(), String> {
        if matches!(&actor.character, crate::characters::RuntimeState::Haniel(s) if s.out_of_combat)
        {
            return Err("Haniel cannot act outside combat".into());
        }
        if packet == super::secondary::RIPOSTE
            && matches!(&actor.character,crate::characters::RuntimeState::Haniel(s) if s.riposte_ready_us.is_none_or(|ready|ready>time))
        {
            return Err("Haniel Riposte response is not ready".into());
        }
        Ok(())
    }
    fn primary_packet(&self, ability: &str) -> Option<&'static str> {
        super::primary_packet(ability)
    }
    fn normal_action_override(
        &self,
        actor: &ActorRuntime,
        now: u64,
    ) -> Option<crate::runtime_api::NormalActionOverride> {
        super::secondary::replacement(actor, now)
    }
    fn committed_input(
        &self,
        ctx: &mut crate::runtime_api::CallbackContext<'_>,
        command_index: usize,
        actor: usize,
        input: crate::simulation::PlayerInput,
    ) -> Result<(), String> {
        super::clock::committed(ctx, actor, command_index, input)?;
        Ok(())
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
        super::secondary::entry(req, state, new, qualified_support)
    }
    fn leave_actor(
        &self,
        runtime: &mut ActorRuntime,
        _owner: usize,
        queue: &mut crate::simulation::timer_queue::EventQueue,
        now: u64,
        continue_redirect: bool,
    ) -> Result<(), String> {
        if !continue_redirect {
            super::clock::stop(runtime, queue, now)?;
        }
        let state = runtime.character.haniel_mut()?;
        state.normal_stage = 0;
        state.normal_started_us = None;
        state.riposte_ready_us = None;
        Ok(())
    }
    fn interrupt_handler(&self) -> Option<crate::registry::traits::InterruptHandler> {
        Some(super::clock::interrupt)
    }
    fn on_party_entry(
        &self,
        ctx: &mut crate::runtime_api::CallbackContext<'_>,
        owner: usize,
        _entering: usize,
        trigger: crate::simulation::GameCausalTrigger,
    ) -> Result<(), String> {
        if trigger == crate::simulation::GameCausalTrigger::InitialState {
            super::stats::enter(ctx, owner)?;
        }
        Ok(())
    }
    fn parry_input(&self) -> Option<crate::characters::parry_inputs::Input> {
        Some(crate::characters::parry_inputs::Input::Dodge)
    }
    fn validate_parry(
        &self,
        request: &GameScenarioRequest,
        _config: &GameActorConfig,
    ) -> Result<(), String> {
        request.combat_stamina.as_ref().map(|_| ()).ok_or_else(|| {
            "Haniel parry requires an explicit combat stamina profile for Dodge".into()
        })
    }
    fn parry_actor(
        &self,
        ctx: &mut crate::runtime_api::CallbackContext<'_>,
        actor: usize,
        event: usize,
    ) -> Result<crate::simulation::GameActorParryReceipt, String> {
        super::secondary::parry(ctx, actor, event)
    }
    fn combat_transition_handler(
        &self,
    ) -> Option<crate::registry::traits::CombatTransitionHandler> {
        Some(super::stats::transition)
    }
}

impl EnergyPolicy for Kit {
    fn direct_packet_energy(
        &self,
        ability: &str,
        packet: &str,
    ) -> Option<crate::runtime_api::DirectPacketEnergyPolicy> {
        ((ability == "GA_Haniel_Melee"
            && matches!(packet, super::secondary::PLUNGE | super::secondary::RIPOSTE))
            || (ability == "GA_Haniel_QTE" && packet == super::secondary::QTE))
            .then_some(crate::runtime_api::DirectPacketEnergyPolicy {
                trigger: crate::runtime_api::PacketEnergyTrigger::AppliedHpLoss,
                event_kind: "haniel_secondary_energy",
            })
    }
    fn hit_energy(&self) -> &'static crate::runtime_api::HitEnergy {
        &crate::runtime_api::HitEnergy {
            display_name: "Haniel",
            abilities: &["GA_Haniel_Melee", "GA_Haniel_Skill"],
            source: crate::simulation::GameEnergySource::HanielHit,
            event_kind: "haniel_ordinary_hit_energy_grant",
        }
    }
}

impl CharacterKit for Kit {
    fn damage_bonus(
        &self,
        ctx: &DamageContext<'_>,
        bonus: HitModifiers,
    ) -> Result<HitModifiers, String> {
        if ctx.damage_effect_id == super::hootie::EXTRA
            && let Some(group) = ctx.packet_group_id
            && let crate::characters::RuntimeState::Haniel(state) = &ctx.actor.character
            && state.a4_extra_group.as_deref() == Some(group)
        {
            return bonus.add_damage(crate::simulation::ExactFraction::new(1, 1)?);
        }
        Ok(bonus)
    }

    fn on_hit(&self, ctx: &mut ActorHitContext<'_>) -> Result<(), String> {
        super::clock::contact(ctx)
    }
    fn initialize(
        &self,
        _request: &GameScenarioRequest,
        config: &GameActorConfig,
        actor: &mut ActorRuntime,
    ) -> Result<(), String> {
        {
            actor.character.haniel_mut()?.clock = Some(Box::default());
        }

        super::resource::initialize(config, actor)
    }
    fn on_cast(&self, ctx: &mut CastContext<'_>) -> Result<(), String> {
        super::skill::on_cast(ctx)
    }
    fn cast_buff_duration(&self, config: &GameActorConfig, ability: &str) -> Option<u64> {
        super::buff_duration(&config.awakening, ability)
    }
    fn nova_removed(
        &self,
        ctx: &mut crate::runtime_api::CallbackContext<'_>,
        owner: usize,
        target: usize,
        generation: u64,
        _command: usize,
        ended: bool,
    ) -> Result<Option<crate::runtime_api::NovaEndEffect>, String> {
        if ended {
            super::stats::nova_end(ctx, owner, target, generation)?;
        }
        Ok(None)
    }
}
