use crate::registry::traits::{ActionPolicy, CharacterKit, EnergyPolicy, FieldPolicy};
use crate::runtime_api::{
    ActorHitContext, CastContext, DamageContext, HitModifiers, RecipientContext,
};
use crate::simulation::state::ActorRuntime;
use crate::simulation::{GameActorConfig, GameScenarioRequest};

pub(crate) struct Kit;

impl ActionPolicy for Kit {
    fn inputs(&self) -> crate::registry::traits::InputBindings {
        crate::registry::traits::InputBindings {
            jump: true,
            stamina: crate::registry::traits::StaminaProfile::Dash(
                "Blackbird dodge requires an explicit combat stamina profile",
            ),
            back_dash: true,
            ..Default::default()
        }
    }
    fn validate_held_ability(
        &self,
        ctx: &crate::runtime_api::HeldAbilityContext<'_>,
    ) -> Result<(), String> {
        super::branches::validate_hold(ctx)
    }
    fn resource_admission_failure(
        &self,
        _request: &GameScenarioRequest,
        _command: usize,
        actor: &ActorRuntime,
        ability: &str,
        now: u64,
        _stamina: Option<&crate::simulation::CombatStaminaReport>,
    ) -> Option<crate::simulation::rejection::AdmissionFailure> {
        super::skill::permission_admission_failure(actor, ability, now)
    }
    fn select_source_ability(
        &self,
        _request: &GameScenarioRequest,
        actor: &ActorRuntime,
        command: &mut crate::runtime_api::SourceAbility<'_>,
    ) -> Result<(), String> {
        super::source::select(actor, command)
    }
    fn validate_ability_admission(
        &self,
        request: &GameScenarioRequest,
        _config: &GameActorConfig,
        actor: &ActorRuntime,
        ability: &str,
        _now: u64,
    ) -> Result<(), String> {
        super::skill::validate_ability(request, actor, ability)
    }
    fn producer_release(&self, actor: &ActorRuntime) -> Option<u64> {
        super::clock::producer_release(actor)
    }
    fn launched_contact(&self, effect: &str, _remaining_us: u64) -> bool {
        // These extras only enter the queue after the parent hit spends Malice.
        // The finisher can still interrupt the remaining primary contacts.
        matches!(
            effect,
            "GE_Player_BlackBird_Evolve_Melee1_Extra_Damage"
                | "GE_Player_BlackBird_Evolve_Melee2_Extra_Damage"
                | "GE_Player_BlackBird_Evolve_Melee3_Extra_Damage"
                | "GE_Player_BlackBird_Evolve_Melee4_Extra_Damage"
                | "GE_Player_BlackBird_Evolve_Melee5_Extra_Damage"
                | "GE_Player_BlackBird_Evolve_Branch1_Extra_Damage"
                | "GE_Player_BlackBird_Evolve_Branch2_Extra_Damage"
                | "GE_Player_BlackBird_Evolve_Skill_Extra_Damage"
        )
    }
    fn recovery_lock_override(
        &self,
        request: &GameScenarioRequest,
        actor: &ActorRuntime,
        ability: &str,
        now: u64,
    ) -> Option<u64> {
        super::support::switch_lock(request, actor, ability, now)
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
    fn validate_packet_admission(
        &self,
        _config: &GameActorConfig,
        actor: &ActorRuntime,
        ability: &str,
        packet: &str,
        _now: u64,
    ) -> Result<(), String> {
        super::secondary::validate_packet(actor, ability, packet)
    }
    fn on_critical_dodge(&self, ctx: &mut CastContext<'_>) -> Result<(), String> {
        super::secondary::critical_dodge(ctx)
    }
    fn on_player_input(
        &self,
        request: &GameScenarioRequest,
        actor: &mut ActorRuntime,
        input: crate::simulation::PlayerInput,
    ) -> Result<(), String> {
        super::secondary::on_input(request, actor, input)
    }
    fn primary_packet(&self, ability: &str) -> Option<&'static str> {
        super::primary_packet(ability)
    }
    fn held_normal(
        &self,
        request: &GameScenarioRequest,
        _command: usize,
        actor: &ActorRuntime,
        input: crate::simulation::GameHoldInput,
        now: u64,
    ) -> Result<Option<crate::runtime_api::NormalActionOverride>, String> {
        super::branches::replacement(request, actor, input, now)
    }
    fn held_recovery(
        &self,
        request: &GameScenarioRequest,
        actor: &ActorRuntime,
        _ability: &str,
        input: crate::simulation::GameHoldInput,
        now: u64,
    ) -> Result<Option<u64>, String> {
        super::branches::recovery_override(request, actor, input, now)
    }
    fn held_input_window(
        &self,
        request: &GameScenarioRequest,
        actor: &ActorRuntime,
        now: u64,
    ) -> Option<Result<u64, String>> {
        Some(super::branches::input_window(request, actor, now))
    }
    fn committed_input(
        &self,
        ctx: &mut crate::runtime_api::CallbackContext<'_>,
        command_index: usize,
        actor: usize,
        input: crate::simulation::PlayerInput,
    ) -> Result<(), String> {
        super::clock::on_input(ctx, actor, command_index, input)?;
        Ok(())
    }
    fn cancel_recovery(
        &self,
        request: &GameScenarioRequest,
        actor: &ActorRuntime,
        ability: &str,
        now: u64,
    ) -> Result<Option<u64>, String> {
        super::cancel::recovery_override(request, actor, ability, now)
    }
    fn normal_plunge(&self) -> Option<(&'static str, Option<(u64, u64)>)> {
        Some((super::secondary::PLUNGE, None))
    }
}

impl FieldPolicy for Kit {
    fn on_party_entry(
        &self,
        ctx: &mut crate::runtime_api::CallbackContext<'_>,
        owner: usize,
        entering: usize,
        _trigger: crate::simulation::GameCausalTrigger,
    ) -> Result<(), String> {
        if owner == entering {
            super::form::enter(ctx, owner)
        } else {
            Ok(())
        }
    }
    fn entry_action(
        &self,
        request: &GameScenarioRequest,
        state: &crate::simulation::state::GameSimulatorState,
        _old: usize,
        new: usize,
        qualified_support: bool,
    ) -> Result<Option<crate::runtime_api::OwnerEntryAction>, String> {
        Ok(
            super::support::select(request, state, new, qualified_support)?
                .map(crate::runtime_api::OwnerEntryAction::Support),
        )
    }
    fn on_field_exit(
        &self,
        ctx: &mut crate::runtime_api::CallbackContext<'_>,
        owner: usize,
        continue_redirect: bool,
    ) -> Result<(), String> {
        super::secondary::on_exit(&mut ctx.state.actors[owner])?;
        if !continue_redirect {
            super::clock::on_exit(ctx, owner)?;
        }
        super::form::exit(ctx, owner)
    }
    fn parry_input(&self) -> Option<crate::characters::parry_inputs::Input> {
        Some(crate::characters::parry_inputs::Input::Dodge)
    }
    fn parry_actor(
        &self,
        ctx: &mut crate::runtime_api::CallbackContext<'_>,
        actor: usize,
        event: usize,
    ) -> Result<crate::simulation::GameActorParryReceipt, String> {
        super::combat::parry(ctx, actor, event)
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
        super::secondary::energy(ability, packet)
            .or_else(|| super::support::energy(ability, packet))
    }
    fn hit_energy(&self) -> &'static crate::runtime_api::HitEnergy {
        &crate::runtime_api::HitEnergy {
            display_name: "Blackbird",
            abilities: &[
                "GA_BlackBird_Melee",
                "GA_BlackBird_Skill",
                "GA_BlackBird_Evolve_Melee",
                "GA_BlackBird_Evolve_Skill",
            ],
            source: crate::simulation::GameEnergySource::BlackbirdHit,
            event_kind: "blackbird_ordinary_hit_energy_grant",
        }
    }
}

impl CharacterKit for Kit {
    fn on_connected_packet(
        &self,
        ctx: &mut crate::runtime_api::CallbackContext<'_>,
        key: usize,
        hit: &crate::simulation::hit_history::ConnectedHit<'_>,
    ) -> Result<(), String> {
        super::malice::connected(ctx, key, hit)
    }
    fn observe_party_hit(
        &self,
        ctx: &mut crate::runtime_api::CallbackContext<'_>,
        owner: usize,
        hit_index: usize,
        hits: &[crate::simulation::hit_history::SettledHit],
        packet_group: Option<&str>,
    ) -> Result<(), String> {
        super::bird::observe(ctx, owner, hit_index, hits, packet_group)
    }
    fn initialize(
        &self,
        request: &GameScenarioRequest,
        config: &GameActorConfig,
        actor: &mut ActorRuntime,
    ) -> Result<(), String> {
        super::malice::initialize(request, config, actor)
    }
    fn grants_packet_cycle(&self, effect: &str, _group: Option<&str>) -> bool {
        effect.starts_with("GE_Player_BlackBird_")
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
    fn on_hit(&self, ctx: &mut ActorHitContext<'_>) -> Result<(), String> {
        super::skill::on_hit(ctx)
    }
    fn recipient_modifiers(
        &self,
        ctx: &RecipientContext<'_>,
        value: &mut HitModifiers,
    ) -> Result<(), String> {
        super::awakenings::recipient_modifiers(ctx, value)
    }
    fn cancel_after_defeat(&self, effect_id: &str) -> bool {
        super::secondary::cancel_after_defeat(effect_id)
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
        crate::simulation::reactions::enhancement::end(
            ctx.request,
            ctx.state,
            owner,
            target,
            generation,
            ended,
        )
    }
}
