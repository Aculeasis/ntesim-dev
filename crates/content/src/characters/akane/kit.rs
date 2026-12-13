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
                "Akane Evade requires an explicit combat stamina profile",
            ),
            back_dash: true,
            held_passthrough: true,
            ..Default::default()
        }
    }
    fn validate_held_ability(
        &self,
        _ctx: &crate::runtime_api::HeldAbilityContext<'_>,
    ) -> Result<(), String> {
        // The reached Rhythm Wave action resolves the hold.
        Ok(())
    }
    fn select_source_ability(
        &self,
        _request: &GameScenarioRequest,
        actor: &ActorRuntime,
        command: &mut crate::runtime_api::SourceAbility<'_>,
    ) -> Result<(), String> {
        super::skill::select_source_ability(actor, command)
    }
    fn resource_admission_failure(
        &self,
        request: &GameScenarioRequest,
        command: usize,
        actor: &ActorRuntime,
        ability: &str,
        now: u64,
        _stamina: Option<&crate::simulation::CombatStaminaReport>,
    ) -> Option<crate::simulation::rejection::AdmissionFailure> {
        super::skill::resource_admission_failure(request, command, actor, ability, now)
    }
    fn normal_action_override(
        &self,
        actor: &ActorRuntime,
        _now: u64,
    ) -> Option<crate::runtime_api::NormalActionOverride> {
        super::secondary::replacement(actor)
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
    fn primary_packet(&self, ability: &str) -> Option<&'static str> {
        super::primary_packet(ability)
    }
    fn recovery_lock_override(
        &self,
        request: &GameScenarioRequest,
        actor: &ActorRuntime,
        ability: &str,
        now: u64,
    ) -> Option<u64> {
        super::clock::cancel::recovery(request, actor, ability, now)
            .ok()
            .flatten()
    }
    fn cooldown_override(&self, actor: &ActorRuntime, ability: &str, effect: &str) -> Option<u64> {
        super::skill::cooldown_override(actor, ability, effect)
    }
    fn preserves_cooldown(&self, ability: &str, effect: &str) -> bool {
        super::skill::preserves_cooldown(ability, effect)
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
    fn project_action(
        &self,
        kind: &str,
        _ability: &str,
        timing: &mut crate::runtime_api::ActionTiming,
    ) {
        match kind {
            "skill" => {
                timing.cooldown_us = super::parameters::PARAMETERS.skill_cooldown_us;
                timing.recovery_us = 1_498_994;
                timing.hit_delay_us = 345_126;
            }
            "burst" => {
                timing.cooldown_us = super::parameters::PARAMETERS.burst_cooldown_us;
                timing.recovery_us = 4_115_238;
                timing.hit_delay_us = 2_856_699;
            }
            _ => {}
        }
    }
    fn public_plunge(&self) -> Option<crate::build::PublicAction> {
        Some(super::secondary::public_plunge())
    }
}

impl FieldPolicy for Kit {
    fn single_packet_support(&self) -> Option<&'static crate::runtime_api::SinglePacketSupport> {
        Some(&super::SUPPORT)
    }
    fn on_field_exit(
        &self,
        ctx: &mut crate::runtime_api::CallbackContext<'_>,
        actor: usize,
        continue_redirect: bool,
    ) -> Result<(), String> {
        super::clock::exit(ctx, actor, continue_redirect)
    }
}

impl EnergyPolicy for Kit {
    fn direct_packet_energy(
        &self,
        ability: &str,
        packet: &str,
    ) -> Option<crate::runtime_api::DirectPacketEnergyPolicy> {
        super::secondary::energy(ability, packet)
    }
    fn hit_energy(&self) -> &'static crate::runtime_api::HitEnergy {
        &crate::runtime_api::HitEnergy {
            display_name: "Akane Rin",
            abilities: &["GA_Akane_Melee", "GA_Akane_Skill"],
            source: crate::simulation::GameEnergySource::AkaneHit,
            event_kind: "akane_ordinary_hit_energy_grant",
        }
    }
}

impl CharacterKit for Kit {
    fn skill_gear_trigger_on_finish(&self, _request: &GameScenarioRequest) -> bool {
        true
    }
    fn initialize(
        &self,
        request: &GameScenarioRequest,
        config: &GameActorConfig,
        actor: &mut ActorRuntime,
    ) -> Result<(), String> {
        super::skill::initialize(request, config, actor)
    }
    fn on_cast(&self, ctx: &mut CastContext<'_>) -> Result<(), String> {
        super::skill::on_cast(ctx)
    }
    fn on_hit(&self, ctx: &mut ActorHitContext<'_>) -> Result<(), String> {
        super::skill::on_hit(ctx)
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
    fn cancel_after_defeat(&self, effect_id: &str) -> bool {
        matches!(
            effect_id,
            super::secondary::RIPOSTE | super::passive::PACKET
        )
    }
}
