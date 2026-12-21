use crate::registry::traits::{ActionPolicy, CharacterKit, EnergyPolicy, FieldPolicy};
use crate::runtime_api::{ActorHitContext, CastContext, DamageContext, HitModifiers};
use crate::simulation::state::ActorRuntime;
use crate::simulation::{ExactFraction, GameActorConfig, GameScenarioRequest};

pub(crate) struct Kit;

impl ActionPolicy for Kit {
    fn inputs(&self) -> crate::registry::traits::InputBindings {
        crate::registry::traits::InputBindings {
            jump: true,
            stamina: crate::registry::traits::StaminaProfile::CriticalOnly,
            ..Default::default()
        }
    }
    fn source_cinematic_release(
        &self,
        actor: &ActorRuntime,
        _ability: &str,
    ) -> Option<crate::characters::cinematics::Release> {
        Some(super::profile::runtime(actor).release)
    }
    fn resource_admission_failure(
        &self,
        request: &GameScenarioRequest,
        command: usize,
        actor: &ActorRuntime,
        _ability: &str,
        _now: u64,
        _stamina: Option<&crate::simulation::CombatStaminaReport>,
    ) -> Option<crate::simulation::rejection::AdmissionFailure> {
        super::secondary::plunge_admission_failure(request, command, actor)
    }
    fn normal_action_override(
        &self,
        actor: &ActorRuntime,
        _now: u64,
    ) -> Option<crate::runtime_api::NormalActionOverride> {
        super::secondary::replacement(actor)
    }
    fn on_critical_dodge(&self, ctx: &mut CastContext<'_>) -> Result<(), String> {
        let state = ctx.actor.character.zero_mut()?;
        state.riposte_ready = true;
        Ok(())
    }
    fn on_player_input(
        &self,
        _request: &GameScenarioRequest,
        actor: &mut ActorRuntime,
        input: crate::simulation::PlayerInput,
    ) -> Result<(), String> {
        super::secondary::on_input(actor, input)
    }
    fn producer_release(&self, actor: &ActorRuntime) -> Option<u64> {
        super::timing::producer_release(actor)
    }
    fn recovery_lock_override(
        &self,
        request: &GameScenarioRequest,
        actor: &ActorRuntime,
        ability: &str,
        now: u64,
    ) -> Option<u64> {
        super::timing::recovery(request, actor, ability, now)
            .or_else(|| super::secondary::jump_recovery(actor, ability))
    }
    fn validate_plunge(
        &self,
        ctx: &crate::runtime_api::PlungeInputContext<'_>,
    ) -> Result<(), String> {
        super::secondary::validate_plunge(ctx)
    }
    fn validate_packet_admission(
        &self,
        config: &GameActorConfig,
        actor: &ActorRuntime,
        ability: &str,
        packet_effect: &str,
        _time_us: u64,
    ) -> Result<(), String> {
        let profile = super::profile::build(config);
        if packet_effect == profile.riposte || packet_effect == profile.plunge {
            return super::secondary::validate_packet(actor, ability, packet_effect);
        }
        let label = match ability {
            "GA_Female046_Melee" => "Normal chain",
            "GA_Female046_Skill" => "Skill",
            "GA_Female046_UltraSkill" => "Burst",
            "GA_Female046_QTE" => "Support",
            _ => return Ok(()),
        };
        if !profile.owns(ability, packet_effect) {
            return Err(format!(
                "packet '{packet_effect}' is not admitted for Zero {label}"
            ));
        }
        Ok(())
    }
    fn primary_packet(&self, ability: &str) -> Option<&'static str> {
        super::primary_packet(ability)
    }
    fn configured_primary_packet(
        &self,
        config: &GameActorConfig,
        ability: &str,
    ) -> Option<&'static str> {
        super::profile::build(config).primary(ability)
    }
    fn back_dash(&self, request: &GameScenarioRequest) -> Result<bool, String> {
        Ok(request.combat_stamina.is_some())
    }
    fn committed_input(
        &self,
        ctx: &mut crate::runtime_api::CallbackContext<'_>,
        command_index: usize,
        actor: usize,
        input: crate::simulation::PlayerInput,
    ) -> Result<(), String> {
        super::timing::committed_input(ctx, actor, command_index, input)?;
        Ok(())
    }
    fn project_action(
        &self,
        kind: &str,
        _ability: &str,
        timing: &mut crate::runtime_api::ActionTiming,
    ) {
        match kind {
            "skill" => timing.cooldown_us = super::SKILL_COOLDOWN_US,
            "burst" => timing.cooldown_us = super::BURST_COOLDOWN_US,
            _ => {}
        }
    }
    fn normal_plunge(&self) -> Option<(&'static str, Option<(u64, u64)>)> {
        Some((super::secondary::PLUNGE, None))
    }
}

impl FieldPolicy for Kit {
    fn on_defeat(&self, actor: &mut ActorRuntime) {
        actor.character.reset_normal_chain();
        super::timing::clear(actor);
    }
    fn leave_actor(
        &self,
        runtime: &mut ActorRuntime,
        _owner: usize,
        _queue: &mut crate::simulation::timer_queue::EventQueue,
        _now: u64,
        _continue_redirect: bool,
    ) -> Result<(), String> {
        super::timing::clear(runtime);
        Ok(())
    }
    fn entry_action(
        &self,
        request: &GameScenarioRequest,
        _state: &crate::simulation::state::GameSimulatorState,
        _old: usize,
        new: usize,
        qualified_support: bool,
    ) -> Result<Option<crate::runtime_api::OwnerEntryAction>, String> {
        Ok(
            qualified_support.then_some(crate::runtime_api::OwnerEntryAction::Support(
                &super::profile::build(&request.actors[new]).support,
            )),
        )
    }
}

impl EnergyPolicy for Kit {
    fn direct_packet_energy(
        &self,
        ability: &str,
        packet: &str,
    ) -> Option<crate::runtime_api::DirectPacketEnergyPolicy> {
        super::support::direct_packet_energy(ability, packet)
            .or_else(|| super::secondary::energy(ability, packet))
    }
    fn hit_energy(&self) -> &'static crate::runtime_api::HitEnergy {
        &crate::runtime_api::HitEnergy {
            display_name: "Zero",
            abilities: &["GA_Female046_Melee", "GA_Female046_Skill"],
            source: crate::simulation::GameEnergySource::ZeroHit,
            event_kind: "zero_ordinary_hit_energy_grant",
        }
    }
}

impl CharacterKit for Kit {
    fn initialize(
        &self,
        _request: &GameScenarioRequest,
        config: &GameActorConfig,
        actor: &mut ActorRuntime,
    ) -> Result<(), String> {
        actor.character.zero_mut()?.gender = config.gender.unwrap_or_default();
        Ok(())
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
    fn crit_rate_bonus(
        &self,
        ctx: &crate::runtime_api::CriticalContext<'_>,
    ) -> Result<ExactFraction, String> {
        ctx.packet.map_or_else(
            || ExactFraction::new(0, 1),
            super::awakenings::crit_rate_bonus,
        )
    }
    fn cast_buff_duration(&self, config: &GameActorConfig, ability: &str) -> Option<u64> {
        super::buff_duration(&config.awakening, ability)
    }
    fn on_hit(&self, ctx: &mut ActorHitContext<'_>) -> Result<(), String> {
        super::skill::on_hit(ctx)
    }
    fn cancel_after_defeat(&self, effect_id: &str) -> bool {
        super::skill::cancel_after_defeat(effect_id)
    }
}
