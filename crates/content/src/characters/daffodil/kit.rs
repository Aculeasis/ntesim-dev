use crate::registry::traits::{ActionPolicy, CharacterKit, EnergyPolicy, FieldPolicy};
use crate::runtime_api::{
    ActorHitContext, BreakContext, BreakModifiers, CastContext, DamageContext, HitModifiers,
};
use crate::simulation::state::ActorRuntime;
use crate::simulation::{ExactFraction, GameActorConfig, GameScenarioRequest};

pub(crate) struct Kit;

impl ActionPolicy for Kit {
    fn inputs(&self) -> crate::registry::traits::InputBindings {
        crate::registry::traits::InputBindings {
            jump: true,
            stamina: crate::registry::traits::StaminaProfile::Dash(
                "Daffodil paid Dodge requires explicit combat stamina",
            ),
            back_dash: true,
            hold_window: true,
            ..Default::default()
        }
    }
    fn recovery_for_input(
        &self,
        request: &GameScenarioRequest,
        actor: &ActorRuntime,
        input: &crate::runtime_api::RecoveryInput<'_>,
        now: u64,
    ) -> Option<u64> {
        let back =
            (input.direction == Some(crate::simulation::GameDashDirection::Back)).then_some(true);
        super::clock::cancel::recovery_for_input(request, actor, input.ability, now, back)
    }
    fn validate_held_ability(
        &self,
        ctx: &crate::runtime_api::HeldAbilityContext<'_>,
    ) -> Result<(), String> {
        super::held::validate_hold(ctx)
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
    fn on_critical_dodge(&self, ctx: &mut CastContext<'_>) -> Result<(), String> {
        super::secondary::critical(ctx)
    }
    fn validate_packet_admission(
        &self,
        _config: &GameActorConfig,
        actor: &ActorRuntime,
        _ability: &str,
        packet: &str,
        _now: u64,
    ) -> Result<(), String> {
        if packet == super::secondary::RIPOSTE && super::secondary::replacement(actor).is_none() {
            return Err("Daffodil Riposte requires a paid successful Critical Dodge".into());
        }
        Ok(())
    }
    fn on_player_input(
        &self,
        _request: &GameScenarioRequest,
        actor: &mut ActorRuntime,
        _input: crate::simulation::PlayerInput,
    ) -> Result<(), String> {
        {
            actor.character.daffodil_mut()?.riposte_ready = false;
        }
        Ok(())
    }
    fn recovery_lock_override(
        &self,
        request: &GameScenarioRequest,
        actor: &ActorRuntime,
        ability: &str,
        now: u64,
    ) -> Option<u64> {
        super::clock::cancel::recovery(request, actor, ability, now)
    }
    fn primary_packet(&self, ability: &str) -> Option<&'static str> {
        super::primary_packet(ability)
    }
    fn held_normal(
        &self,
        request: &GameScenarioRequest,
        _command: usize,
        actor: &ActorRuntime,
        _input: crate::simulation::GameHoldInput,
        now: u64,
    ) -> Result<Option<crate::runtime_api::NormalActionOverride>, String> {
        super::held::replacement(request, actor, now)
    }
    fn held_recovery(
        &self,
        request: &GameScenarioRequest,
        actor: &ActorRuntime,
        _ability: &str,
        _input: crate::simulation::GameHoldInput,
        now: u64,
    ) -> Result<Option<u64>, String> {
        Ok(super::held::recovery(request, actor, now))
    }
    fn held_input_window(
        &self,
        request: &GameScenarioRequest,
        actor: &ActorRuntime,
        now: u64,
    ) -> Option<Result<u64, String>> {
        Some(super::held::input_window(request, actor, now))
    }
    fn committed_input(
        &self,
        ctx: &mut crate::runtime_api::CallbackContext<'_>,
        command_index: usize,
        actor: usize,
        input: crate::simulation::PlayerInput,
    ) -> Result<(), String> {
        super::clock::cancel::committed(ctx, actor, input)?;
        super::secondary::committed(ctx, actor, command_index, input)?;
        Ok(())
    }
    fn normal_plunge(&self) -> Option<(&'static str, Option<(u64, u64)>)> {
        Some((super::secondary::PLUNGE, None))
    }
}

impl FieldPolicy for Kit {
    fn entry_action(
        &self,
        request: &GameScenarioRequest,
        state: &crate::simulation::state::GameSimulatorState,
        old: usize,
        new: usize,
        qualified_support: bool,
    ) -> Result<Option<crate::runtime_api::OwnerEntryAction>, String> {
        if let Some(support) = super::secondary::select(request, state, new, qualified_support)? {
            return Ok(Some(crate::runtime_api::OwnerEntryAction::Support(support)));
        }
        Ok(super::phantom::select(request, state, old, new)?
            .map(crate::runtime_api::OwnerEntryAction::Attack))
    }
    fn validate_interrupt(&self, _request: &GameScenarioRequest) -> Result<(), String> {
        Ok(())
    }
    fn interrupt(
        &self,
        ctx: &mut crate::runtime_api::CallbackContext<'_>,
        owner: usize,
        event: usize,
    ) -> Result<crate::simulation::GameActorInterruptReceipt, String> {
        super::clock::cancel::interrupt(ctx, owner, event)
    }
    fn leave_actor(
        &self,
        runtime: &mut ActorRuntime,
        _owner: usize,
        queue: &mut crate::simulation::timer_queue::EventQueue,
        now: u64,
        continue_redirect: bool,
    ) -> Result<(), String> {
        runtime.character.daffodil_mut()?.dodge_immune_until_us = 0;
        if !continue_redirect {
            super::clock::stop(runtime, queue, now)?;
        }
        Ok(())
    }
    fn parry_input(&self) -> Option<crate::characters::parry_inputs::Input> {
        Some(crate::characters::parry_inputs::Input::Entry)
    }
    fn entry_parry_charge(&self, actor: &ActorRuntime, now: u64) -> bool {
        super::phantom::entry_parry_charge(actor, now)
    }
    fn validate_parry(
        &self,
        request: &GameScenarioRequest,
        config: &GameActorConfig,
    ) -> Result<(), String> {
        super::phantom::validate_parry(request, config)
    }
    fn parry_actor(
        &self,
        ctx: &mut crate::runtime_api::CallbackContext<'_>,
        actor: usize,
        event: usize,
    ) -> Result<crate::simulation::GameActorParryReceipt, String> {
        super::phantom::parry(ctx, actor, event)
    }
    fn after_support(
        &self,
        request: &GameScenarioRequest,
        state: &mut crate::simulation::state::GameSimulatorState,
        queue: &mut crate::simulation::timer_queue::EventQueue,
        owner: usize,
        command: usize,
    ) -> Result<Option<crate::runtime_api::OwnerEntryAttack>, String> {
        super::clock::step_after_support(request, state, queue, owner, command)
    }
}

impl EnergyPolicy for Kit {
    fn direct_packet_energy(
        &self,
        ability: &str,
        packet: &str,
    ) -> Option<crate::runtime_api::DirectPacketEnergyPolicy> {
        super::secondary::energy(ability, packet).or_else(|| {
            super::skill::is_direct_packet(ability, packet).then_some(
                crate::runtime_api::DirectPacketEnergyPolicy {
                    trigger: crate::runtime_api::PacketEnergyTrigger::AppliedHpLoss,
                    event_kind: "daffodil_direct_packet_energy_grant",
                },
            )
        })
    }
    fn hit_energy(&self) -> &'static crate::runtime_api::HitEnergy {
        &crate::runtime_api::HitEnergy {
            display_name: "Daffodil",
            abilities: &["GA_Daffodill_Melee", "GA_Daffodill_Skill"],
            source: crate::simulation::GameEnergySource::DaffodilHit,
            event_kind: "daffodil_ordinary_hit_energy_grant",
        }
    }
    fn unmodeled_packet_energy(&self, ability: &str, packet: &str) -> bool {
        matches!(
            (ability, packet),
            (
                "GA_Daffodill_Melee",
                "GE_Player_Daffodill_Branch1_Damage"
                    | "GE_Player_Daffodill_Branch2_Damage"
                    | "GE_Player_Daffodill_Branch3_Damage"
                    | "GE_Player_Daffodill_Branch4_Damage"
                    | "GE_Player_Daffodill_Branch5_Damage"
                    | "GE_Player_Daffodill_Branch6_Damage"
                    | "GE_Player_Daffodill_Branch7_Damage"
                    | "GE_Player_Daffodill_EntryAttack1_Damage"
                    | "GE_Player_Daffodill_EntryAttack2_Damage"
                    | "GE_Player_Daffodill_EntryAttack4_Damage"
            )
        )
    }
}

impl CharacterKit for Kit {
    fn incoming_damage_immune(&self, actor: &ActorRuntime, now: u64) -> bool {
        super::clock::dodge_immune(actor, now)
    }
    fn observes_vitals(&self, _request: &GameScenarioRequest, _config: &GameActorConfig) -> bool {
        true
    }
    fn on_vitals_changed(
        &self,
        ctx: &mut crate::runtime_api::CallbackContext<'_>,
        owner: usize,
        _changes: &[crate::simulation::vitals::HpChange],
        _trigger: crate::simulation::GameCausalTrigger,
    ) -> Result<(), String> {
        if ctx.state.actors[owner].hp == 0 {
            super::clock::stop(
                &mut ctx.state.actors[owner],
                ctx.queue,
                ctx.state.current_time_us,
            )?;
        }
        Ok(())
    }
    fn initialize(
        &self,
        _request: &GameScenarioRequest,
        config: &GameActorConfig,
        actor: &mut ActorRuntime,
    ) -> Result<(), String> {
        {
            actor.character.daffodil_mut()?.clock = Some(Box::default());
        }
        super::resonance::initialize(config, actor)
    }
    fn on_hit(&self, ctx: &mut ActorHitContext<'_>) -> Result<(), String> {
        super::clock::contact(ctx)?;
        super::phantom::on_hit(ctx)
    }
    fn break_efficiency_bonus(
        &self,
        config: &GameActorConfig,
        actor: &ActorRuntime,
        command_index: usize,
        ability: &str,
    ) -> Result<ExactFraction, String> {
        if ability != "GA_Daffodill_Skill" {
            return ExactFraction::new(0, 1);
        }
        super::resonance::break_efficiency(config, actor, command_index)
    }
    fn break_modifiers(&self, ctx: &BreakContext<'_>) -> Result<BreakModifiers, String> {
        super::break_damage::modifiers(ctx)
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
    fn defense_ignore(&self, ctx: &DamageContext<'_>) -> Result<ExactFraction, String> {
        super::awakenings::defense_ignore(ctx)
    }
    fn cast_buff_duration(&self, config: &GameActorConfig, ability: &str) -> Option<u64> {
        super::buff_duration(&config.awakening, ability)
    }
}
