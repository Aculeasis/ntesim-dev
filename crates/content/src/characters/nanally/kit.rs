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
    fn aim_packet(&self) -> Option<&'static str> {
        Some("GE_Player_Nanally_BranchPraojectile_Damage")
    }
    fn commit_input_mode(
        &self,
        _request: &GameScenarioRequest,
        actor: &mut ActorRuntime,
        _input: crate::simulation::PlayerInput,
    ) -> Result<(), String> {
        actor.character.nanally_mut()?.riposte_ready = false;
        Ok(())
    }
    fn validate_held_ability(
        &self,
        ctx: &crate::runtime_api::HeldAbilityContext<'_>,
    ) -> Result<(), String> {
        super::clock::held::validate_hold(ctx)
    }
    fn validate_plunge(
        &self,
        ctx: &crate::runtime_api::PlungeInputContext<'_>,
    ) -> Result<(), String> {
        super::plunge::validate_input(ctx)
    }
    fn utility_invocation(
        &self,
        actor: &ActorRuntime,
        ability: &str,
        now: u64,
    ) -> Option<crate::runtime_api::UtilityInvocation> {
        super::removal::select(actor, ability, now)
    }
    fn recovery_lock_override(
        &self,
        request: &GameScenarioRequest,
        actor: &ActorRuntime,
        ability: &str,
        _now: u64,
    ) -> Option<u64> {
        super::clock::recovery(request, actor, ability)
    }
    fn normal_action_override(
        &self,
        actor: &ActorRuntime,
        _now: u64,
    ) -> Option<crate::runtime_api::NormalActionOverride> {
        super::riposte::replacement(actor)
    }
    fn on_critical_dodge(&self, ctx: &mut CastContext<'_>) -> Result<(), String> {
        ctx.actor.character.nanally_mut()?.riposte_ready = true;
        Ok(())
    }
    fn validate_packet_admission(
        &self,
        _config: &GameActorConfig,
        actor: &ActorRuntime,
        ability: &str,
        packet: &str,
        _time_us: u64,
    ) -> Result<(), String> {
        super::riposte::validate(actor, ability, packet)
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
        super::clock::held::replacement(actor, input, now)
    }
    fn committed_input(
        &self,
        ctx: &mut crate::runtime_api::CallbackContext<'_>,
        command_index: usize,
        actor: usize,
        input: crate::simulation::PlayerInput,
    ) -> Result<(), String> {
        super::clock::input(ctx, actor, command_index, input)?;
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
                super::clock::skill_timing();
        }
        if kind == "burst" {
            (timing.recovery_us, timing.cooldown_us, timing.hit_delay_us) =
                super::clock::burst_timing();
        }
    }
    fn public_plunge(&self) -> Option<crate::build::PublicAction> {
        Some(super::plunge::public_action())
    }
}

impl FieldPolicy for Kit {
    fn on_field_exit(
        &self,
        ctx: &mut crate::runtime_api::CallbackContext<'_>,
        owner: usize,
        continue_redirect: bool,
    ) -> Result<(), String> {
        super::skill::on_field_exit(ctx, owner, continue_redirect)
    }
    fn entry_action(
        &self,
        _request: &GameScenarioRequest,
        _state: &crate::simulation::state::GameSimulatorState,
        _old: usize,
        _new: usize,
        qualified_support: bool,
    ) -> Result<Option<crate::runtime_api::OwnerEntryAction>, String> {
        Ok(
            qualified_support.then_some(crate::runtime_api::OwnerEntryAction::Support(
                &super::support::ENTRY,
            )),
        )
    }
    fn validate_interrupt(&self, request: &GameScenarioRequest) -> Result<(), String> {
        super::clock::validate_interrupt(request)
    }
    fn interrupt(
        &self,
        ctx: &mut crate::runtime_api::CallbackContext<'_>,
        owner: usize,
        event: usize,
    ) -> Result<crate::simulation::GameActorInterruptReceipt, String> {
        super::clock::interrupt(ctx, owner, event)
    }
    fn on_defeat(&self, actor: &mut ActorRuntime) {
        if let Ok(state) = actor.character.nanally_mut() {
            state.clock = Default::default();
            state.underboss_until_us = 0;
            state.underboss_coordinate = None;
            state.authority_until_us = 0;
            state.authority_command = None;
            state.authority_started_us = 0;
            state.authority_recast_unlock_us = 0;
            state.normal_stage = 0;
            state.normal_started_us = None;
            state.riposte_ready = false;
            state.heavy_resume = None;
        }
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
        super::combat::transition(ctx, actor, event)
    }
}

impl EnergyPolicy for Kit {
    fn direct_packet_energy(
        &self,
        ability: &str,
        packet: &str,
    ) -> Option<crate::runtime_api::DirectPacketEnergyPolicy> {
        super::riposte::direct_packet_energy(ability, packet)
            .or_else(|| super::support::direct_packet_energy(ability, packet))
    }
    fn hit_energy(&self) -> &'static crate::runtime_api::HitEnergy {
        &crate::runtime_api::HitEnergy {
            display_name: "Nanally",
            abilities: &["GA_Nanally_Melee", "GA_Nanally_Skill"],
            source: crate::simulation::GameEnergySource::NanallyHit,
            event_kind: "nanally_ordinary_hit_energy_grant",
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
        let breakthrough = ntesim_data::skill_levels::breakthrough(
            &config.character_id,
            config.character_level,
            config.character_max_level,
        )?;
        let state = actor.character.nanally_mut()?;
        state.fair_duel_unlocked = breakthrough >= 4;
        state.blossom_enhancement_unlocked = breakthrough >= 2;
        Ok(())
    }
    fn blossom_emission_profile(
        &self,
        actor: &ActorRuntime,
    ) -> Option<crate::runtime_api::BlossomEmissionProfile> {
        super::blossom::profile(actor)
    }
    fn observe_cycle_hit(
        &self,
        ctx: &mut crate::runtime_api::CallbackContext<'_>,
        owner: usize,
        hit_index: usize,
        hits: &[crate::simulation::hit_history::SettledHit],
    ) -> Result<(), String> {
        super::fair_duel::observe_cycle(ctx, owner, hit_index, hits)
    }
    fn observe_party_hit(
        &self,
        ctx: &mut crate::runtime_api::CallbackContext<'_>,
        owner: usize,
        hit_index: usize,
        hits: &[crate::simulation::hit_history::SettledHit],
        _packet_group: Option<&str>,
    ) -> Result<(), String> {
        super::fair_duel::observe_direct(ctx, owner, hit_index, hits)
    }
    fn on_hit(&self, ctx: &mut ActorHitContext<'_>) -> Result<(), String> {
        super::clock::contact(ctx)
    }
    fn on_cast(&self, ctx: &mut CastContext<'_>) -> Result<(), String> {
        if super::riposte::on_cast(ctx)? {
            return Ok(());
        }
        if super::clock::held::resume_cast(ctx)? {
            return Ok(());
        }
        ctx.actor.character.nanally_mut()?.riposte_ready = false;
        ctx.actor.character.nanally_mut()?.heavy_resume = None;
        super::skill::on_cast(ctx)
    }
    fn damage_bonus(
        &self,
        ctx: &DamageContext<'_>,
        bonus: HitModifiers,
    ) -> Result<HitModifiers, String> {
        super::awakenings::damage_bonus(ctx, bonus)
    }
    fn crit_bonus(&self, ctx: &DamageContext<'_>) -> Result<ExactFraction, String> {
        super::awakenings::crit_bonus(ctx)
    }
    fn cast_buff_duration(&self, config: &GameActorConfig, ability: &str) -> Option<u64> {
        super::buff_duration(&config.awakening, ability)
    }
    fn on_hp_loss_hit(&self, ctx: &mut CastContext<'_>) -> Result<(), String> {
        super::authority::on_hit(ctx)
    }
    fn cancel_after_defeat(&self, effect_id: &str) -> bool {
        super::riposte::cancel_after_defeat(effect_id)
    }
}
