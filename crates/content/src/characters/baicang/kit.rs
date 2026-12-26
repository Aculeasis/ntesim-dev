use crate::registry::traits::{ActionPolicy, CharacterKit, EnergyPolicy, FieldPolicy};
use crate::runtime_api::{
    ActorHitContext, CastContext, DamageContext, HitModifiers, RecipientContext,
};
use crate::simulation::state::ActorRuntime;
use crate::simulation::{ExactFraction, GameActorConfig, GameScenarioRequest};

pub(crate) struct Kit;

impl ActionPolicy for Kit {
    fn launched_contact(&self, effect: &str, remaining_us: u64) -> bool {
        // A Burst can interrupt between successive launches. Each projectile
        // is independent once only its travel time remains.
        let travel_us = match effect {
            "GE_Player_Cang_Skill_Damage" | "GE_Player_Cang_SkillB_Damage" => 650_000,
            super::branches::BRANCH1_1_PACKET => 250_000,
            super::branches::BRANCH2_1_PACKET => 450_000,
            _ => return false,
        };
        remaining_us <= travel_us
    }

    fn inputs(&self) -> crate::registry::traits::InputBindings {
        crate::registry::traits::InputBindings {
            jump: true,
            stamina: crate::registry::traits::StaminaProfile::Dash(
                "Baicang dodge requires an explicit combat stamina profile",
            ),
            ..Default::default()
        }
    }
    fn commit_input_mode(
        &self,
        request: &GameScenarioRequest,
        actor: &mut ActorRuntime,
        input: crate::simulation::PlayerInput,
    ) -> Result<(), String> {
        super::cancel::commit_input_mode(request, actor, input)?;
        Ok(())
    }
    fn validate_held_ability(
        &self,
        ctx: &crate::runtime_api::HeldAbilityContext<'_>,
    ) -> Result<(), String> {
        super::hold::validate_hold(ctx)
    }
    fn validate_plunge(
        &self,
        ctx: &crate::runtime_api::PlungeInputContext<'_>,
    ) -> Result<(), String> {
        super::plunge::validate_input(ctx)
    }
    fn recovery_lock_override(
        &self,
        request: &GameScenarioRequest,
        actor: &ActorRuntime,
        ability_id: &str,
        now_us: u64,
    ) -> Option<u64> {
        super::cancel::recovery_override(request, actor, ability_id, now_us)
    }
    fn normal_action_override(
        &self,
        actor: &ActorRuntime,
        _now: u64,
    ) -> Option<crate::runtime_api::NormalActionOverride> {
        super::riposte::replacement(actor)
    }
    fn on_critical_dodge(&self, ctx: &mut CastContext<'_>) -> Result<(), String> {
        let state = ctx.actor.character.baicang_mut()?;
        state.riposte_ready = true;
        state.derived_skill_stage = 3;
        state.derived_skill_stage_expires_at_us =
            ctx.actor.locked_until_us.saturating_add(2_000_000);
        Ok(())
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
        super::hold::replacement(actor, input, now)
    }
    fn held_recovery(
        &self,
        _request: &GameScenarioRequest,
        actor: &ActorRuntime,
        ability: &str,
        input: crate::simulation::GameHoldInput,
        _now: u64,
    ) -> Result<Option<u64>, String> {
        Ok(
            (ability == "GA_Cang_Melee" && input.duration_us >= super::hold::THRESHOLD_US)
                .then_some(actor.locked_until_us),
        )
    }
    fn committed_input(
        &self,
        ctx: &mut crate::runtime_api::CallbackContext<'_>,
        command_index: usize,
        actor: usize,
        input: crate::simulation::PlayerInput,
    ) -> Result<(), String> {
        super::cancel::on_committed_input(ctx, actor, command_index, input)?;
        Ok(())
    }
    fn project_action(
        &self,
        kind: &str,
        _ability: &str,
        timing: &mut crate::runtime_api::ActionTiming,
    ) {
        if kind == "skill" {
            timing.cooldown_us = 14_000_000;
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
        let runtime = &mut ctx.state.actors[owner];
        let state = runtime.character.baicang_mut()?;
        state.entry_jump_pending = false;
        // A continuing Skill can still be interrupted before its first emission.
        if continue_redirect && let Some(command) = runtime.redirect_cast {
            return super::clock::skill_flight(ctx, owner, command);
        }
        state.cancel_window = None;
        state.clock.end_action();
        if runtime.hp == 0 {
            use crate::callbacks::ContentEvent;
            use crate::simulation::events::GameEventData;
            ctx.queue.retain_raw(|_, event| {
                !matches!(
                    &event.data,
                    GameEventData::Content(
                        ContentEvent::BaicangWordHeal { actor_index, .. }
                        | ContentEvent::BaicangWordSilenceA1 { actor_index }
                        | ContentEvent::BaicangWordObjurgateA1 { actor_index }
                    ) if *actor_index == owner
                )
            });
        }
        Ok(())
    }
    fn on_party_entry(
        &self,
        ctx: &mut crate::runtime_api::CallbackContext<'_>,
        owner: usize,
        _entering: usize,
        trigger: crate::simulation::GameCausalTrigger,
    ) -> Result<(), String> {
        super::fadia_assist::request_check(ctx, owner, trigger)
    }
    fn entry_action(
        &self,
        request: &GameScenarioRequest,
        state: &crate::simulation::state::GameSimulatorState,
        old: usize,
        new: usize,
        qualified_support: bool,
    ) -> Result<Option<crate::runtime_api::OwnerEntryAction>, String> {
        super::etd::entry_action(request, state, old, new, qualified_support)
    }
    fn interrupt_handler(&self) -> Option<crate::registry::traits::InterruptHandler> {
        Some(super::interrupt::apply)
    }
    fn on_defeat(&self, actor: &mut ActorRuntime) {
        if let crate::characters::RuntimeState::Baicang(state) = &mut actor.character {
            // Stale field events can still be queued when Ivory Dream revives
            // the owner. Never reuse their generation for the next cast.
            let generation = state.domain_generation.saturating_add(1);
            *state = Default::default();
            state.domain_generation = generation;
        }
    }
}

impl EnergyPolicy for Kit {
    fn direct_packet_energy(
        &self,
        ability: &str,
        effect: &str,
    ) -> Option<crate::runtime_api::DirectPacketEnergyPolicy> {
        (ability == super::fadia_assist::ABILITY && effect == super::fadia_assist::PACKET)
            .then_some(crate::runtime_api::DirectPacketEnergyPolicy {
                trigger: crate::runtime_api::PacketEnergyTrigger::AppliedHpLoss,
                event_kind: "baicang_fadia_energy_grant",
            })
    }
    fn hit_energy(&self) -> &'static crate::runtime_api::HitEnergy {
        &crate::runtime_api::HitEnergy {
            display_name: "Baicang",
            abilities: &["GA_Cang_Melee", "GA_Cang_Skill"],
            source: crate::simulation::GameEnergySource::BaicangHit,
            event_kind: "baicang_ordinary_hit_energy_grant",
        }
    }
}

impl CharacterKit for Kit {
    fn observes_vitals(&self, request: &GameScenarioRequest, config: &GameActorConfig) -> bool {
        super::fadia_assist::observes(request, config)
    }
    fn on_vitals_changed(
        &self,
        ctx: &mut crate::runtime_api::CallbackContext<'_>,
        owner: usize,
        changes: &[crate::simulation::vitals::HpChange],
        trigger: crate::simulation::GameCausalTrigger,
    ) -> Result<(), String> {
        super::fadia_assist::changed(ctx, owner, changes, trigger)
    }
    fn on_connected_packet(
        &self,
        ctx: &mut crate::runtime_api::CallbackContext<'_>,
        key: usize,
        hit: &crate::simulation::hit_history::ConnectedHit<'_>,
    ) -> Result<(), String> {
        super::fadia_assist::connected(
            ctx,
            hit.hit.actor_index,
            key,
            hit.energy_group_id,
            hit.damage_effect_id,
        )
    }
    fn source_atk_percent(
        &self,
        _request: &GameScenarioRequest,
        config: &GameActorConfig,
        actor: &ActorRuntime,
        now: u64,
        _world: u64,
    ) -> Result<ExactFraction, String> {
        super::awakenings::source_atk_percent(config, actor, now)
    }
    fn on_hit(&self, ctx: &mut ActorHitContext<'_>) -> Result<(), String> {
        super::clock::on_hit(ctx)
    }
    fn on_finish(
        &self,
        ctx: &mut crate::runtime_api::CallbackContext<'_>,
        owner: usize,
        target: usize,
    ) -> Result<(), String> {
        super::clock::execute(ctx, owner, target)
    }
    fn intercept_fatal_hit(
        &self,
        ctx: &mut crate::runtime_api::IncomingHpContext<'_>,
        vitals: &mut ntesim_core::state::VitalState,
    ) -> Result<bool, String> {
        super::survival::intercept_fatal_hit(ctx, vitals)
    }
    fn finishing_damage(
        &self,
        ctx: &crate::runtime_api::FinishHitContext<'_>,
        owner: usize,
    ) -> Result<Option<crate::runtime_api::FinishDamage>, String> {
        super::survival::finishing_damage(ctx, owner)
    }
    fn on_hp_loss_hit(&self, ctx: &mut CastContext<'_>) -> Result<(), String> {
        super::words::on_connected_hit(ctx)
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
    fn crit_rate_bonus(
        &self,
        ctx: &crate::runtime_api::CriticalContext<'_>,
    ) -> Result<ExactFraction, String> {
        super::awakenings::crit_rate_bonus(ctx)
    }
    fn cast_buff_duration(&self, config: &GameActorConfig, ability: &str) -> Option<u64> {
        super::buff_duration(&config.awakening, ability)
    }
    fn cancel_after_defeat(&self, effect_id: &str) -> bool {
        use super::words::{
            WORD_A_PACKET, WORD_B_PACKET, WORD_C_INITIAL_PACKET, WORD_C_MISSILE_PACKET,
        };
        matches!(
            effect_id,
            WORD_A_PACKET | WORD_B_PACKET | WORD_C_INITIAL_PACKET | WORD_C_MISSILE_PACKET
        )
    }
    fn recipient_modifiers(
        &self,
        ctx: &RecipientContext<'_>,
        value: &mut HitModifiers,
    ) -> Result<(), String> {
        super::awakenings::recipient_modifiers(ctx, value)
    }
}
