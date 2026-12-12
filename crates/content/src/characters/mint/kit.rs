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
                "Mint Dodge requires explicit combat stamina",
            ),
            back_dash: true,
            held_passthrough: true,
            ..Default::default()
        }
    }
    fn commit_input_mode(
        &self,
        _request: &GameScenarioRequest,
        actor: &mut ActorRuntime,
        _input: crate::simulation::PlayerInput,
    ) -> Result<(), String> {
        actor.character.mint_mut()?.riposte_ready = false;
        Ok(())
    }
    fn validate_held_ability(
        &self,
        ctx: &crate::runtime_api::HeldAbilityContext<'_>,
    ) -> Result<(), String> {
        super::clock::held::validate_hold(ctx)
    }
    fn select_source_command(
        &self,
        _request: &GameScenarioRequest,
        _actor: &ActorRuntime,
        command: &mut crate::simulation::GameActionCommand,
    ) -> Result<(), String> {
        super::clock::source::select(command);
        Ok(())
    }
    fn validate_plunge(
        &self,
        ctx: &crate::runtime_api::PlungeInputContext<'_>,
    ) -> Result<(), String> {
        super::clock::secondary::validate_plunge(ctx)
    }
    fn validate_player_input(
        &self,
        request: &GameScenarioRequest,
        input: crate::simulation::PlayerInput,
    ) -> Result<(), String> {
        use crate::simulation::PlayerInput;
        if input == PlayerInput::Special {
            return Err("Mint native controls support Dodge and Jump".into());
        }
        self.inputs().stamina.validate(request, input)
    }
    fn resource_admission_failure(
        &self,
        req: &GameScenarioRequest,
        command: usize,
        actor: &ActorRuntime,
        ability: &str,
        _now: u64,
        _stamina: Option<&crate::simulation::CombatStaminaReport>,
    ) -> Option<crate::simulation::rejection::AdmissionFailure> {
        super::clock::secondary::admission(req, command, actor, ability)
    }
    fn recovery_lock_override(
        &self,
        req: &GameScenarioRequest,
        actor: &ActorRuntime,
        ability: &str,
        now: u64,
    ) -> Option<u64> {
        super::clock::input_lock(req, actor, ability, now)
    }
    fn normal_action_override(
        &self,
        actor: &ActorRuntime,
        _now: u64,
    ) -> Option<crate::runtime_api::NormalActionOverride> {
        super::riposte::replacement(actor)
    }
    fn on_critical_dodge(&self, ctx: &mut CastContext<'_>) -> Result<(), String> {
        ctx.actor.character.mint_mut()?.riposte_ready = true;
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
        command_index: usize,
        actor: usize,
        input: crate::simulation::PlayerInput,
    ) -> Result<(), String> {
        super::clock::controls::committed(ctx, actor, command_index, input)?;
        Ok(())
    }
    fn normal_plunge(&self) -> Option<(&'static str, Option<(u64, u64)>)> {
        Some((super::plunge::PACKET, None))
    }
    fn supports_approach(&self, action: &str) -> bool {
        action == "attack"
    }
}

impl FieldPolicy for Kit {
    fn entry_action(
        &self,
        req: &GameScenarioRequest,
        state: &crate::simulation::state::GameSimulatorState,
        _old: usize,
        new: usize,
        qualified_support: bool,
    ) -> Result<Option<crate::runtime_api::OwnerEntryAction>, String> {
        Ok(
            super::clock::secondary::select_support(req, state, new, qualified_support)?
                .map(crate::runtime_api::OwnerEntryAction::Support),
        )
    }
    fn on_party_entry(
        &self,
        ctx: &mut crate::runtime_api::CallbackContext<'_>,
        owner: usize,
        actor: usize,
        trigger: crate::simulation::GameCausalTrigger,
    ) -> Result<(), String> {
        if owner == actor
            && matches!(
                trigger,
                crate::simulation::GameCausalTrigger::FieldEntry { .. }
            )
        {
            ctx.state.actors[owner]
                .character
                .mint_mut()?
                .entry_normal_pending = true;
        }
        Ok(())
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
        super::skill::on_field_entry(ctx, owner)
    }
    fn on_field_exit(
        &self,
        ctx: &mut crate::runtime_api::CallbackContext<'_>,
        owner: usize,
        continue_redirect: bool,
    ) -> Result<(), String> {
        super::skill::on_field_exit(ctx, owner)?;
        if !continue_redirect {
            super::clock::stop(
                &mut ctx.state.actors[owner],
                ctx.queue,
                ctx.state.current_time_us,
                ctx.state.combat_stamina.as_mut(),
            )?;
        }
        Ok(())
    }
    fn parry_input(&self) -> Option<crate::characters::parry_inputs::Input> {
        Some(crate::characters::parry_inputs::Input::Dodge)
    }
    fn validate_parry(
        &self,
        request: &GameScenarioRequest,
        _config: &GameActorConfig,
    ) -> Result<(), String> {
        super::clock::controls::validate_parry(request)
    }
    fn parry_actor(
        &self,
        ctx: &mut crate::runtime_api::CallbackContext<'_>,
        actor: usize,
        event: usize,
    ) -> Result<crate::simulation::GameActorParryReceipt, String> {
        super::clock::controls::parry(ctx, actor, event)
    }
}

impl EnergyPolicy for Kit {
    fn direct_packet_energy(
        &self,
        ability: &str,
        packet: &str,
    ) -> Option<crate::runtime_api::DirectPacketEnergyPolicy> {
        if ability == "GA_Mint019_QTE" && packet == super::clock::secondary::SUPPORT_PACKET {
            return Some(crate::runtime_api::DirectPacketEnergyPolicy {
                trigger: crate::runtime_api::PacketEnergyTrigger::AppliedHpLoss,
                event_kind: "mint_support_energy",
            });
        }
        super::riposte::direct_packet_energy(ability, packet)
    }
    fn hit_energy(&self) -> &'static crate::runtime_api::HitEnergy {
        &crate::runtime_api::HitEnergy {
            display_name: "Mint",
            abilities: &["GA_Mint019_Melee", "GA_Mint019_Skill"],
            source: crate::simulation::GameEnergySource::MintHit,
            event_kind: "mint_ordinary_hit_energy_grant",
        }
    }
}

impl CharacterKit for Kit {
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
                ctx.state.combat_stamina.as_mut(),
            )?;
            let state = ctx.state.actors[owner].character.mint_mut()?;
            state.airborne = false;
            state.entry_normal_pending = false;
            state.riposte_ready = false;
        }
        Ok(())
    }
    fn on_cast(&self, ctx: &mut CastContext<'_>) -> Result<(), String> {
        super::clock::cast(ctx)
    }
    fn on_hit(&self, ctx: &mut ActorHitContext<'_>) -> Result<(), String> {
        super::clock::contact(ctx)?;
        super::skill::on_hit(ctx)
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
    fn cast_buff_duration(&self, config: &GameActorConfig, ability: &str) -> Option<u64> {
        super::buff_duration(&config.awakening, ability)
    }
    fn cancel_after_defeat(&self, effect_id: &str) -> bool {
        super::riposte::cancel_after_defeat(effect_id)
    }
}
