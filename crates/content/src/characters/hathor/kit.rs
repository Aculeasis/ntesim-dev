use crate::registry::traits::{
    ActionPolicy, CharacterKit, EnergyPolicy, FieldPolicy, UltimateInterrupt,
};
use crate::runtime_api::{
    ActorHitContext, CastContext, DamageContext, DamageSourceContext, HitModifiers,
};
use crate::simulation::state::ActorRuntime;
use crate::simulation::{ExactFraction, GameActorConfig, GameScenarioRequest};

pub(crate) struct Kit;

const GROUNDED_CONTROLS: &str =
    "Hathor grounded controls support paid Dodge/Jump with explicit stamina";

impl ActionPolicy for Kit {
    fn inputs(&self) -> crate::registry::traits::InputBindings {
        crate::registry::traits::InputBindings {
            jump: true,
            stamina: crate::registry::traits::StaminaProfile::DashAndJump(GROUNDED_CONTROLS),
            back_dash: true,
            held_passthrough: true,
        }
    }
    fn validate_held_ability(
        &self,
        ctx: &crate::runtime_api::HeldAbilityContext<'_>,
    ) -> Result<(), String> {
        super::held::validate_hold(ctx)
    }
    fn validate_held_entry(
        &self,
        request: &GameScenarioRequest,
        command: usize,
    ) -> Result<(), String> {
        super::branch::validate_held_entry(request, command)
    }
    fn validate_plunge(
        &self,
        ctx: &crate::runtime_api::PlungeInputContext<'_>,
    ) -> Result<(), String> {
        super::air::validate_plunge(ctx)
    }
    fn validate_player_input(
        &self,
        request: &GameScenarioRequest,
        input: crate::simulation::PlayerInput,
    ) -> Result<(), String> {
        use crate::simulation::PlayerInput;
        if !matches!(input, PlayerInput::Dash | PlayerInput::Jump) {
            return Err(GROUNDED_CONTROLS.into());
        }
        self.inputs().stamina.validate(request, input)
    }
    fn normal_action_override(
        &self,
        actor: &ActorRuntime,
        _now: u64,
    ) -> Option<crate::runtime_api::NormalActionOverride> {
        super::secondary::replacement(actor)
    }
    fn on_critical_dodge(&self, ctx: &mut CastContext<'_>) -> Result<(), String> {
        ctx.actor.character.hathor_mut()?.riposte_ready_us = Some(ctx.time_us);
        Ok(())
    }
    fn on_player_input(
        &self,
        _req: &GameScenarioRequest,
        actor: &mut ActorRuntime,
        _input: crate::simulation::PlayerInput,
    ) -> Result<(), String> {
        actor.character.hathor_mut()?.riposte_ready_us = None;
        Ok(())
    }
    fn validate_packet_admission(
        &self,
        _config: &GameActorConfig,
        actor: &ActorRuntime,
        _ability: &str,
        packet: &str,
        now: u64,
    ) -> Result<(), String> {
        if packet == super::secondary::RIPOSTE
            && matches!(&actor.character,crate::characters::RuntimeState::Hathor(s) if s.riposte_ready_us.is_none_or(|t|t>now))
        {
            return Err("Hathor Riposte response is not ready".into());
        }
        Ok(())
    }
    fn validate_ability_admission(
        &self,
        _req: &GameScenarioRequest,
        _config: &GameActorConfig,
        actor: &ActorRuntime,
        _ability: &str,
        _now: u64,
    ) -> Result<(), String> {
        super::combat::admission(actor)
    }
    fn validate_player_input_state(
        &self,
        _req: &GameScenarioRequest,
        actor: &ActorRuntime,
    ) -> Result<(), String> {
        super::combat::admission(actor)
    }
    fn ultimate_interrupt(&self, actor: &ActorRuntime) -> UltimateInterrupt {
        if super::clock::controls::branch_locked(actor) {
            UltimateInterrupt::Blocked
        } else {
            UltimateInterrupt::Animation
        }
    }
    fn recovery_lock_override(
        &self,
        req: &GameScenarioRequest,
        actor: &ActorRuntime,
        ability: &str,
        now: u64,
    ) -> Option<u64> {
        super::clock::controls::recovery(req, actor, ability, now).or_else(|| {
            true.then(|| super::cyclone::recovery(actor, ability, now))
                .flatten()
        })
    }
    fn resource_admission_failure(
        &self,
        request: &GameScenarioRequest,
        command: usize,
        actor: &ActorRuntime,
        ability: &str,
        now: u64,
        stamina: Option<&crate::simulation::CombatStaminaReport>,
    ) -> Option<crate::simulation::rejection::AdmissionFailure> {
        if let Some(failure) = super::air::admission(request, command, stamina) {
            return Some(failure);
        }
        if ability == "GA_Hathor_Skill" {
            super::cyclone::failure(actor, now)
        } else {
            None
        }
    }
    fn primary_packet(&self, ability: &str) -> Option<&'static str> {
        super::primary_packet(ability)
    }
    fn committed_input(
        &self,
        ctx: &mut crate::runtime_api::CallbackContext<'_>,
        command_index: usize,
        actor: usize,
        input: crate::simulation::PlayerInput,
    ) -> Result<(), String> {
        super::clock::controls::committed(ctx, actor, command_index, input)?;
        Ok(())
    }
    fn normal_plunge(&self) -> Option<(&'static str, Option<(u64, u64)>)> {
        Some((super::air::PACKET, None))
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
    fn on_field_exit(
        &self,
        ctx: &mut crate::runtime_api::CallbackContext<'_>,
        owner: usize,
        continue_redirect: bool,
    ) -> Result<(), String> {
        ctx.state.actors[owner]
            .character
            .hathor_mut()?
            .emergency_delivery_until_us = 0;
        super::burst::clear(ctx, owner)?;
        let state = ctx.state.actors[owner].character.hathor_mut()?;
        state.riposte_ready_us = None;
        ctx.state
            .buffs
            .remove_owned_buff("hathor.cyclone_def", "character:1025", owner);
        if !continue_redirect {
            super::clock::stop(
                &mut ctx.state.actors[owner],
                ctx.queue,
                ctx.state.current_time_us,
            )?;
        }
        Ok(())
    }
    fn interrupt_handler(&self) -> Option<crate::registry::traits::InterruptHandler> {
        Some(super::clock::interrupt)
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
            "Hathor parry requires an explicit combat stamina profile for Dodge".into()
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
        Some(super::combat::transition)
    }
}

impl EnergyPolicy for Kit {
    fn direct_packet_energy(
        &self,
        ability: &str,
        packet: &str,
    ) -> Option<crate::runtime_api::DirectPacketEnergyPolicy> {
        if ability == "GA_Hathor_Melee" && packet == super::air::PACKET {
            return Some(crate::runtime_api::DirectPacketEnergyPolicy {
                trigger: crate::runtime_api::PacketEnergyTrigger::AppliedHpLoss,
                event_kind: "hathor_airattack_energy",
            });
        }
        if super::skill::is_direct_packet(ability, packet) {
            return Some(crate::runtime_api::DirectPacketEnergyPolicy {
                trigger: crate::runtime_api::PacketEnergyTrigger::AppliedHpLoss,
                event_kind: "hathor_direct_packet_energy_grant",
            });
        }
        ((ability == "GA_Hathor_Melee"
            && matches!(
                packet,
                super::secondary::RIPOSTE | super::secondary::RIPOSTE2
            ))
            || (ability == "GA_Hathor_QTE"
                && matches!(packet, super::secondary::QTE | super::secondary::QTE2)))
        .then_some(crate::runtime_api::DirectPacketEnergyPolicy {
            trigger: crate::runtime_api::PacketEnergyTrigger::AppliedHpLoss,
            event_kind: "hathor_secondary_energy",
        })
    }
    fn hit_energy(&self) -> &'static crate::runtime_api::HitEnergy {
        &crate::runtime_api::HitEnergy {
            display_name: "Hathor",
            abilities: &["GA_Hathor_Melee", "GA_Hathor_Skill"],
            source: crate::simulation::GameEnergySource::HathorHit,
            event_kind: "hathor_ordinary_hit_energy_grant",
        }
    }
    fn unmodeled_packet_energy(&self, ability: &str, packet: &str) -> bool {
        matches!(
            (ability, packet),
            (
                "GA_Hathor_Melee",
                "GE_Player_Hathor_Branch_Damage" | "GE_Player_Hathor_AirAttack_Damage"
            )
        )
    }
}

impl CharacterKit for Kit {
    fn on_revive(
        &self,
        ctx: &mut crate::runtime_api::CallbackContext<'_>,
        owner: usize,
    ) -> Result<(), String> {
        if !ctx.state.actors[owner]
            .character
            .hathor_mut()?
            .out_of_combat
        {
            super::gaze::initialize_owner(ctx, owner, "ActionAdmission")?;
        }
        Ok(())
    }
    fn initialize(
        &self,
        req: &GameScenarioRequest,
        config: &GameActorConfig,
        actor: &mut ActorRuntime,
    ) -> Result<(), String> {
        {
            actor.character.hathor_mut()?.clock = Some(Box::default());
        }
        super::power::initialize(req, config, actor)?;
        {
            actor.character.hathor_mut()?.burst = Some(Box::default());
        }
        Ok(())
    }
    fn source_atk_percent(
        &self,
        _request: &GameScenarioRequest,
        _config: &GameActorConfig,
        actor: &ActorRuntime,
        now: u64,
        _world: u64,
    ) -> Result<ExactFraction, String> {
        super::burst::atk_percent(actor, now)
    }
    fn on_hit(&self, ctx: &mut ActorHitContext<'_>) -> Result<(), String> {
        super::clock::contact(ctx)?;
        super::secondary::contact(ctx)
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
    fn crit_bonus(
        &self,
        ctx: &crate::runtime_api::CriticalContext<'_>,
    ) -> Result<ExactFraction, String> {
        super::awakenings::crit_bonus(ctx)
    }
    fn crit_rate_bonus(
        &self,
        ctx: &crate::runtime_api::CriticalContext<'_>,
    ) -> Result<ExactFraction, String> {
        ctx.packet
            .map_or_else(|| ExactFraction::new(0, 1), super::cyclone::crit)
    }
    fn defense_ignore(&self, ctx: &DamageSourceContext<'_>) -> Result<ExactFraction, String> {
        super::awakenings::defense_ignore(ctx)
    }
    fn cast_buff_duration(&self, _config: &GameActorConfig, ability: &str) -> Option<u64> {
        super::buff_duration(ability)
    }
    fn cancel_after_defeat(&self, effect_id: &str) -> bool {
        effect_id.starts_with("GE_Player_Hathor_Melee")
    }
}
