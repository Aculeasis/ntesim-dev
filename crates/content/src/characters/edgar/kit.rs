use crate::registry::traits::{ActionPolicy, CharacterKit, EnergyPolicy, FieldPolicy};
use crate::runtime_api::{ActorHitContext, CastContext, DamageContext, HitModifiers};
use crate::simulation::state::ActorRuntime;
use crate::simulation::{ExactFraction, GameActorConfig, GameScenarioRequest};

pub(crate) struct Kit;

impl ActionPolicy for Kit {
    fn inputs(&self) -> crate::registry::traits::InputBindings {
        crate::registry::traits::InputBindings {
            jump: true,
            stamina: crate::registry::traits::StaminaProfile::DashAndJump(
                "Edgar Dodge/Jump requires explicit stamina",
            ),
            back_dash: true,
            held_passthrough: true,
            ..Default::default()
        }
    }
    fn validate_held_ability(
        &self,
        ctx: &crate::runtime_api::HeldAbilityContext<'_>,
    ) -> Result<(), String> {
        super::clock::validate_hold(ctx)
    }
    fn validate_player_input_state(
        &self,
        _request: &GameScenarioRequest,
        actor: &ActorRuntime,
    ) -> Result<(), String> {
        if matches!(&actor.character,crate::characters::RuntimeState::Edgar(s) if s.out_of_combat) {
            return Err("Edgar action requires being in combat".into());
        }
        Ok(())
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
    fn validate_plunge(
        &self,
        ctx: &crate::runtime_api::PlungeInputContext<'_>,
    ) -> Result<(), String> {
        ctx.validate_landing(super::secondary::PLUNGE, "Edgar")?;
        ctx.validate_recovery(198_548, "Edgar plunge deadline overflow")
    }
    fn on_critical_dodge(&self, ctx: &mut CastContext<'_>) -> Result<(), String> {
        super::clock::critical_dodge(ctx)
    }
    fn on_player_input(
        &self,
        _request: &GameScenarioRequest,
        actor: &mut ActorRuntime,
        _input: crate::simulation::PlayerInput,
    ) -> Result<(), String> {
        actor.character.edgar_mut()?.riposte_ready = false;
        Ok(())
    }
    fn validate_ability_admission(
        &self,
        _request: &GameScenarioRequest,
        config: &GameActorConfig,
        actor: &ActorRuntime,
        ability: &str,
        _now: u64,
    ) -> Result<(), String> {
        if matches!(&actor.character,crate::characters::RuntimeState::Edgar(s) if s.out_of_combat) {
            return Err("Edgar action requires being in combat".into());
        }
        super::awakenings::validate_burst_admission(config, actor, ability)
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
    fn leave_actor(
        &self,
        runtime: &mut ActorRuntime,
        _owner: usize,
        queue: &mut crate::simulation::timer_queue::EventQueue,
        now: u64,
        continue_redirect: bool,
    ) -> Result<(), String> {
        runtime.character.edgar_mut()?.dodge_immune_until_us = 0;
        runtime.character.reset_normal_chain();
        if !continue_redirect {
            super::clock::stop(runtime, queue, now)?;
        }
        Ok(())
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
        super::clock::interrupt(ctx, owner, event)
    }
    fn entry_action(
        &self,
        _request: &GameScenarioRequest,
        state: &crate::simulation::state::GameSimulatorState,
        _old: usize,
        new: usize,
        qualified_support: bool,
    ) -> Result<Option<crate::runtime_api::OwnerEntryAction>, String> {
        if state.actors[new].locked_until_us > state.current_time_us
            || matches!(&state.actors[new].character,crate::characters::RuntimeState::Edgar(s) if s.out_of_combat)
        {
            return Ok(None);
        }
        if qualified_support {
            return Ok(Some(crate::runtime_api::OwnerEntryAction::Support(
                &super::secondary::ENTRY,
            )));
        }
        Ok(None)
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
        super::effects::transition(ctx, actor, event)
    }
}

impl EnergyPolicy for Kit {
    fn direct_packet_energy(
        &self,
        ability: &str,
        packet: &str,
    ) -> Option<crate::runtime_api::DirectPacketEnergyPolicy> {
        ((ability == "GA_Edgar_Melee"
            && matches!(packet, super::secondary::PLUNGE | super::secondary::RIPOSTE))
            || (ability == "GA_Edgar_QTE" && packet == super::secondary::QTE))
            .then_some(crate::runtime_api::DirectPacketEnergyPolicy {
                trigger: crate::runtime_api::PacketEnergyTrigger::AppliedHpLoss,
                event_kind: "edgar_secondary_energy",
            })
    }
    fn hit_energy(&self) -> &'static crate::runtime_api::HitEnergy {
        &crate::runtime_api::HitEnergy {
            display_name: "Edgar",
            abilities: &["GA_Edgar_Melee", "GA_Edgar_Skill"],
            source: crate::simulation::GameEnergySource::EdgarHit,
            event_kind: "edgar_ordinary_hit_energy_grant",
        }
    }
}

impl CharacterKit for Kit {
    fn static_hp(
        &self,
        awakening: &ntesim_data::AwakeningSelection,
    ) -> Option<crate::build::CharacterStaticHp> {
        super::awakenings::static_hp(awakening)
    }
    fn incoming_damage_immune(&self, actor: &ActorRuntime, now: u64) -> bool {
        super::clock::immune(actor, now)
    }
    fn initialize(
        &self,
        _request: &GameScenarioRequest,
        config: &GameActorConfig,
        actor: &mut ActorRuntime,
    ) -> Result<(), String> {
        {
            actor.character.edgar_mut()?.clock = Some(Box::default());
            actor.character.edgar_mut()?.pending_charge =
                Some(ntesim_core::kernel::state::ExactPool::new(
                    ExactFraction::new(20, 1)?,
                    ExactFraction::new(0, 1)?,
                )?);
        }

        let state = actor.character.edgar_mut()?;
        state.keys_of_truth = super::awakenings::initial_keys(config.initial_resources.keys)?;
        Ok(())
    }
    fn on_hit(&self, ctx: &mut ActorHitContext<'_>) -> Result<(), String> {
        super::clock::contact(ctx)
    }
    fn observes_vitals(&self, _request: &GameScenarioRequest, _config: &GameActorConfig) -> bool {
        true
    }
    fn on_vitals_changed(
        &self,
        ctx: &mut crate::runtime_api::CallbackContext<'_>,
        owner: usize,
        changes: &[crate::simulation::vitals::HpChange],
        _trigger: crate::simulation::GameCausalTrigger,
    ) -> Result<(), String> {
        super::effects::on_vitals(ctx, owner, changes)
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
    fn cast_buff_duration(&self, config: &GameActorConfig, ability: &str) -> Option<u64> {
        super::buff_duration(&config.awakening, ability)
    }
}
