use crate::registry::traits::{ActionPolicy, CharacterKit, EnergyPolicy, FieldPolicy};
use crate::runtime_api::{CastContext, DamageContext, HitModifiers};
use crate::simulation::state::ActorRuntime;
use crate::simulation::{ExactFraction, GameActorConfig, GameScenarioRequest};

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
    fn commit_input_mode(
        &self,
        _request: &GameScenarioRequest,
        actor: &mut ActorRuntime,
        input: crate::simulation::PlayerInput,
    ) -> Result<(), String> {
        let state = actor.character.iroi_mut()?;
        state.riposte_ready = false;
        if matches!(
            input,
            crate::simulation::PlayerInput::Dash | crate::simulation::PlayerInput::Jump
        ) {
            state.normal_stage = 0;
            state.normal_started_us = None;
        }
        Ok(())
    }
    fn validate_held_ability(
        &self,
        _ctx: &crate::runtime_api::HeldAbilityContext<'_>,
    ) -> Result<(), String> {
        // The reached charged action selects its native timing from the hold.
        Ok(())
    }
    fn validate_plunge(
        &self,
        ctx: &crate::runtime_api::PlungeInputContext<'_>,
    ) -> Result<(), String> {
        super::plunge::validate_plunge(ctx)
    }
    fn recovery_lock_override(
        &self,
        req: &GameScenarioRequest,
        actor: &ActorRuntime,
        input: &str,
        now: u64,
    ) -> Option<u64> {
        super::clock::input_lock(req, actor, input, now)
    }
    fn normal_action_override(
        &self,
        actor: &ActorRuntime,
        _now: u64,
    ) -> Option<crate::runtime_api::NormalActionOverride> {
        super::riposte::replacement(actor)
    }
    fn on_critical_dodge(&self, ctx: &mut CastContext<'_>) -> Result<(), String> {
        ctx.actor.character.iroi_mut()?.riposte_ready = true;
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
    fn committed_input(
        &self,
        ctx: &mut crate::runtime_api::CallbackContext<'_>,
        _command_index: usize,
        actor: usize,
        _input: crate::simulation::PlayerInput,
    ) -> Result<(), String> {
        super::clock::stop(
            &mut ctx.state.actors[actor],
            ctx.queue,
            ctx.state.current_time_us,
        )?;
        Ok(())
    }
    fn project_action(
        &self,
        kind: &str,
        _ability: &str,
        timing: &mut crate::runtime_api::ActionTiming,
    ) {
        if kind == "attack" {
            timing.recovery_us = 955_811;
        }
        if kind == "burst" {
            timing.recovery_us = 4_015_812;
            timing.cooldown_us = super::skill::BURST_COOLDOWN_US;
        }
        if kind == "skill" {
            timing.recovery_us = 1_449_905;
            timing.cooldown_us = 12_000_000;
        }
    }
    fn normal_plunge(&self) -> Option<(&'static str, Option<(u64, u64)>)> {
        Some((super::plunge::PACKET, None))
    }
    fn redirect_deadline(
        &self,
        _actor: &ActorRuntime,
        _ability: &str,
        _command: usize,
        held: bool,
    ) -> crate::characters::redirect_swap::Redirect {
        use crate::characters::redirect_swap::Redirect;
        if held {
            Redirect::Bound(None)
        } else {
            Redirect::Query
        }
    }
}

impl FieldPolicy for Kit {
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
                &super::clock::SUPPORT,
            )),
        )
    }
    fn validate_interrupt(&self, _req: &GameScenarioRequest) -> Result<(), String> {
        Ok(())
    }
    fn interrupt(
        &self,
        ctx: &mut crate::runtime_api::CallbackContext<'_>,
        owner: usize,
        event: usize,
    ) -> Result<crate::simulation::GameActorInterruptReceipt, String> {
        super::clock::interrupt(ctx, owner, event)
    }
    fn on_field_entry(
        &self,
        ctx: &mut crate::runtime_api::CallbackContext<'_>,
        owner: usize,
    ) -> Result<(), String> {
        super::resource::on_field_change(ctx, owner, true)
    }
    fn on_field_exit(
        &self,
        ctx: &mut crate::runtime_api::CallbackContext<'_>,
        owner: usize,
        continue_redirect: bool,
    ) -> Result<(), String> {
        super::resource::on_field_change(ctx, owner, false)?;
        if !continue_redirect {
            super::clock::stop(
                &mut ctx.state.actors[owner],
                ctx.queue,
                ctx.state.current_time_us,
            )?;
        }
        Ok(())
    }
    fn on_defeat(&self, actor: &mut ActorRuntime) {
        super::dream::defeat(actor);
    }
    fn switch_plan(
        &self,
        request: &GameScenarioRequest,
        state: &crate::simulation::state::GameSimulatorState,
        old: usize,
        new: usize,
    ) -> Result<crate::runtime_api::SwitchPlan, String> {
        super::switch::plan(request, state, old, new)
    }
}

impl EnergyPolicy for Kit {
    fn direct_packet_energy(
        &self,
        ability: &str,
        packet: &str,
    ) -> Option<crate::runtime_api::DirectPacketEnergyPolicy> {
        if ability == "GA_Oneiroi_Skill" && packet == "GE_Player_Oneiroi_Skill_Damage" {
            return Some(crate::runtime_api::DirectPacketEnergyPolicy {
                event_kind: "iroi_skill_carrier_energy",
                trigger: crate::runtime_api::PacketEnergyTrigger::EffectApplication,
            });
        }
        if ability == super::clock::QTE && packet == super::clock::QTE_PACKET {
            return Some(crate::runtime_api::DirectPacketEnergyPolicy {
                event_kind: "iroi_support_hit_energy_grant",
                trigger: crate::runtime_api::PacketEnergyTrigger::AppliedHpLoss,
            });
        }
        super::riposte::direct_packet_energy(ability, packet)
            .or_else(|| super::plunge::direct_packet_energy(ability, packet))
    }
    fn hit_energy(&self) -> &'static crate::runtime_api::HitEnergy {
        &crate::runtime_api::HitEnergy {
            display_name: "Iroi",
            abilities: &["GA_Oneiroi_Melee", "GA_Oneiroi_Skill"],
            source: crate::simulation::GameEnergySource::IroiHit,
            event_kind: "iroi_ordinary_hit_energy_grant",
        }
    }
}

impl CharacterKit for Kit {
    fn on_hit(&self, ctx: &mut crate::runtime_api::ActorHitContext<'_>) -> Result<(), String> {
        super::clock::contact(ctx)
    }
    fn observes_vitals(&self, _req: &GameScenarioRequest, _config: &GameActorConfig) -> bool {
        true
    }
    fn on_vitals_changed(
        &self,
        ctx: &mut crate::runtime_api::CallbackContext<'_>,
        owner: usize,
        changes: &[crate::simulation::vitals::HpChange],
        trigger: crate::simulation::GameCausalTrigger,
    ) -> Result<(), String> {
        if ctx.state.actors[owner].hp == 0 {
            super::clock::stop(
                &mut ctx.state.actors[owner],
                ctx.queue,
                ctx.state.current_time_us,
            )?;
        }
        for change in changes {
            if change.actor_index != owner && change.after == 0 && change.before > 0 {
                super::regression::on_ally_fallen(ctx, owner, change.actor_index, trigger)?;
            }
        }
        Ok(())
    }
    fn on_cast(&self, ctx: &mut CastContext<'_>) -> Result<(), String> {
        if super::clock::cast(ctx)? {
            return Ok(());
        }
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
    fn crit_rate_bonus(&self, ctx: &DamageContext<'_>) -> Result<ExactFraction, String> {
        super::awakenings::crit_rate_bonus(ctx)
    }
    fn cast_buff_duration(&self, _config: &GameActorConfig, ability: &str) -> Option<u64> {
        super::buff_duration(ability)
    }
    fn on_hp_loss_hit(&self, ctx: &mut CastContext<'_>) -> Result<(), String> {
        super::skill::on_hp_loss_hit(ctx)
    }
    fn initialize(
        &self,
        _request: &GameScenarioRequest,
        config: &GameActorConfig,
        actor: &mut ActorRuntime,
    ) -> Result<(), String> {
        super::resource::initialize(config, actor)
    }
}
