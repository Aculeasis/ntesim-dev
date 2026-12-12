use crate::registry::traits::{ActionPolicy, CharacterKit, EnergyPolicy, FieldPolicy};
use crate::runtime_api::{ActorHitContext, CastContext, DamageContext, HitModifiers};
use crate::simulation::state::ActorRuntime;
use crate::simulation::{ExactFraction, GameActorConfig, GameScenarioRequest};

pub(crate) struct Kit;

impl ActionPolicy for Kit {
    fn inputs(&self) -> crate::registry::traits::InputBindings {
        crate::registry::traits::InputBindings {
            jump: true,
            stamina: crate::registry::traits::StaminaProfile::Dash(
                "Chaos dodge requires an explicit combat stamina profile",
            ),
            back_dash: true,
            hold_window: true,
            ..Default::default()
        }
    }
    fn validate_held_ability(
        &self,
        ctx: &crate::runtime_api::HeldAbilityContext<'_>,
    ) -> Result<(), String> {
        super::verdict::validate_hold(ctx)
    }
    fn normal_action_override(
        &self,
        actor: &ActorRuntime,
        _now: u64,
    ) -> Option<crate::runtime_api::NormalActionOverride> {
        super::secondary::replacement(actor)
    }
    fn validate_plunge(
        &self,
        ctx: &crate::runtime_api::PlungeInputContext<'_>,
    ) -> Result<(), String> {
        super::secondary::validate_plunge(ctx)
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
        _request: &GameScenarioRequest,
        actor: &mut ActorRuntime,
        _input: crate::simulation::PlayerInput,
    ) -> Result<(), String> {
        super::secondary::on_input(actor)
    }
    fn recovery_lock_override(
        &self,
        _request: &GameScenarioRequest,
        actor: &ActorRuntime,
        ability: &str,
        now: u64,
    ) -> Option<u64> {
        super::form::switch_lock(actor, ability, now)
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
        super::verdict::replacement(request, actor, input, now)
    }
    fn held_recovery(
        &self,
        request: &GameScenarioRequest,
        actor: &ActorRuntime,
        _ability: &str,
        input: crate::simulation::GameHoldInput,
        now: u64,
    ) -> Result<Option<u64>, String> {
        super::verdict::recovery_override(request, actor, input, now)
    }
    fn held_input_window(
        &self,
        request: &GameScenarioRequest,
        actor: &ActorRuntime,
        now: u64,
    ) -> Option<Result<u64, String>> {
        Some(super::cancel::input_window(request, actor, now))
    }
    fn committed_input(
        &self,
        ctx: &mut crate::runtime_api::CallbackContext<'_>,
        command_index: usize,
        actor: usize,
        input: crate::simulation::PlayerInput,
    ) -> Result<(), String> {
        super::secondary::committed_input(ctx, actor, command_index, input)?;
        Ok(())
    }
    fn cancel_recovery(
        &self,
        request: &GameScenarioRequest,
        actor: &ActorRuntime,
        ability: &str,
        now: u64,
    ) -> Result<Option<u64>, String> {
        super::cancel::recovery(request, actor, ability, now)
    }
    fn public_plunge(&self) -> Option<crate::build::PublicAction> {
        Some(super::secondary::public_plunge())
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
    fn validate_interrupt(&self, request: &GameScenarioRequest) -> Result<(), String> {
        super::clock::validate_interrupt(request)
    }
    fn interrupt(
        &self,
        ctx: &mut crate::runtime_api::CallbackContext<'_>,
        actor_index: usize,
        event_index: usize,
    ) -> Result<crate::simulation::GameActorInterruptReceipt, String> {
        super::clock::interrupt(ctx, actor_index, event_index)
    }
    fn on_defeat(&self, actor: &mut ActorRuntime) {
        super::form::defeat(actor);
    }
    fn on_field_exit(
        &self,
        ctx: &mut crate::runtime_api::CallbackContext<'_>,
        owner: usize,
        _continue_redirect: bool,
    ) -> Result<(), String> {
        super::clock::exit(ctx, owner)
    }
}

impl EnergyPolicy for Kit {
    fn direct_packet_energy(
        &self,
        ability: &str,
        packet: &str,
    ) -> Option<crate::runtime_api::DirectPacketEnergyPolicy> {
        super::secondary::energy(ability, packet).or_else(|| {
            (ability == "GA_Chaos071_QTE" && matches!(packet, "GE_Player_Chaos_QTE1_Damage"))
                .then_some(crate::runtime_api::DirectPacketEnergyPolicy {
                    trigger: crate::runtime_api::PacketEnergyTrigger::AppliedHpLoss,
                    event_kind: "chaos_qte_direct_packet_energy_grant",
                })
        })
    }
    fn hit_energy(&self) -> &'static crate::runtime_api::HitEnergy {
        &crate::runtime_api::HitEnergy {
            display_name: "Chaos",
            abilities: &["GA_Chaos071_Melee", "GA_Chaos071_Skill"],
            source: crate::simulation::GameEnergySource::ChaosHit,
            event_kind: "chaos_ordinary_hit_energy_grant",
        }
    }
}

impl CharacterKit for Kit {
    fn reads_owned_status_counts(&self) -> bool {
        true
    }
    fn skill_gear_trigger_on_finish(&self, _request: &GameScenarioRequest) -> bool {
        true
    }
    fn incoming_damage_immune(&self, actor: &ActorRuntime, now_us: u64) -> bool {
        super::form::immune(actor, now_us)
    }
    fn initialize(
        &self,
        request: &GameScenarioRequest,
        config: &GameActorConfig,
        actor: &mut ActorRuntime,
    ) -> Result<(), String> {
        super::resources::initialize(request, config, actor)
    }
    fn on_hit(&self, ctx: &mut ActorHitContext<'_>) -> Result<(), String> {
        super::clock::on_hit(ctx)?;
        super::resources::on_hit(ctx)
    }
    fn grants_packet_cycle(&self, effect: &str, _group: Option<&str>) -> bool {
        effect.starts_with("GE_Player_Chaos_")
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
    fn crit_rate_bonus(&self, ctx: &DamageContext<'_>) -> Result<ExactFraction, String> {
        super::awakenings::crit_rate_bonus(ctx)
    }
    fn defense_ignore(&self, ctx: &DamageContext<'_>) -> Result<ExactFraction, String> {
        super::awakenings::defense_ignore(ctx)
    }
    fn cast_buff_duration(&self, _config: &GameActorConfig, ability: &str) -> Option<u64> {
        super::buff_duration(ability)
    }
    fn cancel_after_defeat(&self, effect_id: &str) -> bool {
        matches!(effect_id, super::secondary::RIPOSTE | super::remora::PACKET)
    }
}
