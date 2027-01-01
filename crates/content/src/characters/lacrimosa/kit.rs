use crate::registry::traits::{ActionPolicy, CharacterKit, EnergyPolicy, FieldPolicy};
use crate::runtime_api::{CastContext, DamageContext, DamageSourceContext, HitModifiers};
use crate::simulation::state::ActorRuntime;
use crate::simulation::{ExactFraction, GameActorConfig, GameScenarioRequest};
use ntesim_data::reaction_values::ReactionResult;

pub(crate) struct Kit;

impl ActionPolicy for Kit {
    fn source_cinematic_release(
        &self,
        actor: &ActorRuntime,
        ability: &str,
    ) -> Option<crate::characters::cinematics::Release> {
        super::source_cinematic_release(actor, ability)
    }
    fn commit_input_mode(
        &self,
        _request: &GameScenarioRequest,
        actor: &mut ActorRuntime,
        input: crate::simulation::PlayerInput,
    ) -> Result<(), String> {
        if input == crate::simulation::PlayerInput::Dash {
            let locked_until_us = actor.locked_until_us;
            let state = actor.character.lacrimosa_mut()?;
            state.bat_evade_until_us = locked_until_us;
            state.normal_stage = 0;
            state.normal_started_us = None;
        }
        Ok(())
    }
    fn supports_special_input(&self) -> bool {
        true
    }
    fn special_input(&self, actor: &ActorRuntime) -> Option<(&'static str, &'static str)> {
        let state = actor.character.lacrimosa().ok()?;
        Some((
            "GA_Lacrimosa_Melee",
            if state.melee {
                "GE_Player_Lacrimosa_Pan_Damage"
            } else {
                "GE_Player_Lacrimosa_SwitchModB_Damage"
            },
        ))
    }
    fn input_mode(&self, actor: &ActorRuntime) -> Option<&'static str> {
        let state = actor.character.lacrimosa().ok()?;
        Some(if state.melee { "melee" } else { "ranged" })
    }
    fn select_source_ability(
        &self,
        _request: &GameScenarioRequest,
        actor: &ActorRuntime,
        command: &mut crate::runtime_api::SourceAbility<'_>,
    ) -> Result<(), String> {
        super::gift::select_command(actor, command);
        Ok(())
    }
    fn validate_packet_admission(
        &self,
        _config: &GameActorConfig,
        actor: &ActorRuntime,
        ability: &str,
        packet: &str,
        time: u64,
    ) -> Result<(), String> {
        super::gift::validate_packet(actor, ability, packet, time)
    }
    fn on_player_input(
        &self,
        _request: &GameScenarioRequest,
        actor: &mut ActorRuntime,
        _input: crate::simulation::PlayerInput,
    ) -> Result<(), String> {
        let state = actor.character.lacrimosa_mut()?;
        state.gift = Default::default();
        state.next_normal = None;
        actor.switch_action_locked_until_us = 0;
        Ok(())
    }
    fn recovery_lock_override(
        &self,
        request: &GameScenarioRequest,
        actor: &ActorRuntime,
        ability: &str,
        now: u64,
    ) -> Option<u64> {
        super::gift::recovery_override(actor, ability, now)
            .or_else(|| super::bat_exit::recovery_override(request, actor, ability, now))
            .or_else(|| {
                super::skill::recovery_override(actor, ability, now)
                    .filter(|_| request.uses_source_timing())
            })
    }
    fn on_critical_dodge(&self, ctx: &mut CastContext<'_>) -> Result<(), String> {
        let state = ctx.actor.character.lacrimosa_mut()?;
        state.bat_evade_until_us = 0;
        Ok(())
    }
    fn primary_packet(&self, ability: &str) -> Option<&'static str> {
        super::primary_packet(ability)
    }
    fn cooldown_override(&self, _actor: &ActorRuntime, ability: &str, effect: &str) -> Option<u64> {
        super::gift::is_slam(ability, effect).then_some(0)
    }
    fn preserves_cooldown(&self, ability: &str, effect: &str) -> bool {
        super::gift::is_slam(ability, effect)
    }
    fn project_action(
        &self,
        kind: &str,
        _ability: &str,
        timing: &mut crate::runtime_api::ActionTiming,
    ) {
        if kind == "skill" {
            timing.cooldown_us = super::sleep_in::COOLDOWN_US;
        }
    }
    fn producer_release(&self, actor: &ActorRuntime) -> Option<u64> {
        actor.character.lacrimosa().ok()?.producer_release
    }
    fn completion_gate(
        &self,
        actor: &ActorRuntime,
        now_us: u64,
        source_timing: bool,
    ) -> Option<u64> {
        super::skill::recovery_override(actor, "GA_Lacrimosa_Melee", now_us)
            .filter(|_| source_timing)
    }
}

impl FieldPolicy for Kit {
    fn combat_transition_handler(
        &self,
    ) -> Option<crate::registry::traits::CombatTransitionHandler> {
        Some(super::a5::transition)
    }
    fn interrupt_handler(&self) -> Option<crate::registry::traits::InterruptHandler> {
        Some(super::skill::interrupt)
    }
    fn on_defeat(&self, actor: &mut ActorRuntime) {
        if let Ok(state) = actor.character.lacrimosa_mut() {
            state.nightmare.clear();
            state.a5.window = Default::default();
            state.gift = Default::default();
            state.next_normal = None;
        }
    }
    fn single_packet_support(&self) -> Option<&'static crate::runtime_api::SinglePacketSupport> {
        Some(&super::SUPPORT)
    }
    fn single_packet_support_for(
        &self,
        request: &GameScenarioRequest,
    ) -> Option<&'static crate::runtime_api::SinglePacketSupport> {
        if request.uses_source_timing() {
            Some(&super::SOURCE_SUPPORT)
        } else {
            self.single_packet_support()
        }
    }
    fn on_field_exit(
        &self,
        ctx: &mut crate::runtime_api::CallbackContext<'_>,
        actor: usize,
        _continue_redirect: bool,
    ) -> Result<(), String> {
        let state = ctx.state.actors[actor].character.lacrimosa_mut()?;
        state.next_normal = None;
        super::bat_exit::on_exit(ctx, actor)?;
        super::gift::on_exit(&mut ctx.state.actors[actor], ctx.state.current_time_us)
    }
    fn free_entry(
        &self,
        request: &GameScenarioRequest,
        state: &crate::simulation::state::GameSimulatorState,
        owner: usize,
        result: ReactionResult,
    ) -> bool {
        matches!(result, ReactionResult::Nova | ReactionResult::Scorch)
            && super::support::ready(request, state, owner)
    }
    fn consume_free_entry(
        &self,
        ctx: &mut crate::runtime_api::CallbackContext<'_>,
        owner: usize,
    ) -> Result<(), String> {
        super::support::consume(ctx, owner)
    }
}

impl EnergyPolicy for Kit {
    fn hit_energy(&self) -> &'static crate::runtime_api::HitEnergy {
        &crate::runtime_api::HitEnergy {
            display_name: "Lacrimosa",
            abilities: &[
                "GA_Lacrimosa_Melee",
                "GA_Lacrimosa_Skill",
                "GA_Lacrimosa_AirAttack",
                "GA_Lacrimosa_ExtremEvadeAtk",
            ],
            source: crate::simulation::GameEnergySource::LacrimosaHit,
            event_kind: "lacrimosa_ordinary_hit_energy_grant",
        }
    }
}

impl CharacterKit for Kit {
    fn cancel_after_defeat(&self, effect_id: &str) -> bool {
        super::dot::is_blood_packet(effect_id)
    }
    fn attached_dot_stacks(&self, actor: &ActorRuntime, target: usize, now: u64) -> u32 {
        super::dot::attached_dot_stacks(actor, target, now)
    }
    fn dot_spread_donors(
        &self,
        _owner: usize,
        actor: &ActorRuntime,
        target: usize,
        now: u64,
        donors: &mut Vec<crate::registry::DotSpreadDonor>,
    ) {
        if let Some((application, stacks)) = super::dot::spread_carrier(actor, target, now) {
            donors.push(crate::registry::DotSpreadDonor::Nightmare(
                application,
                stacks,
            ));
        }
    }
    fn on_cast(&self, ctx: &mut CastContext<'_>) -> Result<(), String> {
        super::skill::on_cast(ctx)
    }
    fn on_hit(&self, ctx: &mut crate::runtime_api::ActorHitContext<'_>) -> Result<(), String> {
        super::dot::on_hit(ctx)
    }
    fn on_connected_packet(
        &self,
        ctx: &mut crate::runtime_api::CallbackContext<'_>,
        _command_index: usize,
        hit: &crate::simulation::hit_history::ConnectedHit<'_>,
    ) -> Result<(), String> {
        if super::dot::is_blood_packet(hit.damage_effect_id) {
            super::a5::observe(ctx, hit.hit, hit.companion_damage)?;
        }
        Ok(())
    }
    fn damage_bonus(
        &self,
        ctx: &DamageContext<'_>,
        bonus: HitModifiers,
    ) -> Result<HitModifiers, String> {
        super::awakenings::damage_bonus(ctx, bonus)
    }
    fn defense_ignore(&self, ctx: &DamageSourceContext<'_>) -> Result<ExactFraction, String> {
        super::awakenings::defense_ignore(ctx)
    }
    fn cast_buff_duration(&self, config: &GameActorConfig, ability: &str) -> Option<u64> {
        super::buff_duration(&config.awakening, ability)
    }
    fn triggers_cast_effects(&self, ability: &str, effect: &str) -> bool {
        !super::gift::is_slam(ability, effect)
    }
}
