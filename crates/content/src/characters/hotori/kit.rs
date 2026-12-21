use crate::registry::traits::{ActionPolicy, CharacterKit, EnergyPolicy, FieldPolicy};
use crate::runtime_api::{
    CastContext, DamageContext, DamageSourceContext, HitModifiers, RecipientContext,
};
use crate::simulation::state::ActorRuntime;
use crate::simulation::{ExactFraction, GameActorConfig, GameScenarioRequest};

pub(crate) struct Kit;

impl ActionPolicy for Kit {
    fn inputs(&self) -> crate::registry::traits::InputBindings {
        crate::registry::traits::InputBindings {
            jump: true,
            ..Default::default()
        }
    }
    fn action_stop_policy(
        &self,
        actor: &ActorRuntime,
        ultimate: bool,
        now: u64,
    ) -> (bool, Option<u64>) {
        let Some(timepiece) = actor.timepiece() else {
            return (false, None);
        };
        (
            ultimate || timepiece.mode_active(now) || timepiece.rewinding(now),
            ultimate.then_some(timepiece.mode_generation),
        )
    }
    fn validate_held_ability(
        &self,
        ctx: &crate::runtime_api::HeldAbilityContext<'_>,
    ) -> Result<(), String> {
        super::katana::validate_hold(ctx)
    }
    fn on_player_input(
        &self,
        _request: &GameScenarioRequest,
        actor: &mut ActorRuntime,
        input: crate::simulation::PlayerInput,
    ) -> Result<(), String> {
        if matches!(
            input,
            crate::simulation::PlayerInput::Dash | crate::simulation::PlayerInput::Jump
        ) {
            super::timing::clear_followups(actor)?;
        }
        Ok(())
    }
    fn launched_contact(&self, effect: &str, remaining_us: u64) -> bool {
        super::skill::launched_contact(effect, remaining_us)
    }
    fn committed_input(
        &self,
        ctx: &mut crate::runtime_api::CallbackContext<'_>,
        _command: usize,
        actor: usize,
        input: crate::simulation::PlayerInput,
    ) -> Result<(), String> {
        if input == crate::simulation::PlayerInput::Jump
            && ctx.request.uses_source_timing()
            && let Some(domain) = ctx.state.actors[actor].action_clock
            && let Some(context) = domain.live_action_context()
            && matches!(ctx.request.actions.get(context.generation as usize),
                Some(crate::simulation::GameActionCommand::InvokeAbility { damage_effect_id, .. })
                    if damage_effect_id == "GE_Player_Jin_Melee1_Damage")
        {
            ctx.queue
                .interrupt_cast(domain, super::skill::launched_contact);
        }
        Ok(())
    }
    fn validate_plunge(
        &self,
        ctx: &crate::runtime_api::PlungeInputContext<'_>,
    ) -> Result<(), String> {
        super::plunge::validate(ctx)
    }
    fn resource_admission_failure(
        &self,
        _request: &GameScenarioRequest,
        _command: usize,
        actor: &ActorRuntime,
        ability: &str,
        now: u64,
        _stamina: Option<&crate::simulation::CombatStaminaReport>,
    ) -> Option<crate::simulation::rejection::AdmissionFailure> {
        super::timepiece::resource_admission_failure(actor, ability, now)
    }
    fn recovery_lock_override(
        &self,
        request: &GameScenarioRequest,
        actor: &ActorRuntime,
        ability_id: &str,
        now_us: u64,
    ) -> Option<u64> {
        super::timepiece::switch_lock(actor, ability_id, now_us)
            .or_else(|| super::timing::jump_gate(actor, ability_id))
            .or_else(|| super::katana::recovery_lock(actor, ability_id, now_us))
            .or_else(|| {
                super::skill::normal_followup(actor, ability_id, now_us)
                    .filter(|_| request.uses_source_timing())
            })
    }
    fn normal_action_override(
        &self,
        actor: &ActorRuntime,
        _now: u64,
    ) -> Option<crate::runtime_api::NormalActionOverride> {
        super::katana::replacement(actor)
    }
    fn normal_replacement_coordinate(&self, actor: &ActorRuntime, packet: &str) -> Option<usize> {
        if super::katana::is_katana_packet(packet) {
            Some(actor.timepiece()?.mode.as_ref()?.burst_coordinate)
        } else {
            None
        }
    }
    fn primary_packet(&self, ability: &str) -> Option<&'static str> {
        super::primary_packet(ability)
    }
    fn plunge_override(
        &self,
        actor: &ActorRuntime,
        input: crate::simulation::GamePlungeInput,
        now: u64,
    ) -> Result<Option<crate::runtime_api::NormalActionOverride>, String> {
        super::plunge::replacement(actor, input, now).map(Some)
    }
    fn plunge_packet(&self, effect: &str) -> bool {
        super::plunge::is_packet(effect)
    }
    fn held_normal(
        &self,
        _request: &GameScenarioRequest,
        _command: usize,
        actor: &ActorRuntime,
        input: crate::simulation::GameHoldInput,
        now: u64,
    ) -> Result<Option<crate::runtime_api::NormalActionOverride>, String> {
        super::katana::held_replacement(actor, input, now)
    }
    fn project_action(
        &self,
        kind: &str,
        ability: &str,
        timing: &mut crate::runtime_api::ActionTiming,
    ) {
        match kind {
            "skill" => {
                (timing.recovery_us, timing.cooldown_us, timing.hit_delay_us) =
                    super::skill::public_skill_timing();
                timing.energy_cost = super::timepiece::ability_cost(ability);
            }
            "burst" => {
                (timing.recovery_us, timing.cooldown_us, timing.hit_delay_us) =
                    super::skill::public_burst_timing();
                timing.energy_cost = super::timepiece::ability_cost(ability);
            }
            _ => {}
        }
    }
    fn normal_plunge(&self) -> Option<(&'static str, Option<(u64, u64)>)> {
        Some((super::plunge::NORMAL, None))
    }
    fn completion_gate(
        &self,
        actor: &ActorRuntime,
        now_us: u64,
        source_timing: bool,
    ) -> Option<u64> {
        super::katana::recovery_lock(actor, "GA_Jin_Melee", now_us).or_else(|| {
            super::skill::normal_followup(actor, "GA_Jin_Melee", now_us).filter(|_| source_timing)
        })
    }
}

impl FieldPolicy for Kit {
    fn leave_actor(
        &self,
        runtime: &mut ActorRuntime,
        _owner: usize,
        _queue: &mut crate::simulation::timer_queue::EventQueue,
        _now: u64,
        _continue_redirect: bool,
    ) -> Result<(), String> {
        super::timing::clear_followups(runtime)
    }
    fn single_packet_support(&self) -> Option<&'static crate::runtime_api::SinglePacketSupport> {
        Some(&super::SUPPORT)
    }
    fn interrupt_handler(&self) -> Option<crate::registry::traits::InterruptHandler> {
        Some(super::timepiece::interrupt)
    }
}

impl EnergyPolicy for Kit {
    fn hit_energy(&self) -> &'static crate::runtime_api::HitEnergy {
        &crate::runtime_api::HitEnergy {
            display_name: "Hotori",
            abilities: &["GA_Jin_Melee", "GA_Jin_Skill"],
            source: crate::simulation::GameEnergySource::HotoriHit,
            event_kind: "hotori_ordinary_hit_energy_grant",
        }
    }
    fn accepts_shared_energy(&self) -> bool {
        false
    }
    fn energy_capacity(&self) -> Option<u64> {
        Some(super::timepiece::CAPACITY)
    }
    fn validate_energy(&self, actor: &GameActorConfig) -> Result<(), String> {
        super::timepiece::initial_pool(actor.initial_resources.timepiece, actor.initial_energy)
            .map(|_| ())
    }
    fn charge_grant(
        &self,
        ctx: &mut crate::runtime_api::CallbackContext<'_>,
        recipient: usize,
        source: usize,
        raw: u64,
        bud_id: u64,
    ) -> Result<Option<bool>, String> {
        super::timepiece::grant_charge(ctx, recipient, source, raw, Some(bud_id)).map(Some)
    }
}

impl CharacterKit for Kit {
    fn on_revive(
        &self,
        ctx: &mut crate::runtime_api::CallbackContext<'_>,
        owner: usize,
    ) -> Result<(), String> {
        super::timepiece::on_revive(ctx, owner)
    }
    fn observes_vitals(&self, _request: &GameScenarioRequest, config: &GameActorConfig) -> bool {
        config.character_id == "character:1052"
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
    fn defense_ignore(&self, ctx: &DamageSourceContext<'_>) -> Result<ExactFraction, String> {
        super::awakenings::defense_ignore(ctx)
    }
    fn recipient_modifiers(
        &self,
        ctx: &RecipientContext<'_>,
        value: HitModifiers,
    ) -> Result<HitModifiers, String> {
        super::awakenings::recipient_modifiers(ctx, value)
    }
    fn initialize(
        &self,
        _request: &GameScenarioRequest,
        config: &GameActorConfig,
        actor: &mut ActorRuntime,
    ) -> Result<(), String> {
        super::initialize(config, actor)
    }
}
