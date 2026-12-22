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
                "Exe Dodge requires explicit combat stamina",
            ),
            ..Default::default()
        }
    }
    fn validate_held_ability(
        &self,
        ctx: &crate::runtime_api::HeldAbilityContext<'_>,
    ) -> Result<(), String> {
        super::combat::validate_hold(ctx)
    }
    fn primary_packet(&self, ability: &str) -> Option<&'static str> {
        super::primary_packet(ability)
    }
    fn normal_action_override(
        &self,
        actor: &ActorRuntime,
        _now: u64,
    ) -> Option<crate::runtime_api::NormalActionOverride> {
        super::combat::riposte(actor)
    }
    fn on_critical_dodge(&self, ctx: &mut CastContext<'_>) -> Result<(), String> {
        let state = ctx.actor.character.exe_mut()?;
        state.riposte_until_world_us = ctx.world_time_us.saturating_add(1_100_000);
        state.update_rating(ctx.world_time_us, ctx.config, 100);
        Ok(())
    }
    fn validate_plunge(
        &self,
        ctx: &crate::runtime_api::PlungeInputContext<'_>,
    ) -> Result<(), String> {
        super::combat::validate_plunge(ctx)
    }
    fn recovery_lock_override(
        &self,
        _request: &GameScenarioRequest,
        actor: &ActorRuntime,
        ability: &str,
        now: u64,
    ) -> Option<u64> {
        super::timing::gate(actor, ability, now)
    }
    fn held_normal(
        &self,
        _request: &GameScenarioRequest,
        _command: usize,
        actor: &ActorRuntime,
        input: crate::simulation::GameHoldInput,
        now: u64,
    ) -> Result<Option<crate::runtime_api::NormalActionOverride>, String> {
        super::combat::held(actor, input, now)
    }
    fn held_recovery(
        &self,
        _request: &GameScenarioRequest,
        actor: &ActorRuntime,
        ability: &str,
        _input: crate::simulation::GameHoldInput,
        _now: u64,
    ) -> Result<Option<u64>, String> {
        Ok(if ability == super::MELEE {
            super::timing::held_gate(actor)
        } else {
            None
        })
    }
    fn held_input_window(
        &self,
        _request: &GameScenarioRequest,
        actor: &ActorRuntime,
        _now: u64,
    ) -> Option<Result<u64, String>> {
        super::timing::held_gate(actor).map(Ok)
    }
    fn committed_input(
        &self,
        ctx: &mut crate::runtime_api::CallbackContext<'_>,
        _command_index: usize,
        actor: usize,
        input: crate::simulation::PlayerInput,
    ) -> Result<(), String> {
        if matches!(
            input,
            crate::simulation::PlayerInput::Dash | crate::simulation::PlayerInput::Jump
        ) {
            super::combat::control(ctx, actor)?;
        }
        Ok(())
    }
    fn project_action(
        &self,
        _kind: &str,
        ability: &str,
        timing: &mut crate::runtime_api::ActionTiming,
    ) {
        if let Some((impact, recovery, cooldown)) = super::timing::public_timing(ability) {
            timing.hit_delay_us = impact;
            timing.recovery_us = recovery;
            timing.cooldown_us = cooldown;
        }
    }
    fn public_plunge(&self) -> Option<crate::build::PublicAction> {
        Some(super::combat::public_plunge())
    }
}

impl FieldPolicy for Kit {
    fn single_packet_support(&self) -> Option<&'static crate::runtime_api::SinglePacketSupport> {
        Some(&super::SUPPORT)
    }
    fn leave_actor(
        &self,
        runtime: &mut ActorRuntime,
        owner: usize,
        queue: &mut crate::simulation::timer_queue::EventQueue,
        now: u64,
        continue_redirect: bool,
    ) -> Result<(), String> {
        if continue_redirect {
            return Ok(());
        }
        super::combat::halt(runtime, owner, queue, now)
    }
    fn interrupt_handler(&self) -> Option<crate::registry::traits::InterruptHandler> {
        Some(super::combat::interrupt)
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
        if ctx.state.actors[actor].hp == 0 || ctx.state.active_actor_index != actor {
            return Err("Exe parry requires a living active actor".into());
        }
        ctx.state.actors[actor].character.exe_mut()?.update_rating(
            ctx.state.mode_clock.relative_us(),
            &ctx.request.actors[actor],
            200,
        );
        Ok(crate::simulation::GameActorParryReceipt {
            event_index: event,
            actor_index: actor,
            time_us: ctx.state.current_time_us,
            malice_granted: ExactFraction::new(0, 1)?,
            skill_permission_until_us: None,
        })
    }
    fn supports_armor_pressure(&self) -> bool {
        true
    }
}

impl EnergyPolicy for Kit {
    fn hit_energy(&self) -> &'static crate::runtime_api::HitEnergy {
        &crate::runtime_api::HitEnergy {
            display_name: "Exe",
            abilities: &[
                "GA_Exe_Melee",
                "GA_Exe_Skill",
                "GA_Exe_UltraSkill",
                "GA_Exe_QTE",
            ],
            source: crate::simulation::GameEnergySource::ExeHit,
            event_kind: "exe_ordinary_hit_energy_grant",
        }
    }
}

impl CharacterKit for Kit {
    fn recipient_modifiers(
        &self,
        ctx: &crate::runtime_api::RecipientContext<'_>,
        value: &mut HitModifiers,
    ) -> Result<(), String> {
        super::passives::ally_modifiers(ctx, value)
    }
    fn initialize(
        &self,
        _request: &GameScenarioRequest,
        config: &GameActorConfig,
        actor: &mut ActorRuntime,
    ) -> Result<(), String> {
        actor.character.exe_mut()?.breakthrough = ntesim_data::skill_levels::breakthrough(
            &config.character_id,
            config.character_level,
            config.character_max_level,
        )?;
        if config.awakening.has_resonance_3() {
            let multiplier = ExactFraction::from_ratio(actor.charge_multiplier)?
                .add(ExactFraction::new(1, 4)?)?;
            actor.charge_multiplier = crate::formula::Ratio {
                numerator: u64::try_from(multiplier.numerator)
                    .map_err(|_| "Exe Charge Efficiency numerator overflow")?,
                denominator: u64::try_from(multiplier.denominator)
                    .map_err(|_| "Exe Charge Efficiency denominator overflow")?,
            };
        }
        Ok(())
    }
    fn on_cast(&self, ctx: &mut CastContext<'_>) -> Result<(), String> {
        super::combat::on_cast(ctx)
    }
    fn on_hit(&self, ctx: &mut ActorHitContext<'_>) -> Result<(), String> {
        super::passives::on_hit(ctx)
    }
    fn observes_vitals(&self, _request: &GameScenarioRequest, _config: &GameActorConfig) -> bool {
        true
    }
    fn on_vitals_changed(
        &self,
        ctx: &mut crate::runtime_api::CallbackContext<'_>,
        owner: usize,
        changes: &[crate::simulation::vitals::HpChange],
        trigger: crate::simulation::GameCausalTrigger,
    ) -> Result<(), String> {
        if matches!(
            trigger,
            crate::simulation::GameCausalTrigger::IncomingDamage { .. }
        ) && changes
            .iter()
            .any(|change| change.actor_index == owner && !change.combat_losses.is_empty())
            && ctx.state.actors[owner].hp > 0
        {
            ctx.state.actors[owner]
                .character
                .exe_mut()?
                .lower_rating_after_incoming_hit(
                    ctx.state.mode_clock.relative_us(),
                    &ctx.request.actors[owner],
                );
        }
        Ok(())
    }
    fn source_atk_percent(
        &self,
        _request: &GameScenarioRequest,
        config: &GameActorConfig,
        actor: &ActorRuntime,
        _now: u64,
        world: u64,
    ) -> Result<ExactFraction, String> {
        super::atk_percent(actor, config, world)
    }
    fn damage_bonus(
        &self,
        ctx: &DamageContext<'_>,
        bonus: HitModifiers,
    ) -> Result<HitModifiers, String> {
        super::passives::damage_bonus(ctx, bonus)
    }
    fn observe_party_hit(
        &self,
        ctx: &mut crate::runtime_api::CallbackContext<'_>,
        owner: usize,
        hit_index: usize,
        hits: &[crate::simulation::hit_history::SettledHit],
        _packet_group: Option<&str>,
    ) -> Result<(), String> {
        super::passives::observe_ally_hit(ctx, owner, &hits[hit_index])
    }
    fn finishing_damage(
        &self,
        ctx: &crate::runtime_api::FinishHitContext<'_>,
        owner: usize,
    ) -> Result<Option<crate::runtime_api::FinishDamage>, String> {
        super::passives::finish(ctx, owner)
    }
    fn on_finish(
        &self,
        ctx: &mut crate::runtime_api::CallbackContext<'_>,
        owner: usize,
        _target: usize,
    ) -> Result<(), String> {
        super::events::extend_shader(ctx, owner)
    }
}
