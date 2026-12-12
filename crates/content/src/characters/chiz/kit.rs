use crate::registry::traits::{ActionPolicy, CharacterKit, EnergyPolicy, FieldPolicy};
use crate::runtime_api::{ActorHitContext, CastContext, DamageContext, HitContext, HitModifiers};
use crate::simulation::state::ActorRuntime;
use crate::simulation::{ExactFraction, GameActorConfig, GameScenarioRequest};

pub(crate) struct Kit;

impl ActionPolicy for Kit {
    fn inputs(&self) -> crate::registry::traits::InputBindings {
        crate::registry::traits::InputBindings {
            jump: true,
            stamina: crate::registry::traits::StaminaProfile::Dash(
                "Chiz paid Dodge requires explicit combat stamina",
            ),
            back_dash: true,
            ..Default::default()
        }
    }
    fn validate_held_ability(
        &self,
        ctx: &crate::runtime_api::HeldAbilityContext<'_>,
    ) -> Result<(), String> {
        super::pressed::held::validate_hold(ctx)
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
        super::secondary::critical_dodge(ctx)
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
            return Err("Chiz Critical Riposte requires one paid successful Critical Dodge".into());
        }
        Ok(())
    }
    fn validate_hold_stock_selection(
        &self,
        input: &crate::simulation::GameHoldInput,
    ) -> Result<(), String> {
        super::pressed::held::validate_stock_selection(input)
    }
    fn recovery_lock_override(
        &self,
        request: &GameScenarioRequest,
        actor: &ActorRuntime,
        ability: &str,
        now: u64,
    ) -> Option<u64> {
        super::pressed::held::finish::recovery(request, actor, ability, now)
            .or_else(|| super::pressed::held::switch_recovery(request, actor, ability))
            .or_else(|| super::cancel::recovery(request, actor, ability, now))
    }
    fn resource_admission_failure(
        &self,
        request: &GameScenarioRequest,
        command: usize,
        actor: &ActorRuntime,
        ability: &str,
        _now: u64,
        _stamina: Option<&crate::simulation::CombatStaminaReport>,
    ) -> Option<crate::simulation::rejection::AdmissionFailure> {
        super::barren::failure(request, command, actor, ability)
            .or_else(|| super::pressed::admission_failure(request, command, actor, ability))
    }
    fn on_player_input(
        &self,
        request: &GameScenarioRequest,
        actor: &mut ActorRuntime,
        input: crate::simulation::PlayerInput,
    ) -> Result<(), String> {
        super::secondary::on_input(request, actor, input)?;
        super::cancel::player_input(request, actor, input)?;
        super::pressed::reset(actor)
    }
    fn primary_packet(&self, ability: &str) -> Option<&'static str> {
        super::primary_packet(ability)
    }
    fn held_normal(
        &self,
        request: &GameScenarioRequest,
        command: usize,
        actor: &ActorRuntime,
        _input: crate::simulation::GameHoldInput,
        now: u64,
    ) -> Result<Option<crate::runtime_api::NormalActionOverride>, String> {
        super::barren::replacement(request, actor, command, now)
    }
    fn held_recovery(
        &self,
        _request: &GameScenarioRequest,
        actor: &ActorRuntime,
        ability: &str,
        input: crate::simulation::GameHoldInput,
        _now: u64,
    ) -> Result<Option<u64>, String> {
        Ok(super::barren::recovery(actor, ability, input))
    }
    fn committed_input(
        &self,
        ctx: &mut crate::runtime_api::CallbackContext<'_>,
        command_index: usize,
        actor: usize,
        input: crate::simulation::PlayerInput,
    ) -> Result<(), String> {
        super::cancel::committed_input(ctx, actor, input)?;
        super::secondary::committed(ctx, actor, command_index, input)?;
        Ok(())
    }
    fn normal_plunge(&self) -> Option<(&'static str, Option<(u64, u64)>)> {
        Some((super::secondary::PLUNGE, None))
    }
    fn redirect_deadline(
        &self,
        actor: &ActorRuntime,
        _ability: &str,
        command: usize,
        held: bool,
    ) -> crate::characters::redirect_swap::Redirect {
        use crate::characters::redirect_swap::Redirect;
        if held || super::pressed::held::finish::is_buffered(actor, command) {
            Redirect::Bound(None)
        } else {
            Redirect::Query
        }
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
            super::secondary::select(request, state, new, qualified_support)?
                .map(crate::runtime_api::OwnerEntryAction::Support),
        )
    }
    fn on_party_entry(
        &self,
        ctx: &mut crate::runtime_api::CallbackContext<'_>,
        owner: usize,
        entering: usize,
        _trigger: crate::simulation::GameCausalTrigger,
    ) -> Result<(), String> {
        super::finance::refresh(ctx, owner)?;
        if owner == entering {
            super::passives::field(ctx, owner, true)
        } else {
            Ok(())
        }
    }
    fn on_field_exit(
        &self,
        ctx: &mut crate::runtime_api::CallbackContext<'_>,
        actor: usize,
        _continue_redirect: bool,
    ) -> Result<(), String> {
        ctx.state.actors[actor].character.chiz_mut()?.riposte_ready = false;
        super::passives::field(ctx, actor, false)?;
        super::clock::exit(ctx, actor)?;
        super::pressed::exit(ctx, actor)?;
        super::finance::refresh(ctx, actor)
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
        super::secondary::energy(ability, packet)
            .or_else(|| super::passives::energy(ability, packet))
    }
    fn hit_energy(&self) -> &'static crate::runtime_api::HitEnergy {
        &crate::runtime_api::HitEnergy {
            display_name: "Chiz",
            abilities: &["GA_Chiichan073_Melee"],
            source: crate::simulation::GameEnergySource::ChizHit,
            event_kind: "chiz_ordinary_hit_energy_grant",
        }
    }
}

impl CharacterKit for Kit {
    fn has_before_hit(&self) -> bool {
        true
    }
    fn before_hit(&self, ctx: &mut HitContext<'_>) -> Result<(), String> {
        super::skill::before_hit(ctx)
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
            super::clock::exit(ctx, owner)?;
            super::pressed::exit(ctx, owner)?;
            ctx.state.actors[owner].character.chiz_mut()?.riposte_ready = false;
            super::market::exit(ctx, owner, true)?;
        }
        super::finance::refresh(ctx, owner)
    }
    fn initialize(
        &self,
        request: &GameScenarioRequest,
        config: &GameActorConfig,
        actor: &mut ActorRuntime,
    ) -> Result<(), String> {
        super::clock::initialize(request, actor)?;
        super::pressed::initialize(request, config, actor)?;
        super::resource::initialize(config, actor)?;
        super::finance::initialize(config, actor)?;
        super::combat::deposit(config, actor, 0).map(|_| ())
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
    fn crit_bonus(&self, ctx: &DamageContext<'_>) -> Result<ExactFraction, String> {
        super::awakenings::crit_bonus(ctx)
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
    fn on_hit(&self, ctx: &mut ActorHitContext<'_>) -> Result<(), String> {
        super::skill::on_hit(ctx)
    }
    fn initialize_combat(
        &self,
        ctx: &mut crate::runtime_api::CallbackContext<'_>,
        owner: usize,
    ) -> Result<(), String> {
        super::pressed::initialize_combat(ctx, owner)
    }
}
