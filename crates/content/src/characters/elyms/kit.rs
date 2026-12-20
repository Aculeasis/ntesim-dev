use crate::registry::traits::{
    ActionPolicy, CharacterKit, EnergyPolicy, FieldPolicy, UltimateInterrupt,
};
use crate::runtime_api::{
    ActorHitContext, CastContext, DamageContext, HitModifiers, RecipientContext,
};
use crate::simulation::state::ActorRuntime;
use crate::simulation::{ExactFraction, GameActorConfig, GameScenarioRequest};

pub(crate) struct Kit;

impl ActionPolicy for Kit {
    fn inputs(&self) -> crate::registry::traits::InputBindings {
        crate::registry::traits::InputBindings {
            jump: true,
            stamina: crate::registry::traits::StaminaProfile::Dash(
                "Elyms Evade requires an explicit combat stamina profile",
            ),
            back_dash: true,
            ..Default::default()
        }
    }
    fn aim_packet(&self) -> Option<&'static str> {
        Some("GE_Player_Elyms_Aim_Damage")
    }
    fn validate_held_ability(
        &self,
        ctx: &crate::runtime_api::HeldAbilityContext<'_>,
    ) -> Result<(), String> {
        super::secondary::validate_hold(ctx)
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
    fn ultimate_interrupt(&self, _actor: &ActorRuntime) -> UltimateInterrupt {
        UltimateInterrupt::SkillPause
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
    fn held_normal(
        &self,
        request: &GameScenarioRequest,
        _command: usize,
        actor: &ActorRuntime,
        input: crate::simulation::GameHoldInput,
        _now: u64,
    ) -> Result<Option<crate::runtime_api::NormalActionOverride>, String> {
        super::secondary::held_replacement(request, actor, input)
    }
    fn held_recovery(
        &self,
        request: &GameScenarioRequest,
        actor: &ActorRuntime,
        ability: &str,
        input: crate::simulation::GameHoldInput,
        _now: u64,
    ) -> Result<Option<u64>, String> {
        Ok(super::clock::cancel::held_recovery(
            request, actor, ability, input,
        ))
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
            "attack" => {
                timing.recovery_us = super::clock::profile::NORMAL_RECOVERY[0];
                timing.hit_delay_us = super::clock::profile::MELEE1_HITS[0].1;
            }
            "skill" => {
                timing.cooldown_us = super::parameters::PARAMETERS.skill_cooldown_us;
                timing.recovery_us = super::clock::profile::SKILL1_RECOVERY;
                timing.hit_delay_us = super::clock::profile::SKILL1_HITS[0].1;
            }
            "burst" => {
                timing.cooldown_us = super::parameters::PARAMETERS.burst_cooldown_us;
                timing.recovery_us = super::clock::profile::BURSTA_RECOVERY;
                timing.hit_delay_us = super::clock::profile::BURSTA_HITS[0].1;
            }
            _ => {}
        }
    }
    fn public_plunge(&self) -> Option<crate::build::PublicAction> {
        Some(super::secondary::public_plunge())
    }
    fn normal_plunge(&self) -> Option<(&'static str, Option<(u64, u64)>)> {
        Some((super::secondary::PLUNGE, None))
    }
}

impl FieldPolicy for Kit {
    fn single_packet_support(&self) -> Option<&'static crate::runtime_api::SinglePacketSupport> {
        Some(&super::SUPPORT)
    }
    fn on_defeat(&self, actor: &mut ActorRuntime) {
        super::skill::on_defeat(actor);
    }
    fn on_field_entry(
        &self,
        ctx: &mut crate::runtime_api::CallbackContext<'_>,
        actor: usize,
    ) -> Result<(), String> {
        super::on_the_line::on_field_entry(ctx, actor)
    }
    fn on_field_exit(
        &self,
        ctx: &mut crate::runtime_api::CallbackContext<'_>,
        actor: usize,
        continue_redirect: bool,
    ) -> Result<(), String> {
        super::clock::exit(ctx, actor, continue_redirect)?;
        super::on_the_line::on_field_exit(ctx, actor)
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
            display_name: "Elyms",
            abilities: &[
                "GA_Elyms_Melee",
                "GA_Elyms_Skill",
                "GA_Elyms_UltraSkill",
                "GA_Elyms_UltraSkillB",
            ],
            source: crate::simulation::GameEnergySource::ElymsHit,
            event_kind: "elyms_ordinary_hit_energy_grant",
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
        super::skill::initialize_actor(request, config, actor)
    }
    fn on_cast(&self, ctx: &mut CastContext<'_>) -> Result<(), String> {
        super::skill::on_cast(ctx)
    }
    fn on_hit(&self, ctx: &mut ActorHitContext<'_>) -> Result<(), String> {
        super::clock::on_hit(ctx)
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
    fn recipient_modifiers(
        &self,
        ctx: &RecipientContext<'_>,
        value: HitModifiers,
    ) -> Result<HitModifiers, String> {
        super::awakenings::recipient_modifiers(ctx, value)
    }
    fn cast_buff_duration(&self, _config: &GameActorConfig, ability: &str) -> Option<u64> {
        super::buff_duration(ability)
    }
    fn cancel_after_defeat(&self, effect_id: &str) -> bool {
        matches!(
            effect_id,
            super::secondary::RIPOSTE
                | super::on_the_line::XIETONG_A
                | super::on_the_line::XIETONG_B
        )
    }
}
