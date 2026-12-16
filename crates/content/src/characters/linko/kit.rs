use crate::registry::traits::{ActionPolicy, CharacterKit, EnergyPolicy, FieldPolicy};
use crate::runtime_api::{ActorHitContext, CastContext, DamageContext, HitModifiers};
use crate::simulation::metadata::{ActionPacketMetadata, PacketMetadata};
use crate::simulation::state::ActorRuntime;
use crate::simulation::{GameActorConfig, GameScenarioRequest};
use ntesim_data::reaction_values::ReactionResult;
use std::sync::Arc;

pub(crate) struct Kit;

impl ActionPolicy for Kit {
    fn inputs(&self) -> crate::registry::traits::InputBindings {
        crate::registry::traits::InputBindings {
            jump: true,
            stamina: crate::registry::traits::StaminaProfile::CriticalOnly,
            held_passthrough: true,
            ..Default::default()
        }
    }
    fn validate_held_ability(
        &self,
        ctx: &crate::runtime_api::HeldAbilityContext<'_>,
    ) -> Result<(), String> {
        super::skill::validate_hold(ctx)
    }
    fn on_player_input(
        &self,
        _request: &GameScenarioRequest,
        actor: &mut ActorRuntime,
        input: crate::simulation::PlayerInput,
    ) -> Result<(), String> {
        let state = actor.character.linko_mut()?;
        state.riposte_ready = false;
        state.airborne = input == crate::simulation::PlayerInput::Jump;
        Ok(())
    }
    fn recovery_lock_override(
        &self,
        request: &GameScenarioRequest,
        actor: &ActorRuntime,
        ability: &str,
        _now: u64,
    ) -> Option<u64> {
        super::timing::recovery(request, actor, ability)
    }
    fn on_critical_dodge(&self, ctx: &mut CastContext<'_>) -> Result<(), String> {
        let state = ctx.actor.character.linko_mut()?;
        state.riposte_ready = true;
        Ok(())
    }
    fn normal_action_override(
        &self,
        actor: &ActorRuntime,
        _now: u64,
    ) -> Option<crate::runtime_api::NormalActionOverride> {
        actor.character.linko().ok()?.riposte_ready.then_some(
            crate::runtime_api::NormalActionOverride {
                packet: super::skill::RIPOSTE_PACKET,
                role: Some(crate::simulation::metadata::InputActionRole::CriticalRiposte),
                timing: Some((1_333_560, 165_839)),
            },
        )
    }
    fn validate_packet_admission(
        &self,
        _config: &GameActorConfig,
        actor: &ActorRuntime,
        _ability: &str,
        packet: &str,
        _time: u64,
    ) -> Result<(), String> {
        use super::skill;
        let state = actor.character.linko()?;
        if packet == skill::RIPOSTE_PACKET && !state.riposte_ready {
            return Err("Linko Critical Riposte requires a successful Critical Dodge.".into());
        }
        Ok(())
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
        if !request.plunge_inputs.contains_key(&command) || actor.character.linko().ok()?.airborne {
            return None;
        }
        let message = "Linko plunge requires a new Jump.";
        Some(crate::simulation::rejection::AdmissionFailure {
            reason: crate::simulation::GameAdmissionReason::Other {
                message: message.into(),
            },
            message: message.into(),
        })
    }
    fn validate_plunge(
        &self,
        ctx: &crate::runtime_api::PlungeInputContext<'_>,
    ) -> Result<(), String> {
        super::skill::validate_plunge(ctx)
    }
    fn primary_packet(&self, ability: &str) -> Option<&'static str> {
        super::primary_packet(ability)
    }
    fn held_recovery(
        &self,
        request: &GameScenarioRequest,
        actor: &ActorRuntime,
        ability: &str,
        input: crate::simulation::GameHoldInput,
        _now: u64,
    ) -> Result<Option<u64>, String> {
        Ok(super::timing::held_normal_recovery(
            request, actor, ability, input,
        ))
    }
    fn committed_input(
        &self,
        ctx: &mut crate::runtime_api::CallbackContext<'_>,
        _command_index: usize,
        actor: usize,
        input: crate::simulation::PlayerInput,
    ) -> Result<(), String> {
        super::timing::committed_input(ctx, actor, input)?;
        Ok(())
    }
    fn project_action(
        &self,
        kind: &str,
        _ability: &str,
        timing: &mut crate::runtime_api::ActionTiming,
    ) {
        if let Some(values) = super::skill::timing(kind) {
            (timing.recovery_us, timing.cooldown_us, timing.hit_delay_us) = values;
        }
    }
    fn normal_plunge(&self) -> Option<(&'static str, Option<(u64, u64)>)> {
        Some((super::skill::PLUNGE, None))
    }
    fn redirect_deadline(
        &self,
        _actor: &ActorRuntime,
        _ability: &str,
        _command: usize,
        _held: bool,
    ) -> crate::characters::redirect_swap::Redirect {
        crate::characters::redirect_swap::Redirect::Bound(None)
    }
}

impl FieldPolicy for Kit {
    fn single_packet_support(&self) -> Option<&'static crate::runtime_api::SinglePacketSupport> {
        Some(&super::SUPPORT)
    }
    fn on_defeat(&self, actor: &mut ActorRuntime) {
        super::skill::on_defeat(actor);
    }
    fn leave_actor(
        &self,
        runtime: &mut ActorRuntime,
        _owner: usize,
        _queue: &mut crate::simulation::timer_queue::EventQueue,
        _now: u64,
        _continue_redirect: bool,
    ) -> Result<(), String> {
        super::timing::leave_field(runtime)
    }
    fn on_party_entry(
        &self,
        ctx: &mut crate::runtime_api::CallbackContext<'_>,
        owner: usize,
        entering: usize,
        trigger: crate::simulation::GameCausalTrigger,
    ) -> Result<(), String> {
        super::synced::on_party_entry(ctx, owner, entering, trigger)
    }
}

impl EnergyPolicy for Kit {
    fn support_charge_actor(
        &self,
        config: &GameActorConfig,
        actors: &[ActorRuntime],
        actor: usize,
        command: usize,
        packet: &PacketMetadata,
    ) -> Result<Option<usize>, String> {
        super::synced::support_charge_actor(config, actors, actor, command, packet)
    }
    fn hit_energy(&self) -> &'static crate::runtime_api::HitEnergy {
        &crate::runtime_api::HitEnergy {
            display_name: "Linko",
            abilities: &[
                "GA_Radio072_Melee",
                "GA_Radio072_Skill",
                "GA_Radio072_AirAttack",
                "GA_Radio072_PerfectEvade",
            ],
            source: crate::simulation::GameEnergySource::LinkoHit,
            event_kind: "linko_ordinary_hit_energy_grant",
        }
    }
}

impl CharacterKit for Kit {
    fn classify_ally_support(
        &self,
        owner: &ActorRuntime,
        world_time_us: u64,
        metadata: &mut Arc<ActionPacketMetadata>,
    ) {
        super::synced::classify_ally_support(owner, world_time_us, metadata);
    }
    fn hit_reaction(
        &self,
        request: &GameScenarioRequest,
        actor: usize,
        runtime: &ActorRuntime,
        command: usize,
        effect: &str,
    ) -> Result<Option<(usize, ReactionResult)>, String> {
        super::synced::reaction_for_hit(request, actor, runtime, command, effect)
    }
    fn hexed_modifiers(
        &self,
        config: &GameActorConfig,
    ) -> Option<crate::runtime_api::HexedModifiers> {
        super::awakenings::passive_unlocked(config, 2).then_some(super::awakenings::WEAKNESS_RADAR)
    }
    fn grants_packet_cycle(&self, effect: &str, group: Option<&str>) -> bool {
        super::synced::grants_cycle(effect, group)
    }
    fn on_cast(&self, ctx: &mut CastContext<'_>) -> Result<(), String> {
        super::skill::on_cast(ctx)
    }
    fn on_hit(&self, ctx: &mut ActorHitContext<'_>) -> Result<(), String> {
        super::skill::on_hit(ctx)
    }
    fn observe_party_hit(
        &self,
        ctx: &mut crate::runtime_api::CallbackContext<'_>,
        owner: usize,
        hit_index: usize,
        hits: &[crate::simulation::hit_history::SettledHit],
        _packet_group: Option<&str>,
    ) -> Result<(), String> {
        super::synced::observe_party_hit(ctx, owner, hit_index, hits)
    }
    fn damage_bonus(
        &self,
        ctx: &DamageContext<'_>,
        bonus: HitModifiers,
    ) -> Result<HitModifiers, String> {
        super::awakenings::damage_bonus(ctx, bonus)
    }
    fn recipient_modifiers(
        &self,
        ctx: &crate::runtime_api::RecipientContext<'_>,
        value: HitModifiers,
    ) -> Result<HitModifiers, String> {
        super::awakenings::recipient_modifiers(ctx, value)
    }
    fn cast_buff_duration(&self, config: &GameActorConfig, ability: &str) -> Option<u64> {
        super::buff_duration(&config.awakening, ability)
    }
    fn cancel_after_defeat(&self, _effect_id: &str) -> bool {
        true
    }
    fn initialize_combat(
        &self,
        ctx: &mut crate::runtime_api::CallbackContext<'_>,
        owner: usize,
    ) -> Result<(), String> {
        super::synced::initialize(ctx, owner)
    }
}
