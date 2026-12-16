use crate::registry::traits::{ActionPolicy, CharacterKit, EnergyPolicy, FieldPolicy};
use crate::runtime_api::{
    ActorHitContext, CastContext, DamageContext, HitModifiers, RecipientContext,
};
use crate::simulation::state::ActorRuntime;
use crate::simulation::{GameActorConfig, GameScenarioRequest};

pub(crate) struct Kit;

impl ActionPolicy for Kit {
    fn inputs(&self) -> crate::registry::traits::InputBindings {
        crate::registry::traits::InputBindings {
            stamina: crate::registry::traits::StaminaProfile::CriticalOnly,
            ..Default::default()
        }
    }
    fn aim_packet(&self) -> Option<&'static str> {
        Some("GE_Player_Adler_Aim_Damage")
    }
    fn commit_input_mode(
        &self,
        _request: &GameScenarioRequest,
        actor: &mut ActorRuntime,
        input: crate::simulation::PlayerInput,
    ) -> Result<(), String> {
        if input != crate::simulation::PlayerInput::Arc {
            actor.character.reset_normal_chain();
        }
        Ok(())
    }
    fn recovery_lock_override(
        &self,
        request: &GameScenarioRequest,
        actor: &ActorRuntime,
        ability: &str,
        _now: u64,
    ) -> Option<u64> {
        super::timing::continuation(request, actor, ability)
    }
    fn primary_packet(&self, ability: &str) -> Option<&'static str> {
        super::primary_packet(ability)
    }
    fn normal_action_override(
        &self,
        actor: &ActorRuntime,
        _now: u64,
    ) -> Option<crate::runtime_api::NormalActionOverride> {
        super::riposte::replacement(actor)
    }
    fn on_critical_dodge(&self, ctx: &mut CastContext<'_>) -> Result<(), String> {
        ctx.actor.character.adler_mut()?.riposte_ready = true;
        Ok(())
    }
    fn validate_packet_admission(
        &self,
        _config: &GameActorConfig,
        actor: &ActorRuntime,
        ability_id: &str,
        packet_id: &str,
        _time_us: u64,
    ) -> Result<(), String> {
        super::riposte::validate(actor, ability_id, packet_id)
    }
    fn validate_plunge(
        &self,
        ctx: &crate::runtime_api::PlungeInputContext<'_>,
    ) -> Result<(), String> {
        super::plunge::validate_input(ctx)
    }
    fn project_action(
        &self,
        kind: &str,
        _ability: &str,
        timing: &mut crate::runtime_api::ActionTiming,
    ) {
        if let Some(values) = super::timing::public_timing(kind) {
            (timing.recovery_us, timing.cooldown_us, timing.hit_delay_us) = values;
        }
        if kind == "attack" {
            timing.advance_us = Some(super::timing::SCHEDULED_NORMAL_ADVANCE);
        }
    }
    fn public_plunge(&self) -> Option<crate::build::PublicAction> {
        Some(super::plunge::public_action())
    }
    fn redirect_deadline(
        &self,
        actor: &ActorRuntime,
        ability: &str,
        _command: usize,
        _held: bool,
    ) -> crate::characters::redirect_swap::Redirect {
        use crate::characters::redirect_swap::Redirect;
        if ability == "GA_Adler_Skill" {
            Redirect::Bound(super::timing::skill_swap_deadline(actor))
        } else {
            Redirect::Query
        }
    }
}

impl FieldPolicy for Kit {
    fn leave_actor(
        &self,
        actor: &mut ActorRuntime,
        owner: usize,
        queue: &mut crate::simulation::timer_queue::EventQueue,
        _now: u64,
        _continue_redirect: bool,
    ) -> Result<(), String> {
        if actor.hp == 0 {
            super::skill::clear_trains(actor, owner, queue)?;
        }
        Ok(())
    }
    fn before_field_entry(
        &self,
        ctx: &mut crate::runtime_api::CallbackContext<'_>,
        owner: usize,
        entering: usize,
    ) -> Result<(), String> {
        super::skill::transfer_party_shield(ctx, owner, entering)
    }
    fn single_packet_support(&self) -> Option<&'static crate::runtime_api::SinglePacketSupport> {
        Some(&super::SUPPORT)
    }
}

impl EnergyPolicy for Kit {
    fn direct_packet_energy(
        &self,
        ability: &str,
        packet: &str,
    ) -> Option<crate::runtime_api::DirectPacketEnergyPolicy> {
        super::riposte::direct_packet_energy(ability, packet)
            .or_else(|| super::plunge::direct_packet_energy(ability, packet))
    }
    fn hit_energy(&self) -> &'static crate::runtime_api::HitEnergy {
        &crate::runtime_api::HitEnergy {
            display_name: "Adler",
            abilities: &["GA_Adler_Melee", "GA_Adler_Skill"],
            source: crate::simulation::GameEnergySource::AdlerHit,
            event_kind: "adler_ordinary_hit_energy_grant",
        }
    }
}

impl CharacterKit for Kit {
    fn shield_break_overflow_effect(
        &self,
        config: &GameActorConfig,
        owner: usize,
        shield: &str,
    ) -> Option<&'static str> {
        super::skill::shield_break_overflow_effect(config, owner, shield)
    }
    fn shield_break_overflow_cap(
        &self,
        request: &GameScenarioRequest,
        state: &crate::simulation::state::GameSimulatorState,
        owner: usize,
    ) -> Result<Option<u64>, String> {
        super::skill::a4_overflow_cap(request, state, owner)
    }
    fn attached_dot_stacks(&self, actor: &ActorRuntime, target: usize, now: u64) -> u32 {
        super::skill::attached_dot_stacks(actor, target, now)
    }
    fn dot_spread_donors(
        &self,
        _owner: usize,
        actor: &ActorRuntime,
        target: usize,
        now: u64,
        donors: &mut Vec<crate::registry::DotSpreadDonor>,
    ) {
        if let Some(train) = super::skill::spread_source(actor, target, now) {
            donors.push(crate::registry::DotSpreadDonor::Adler(train.clone()));
        }
    }
    fn on_cast(&self, ctx: &mut CastContext<'_>) -> Result<(), String> {
        super::skill::on_cast(ctx)
    }
    fn damage_bonus(
        &self,
        ctx: &DamageContext<'_>,
        bonus: HitModifiers,
    ) -> Result<HitModifiers, String> {
        super::skill::damage_bonus(ctx, bonus)
    }
    fn on_hit(&self, ctx: &mut ActorHitContext<'_>) -> Result<(), String> {
        super::skill::on_hit(ctx)
    }
    fn recipient_modifiers(
        &self,
        ctx: &RecipientContext<'_>,
        value: HitModifiers,
    ) -> Result<HitModifiers, String> {
        super::skill::recipient_modifiers(ctx, value)
    }
    fn initialize(
        &self,
        _request: &GameScenarioRequest,
        config: &GameActorConfig,
        actor: &mut ActorRuntime,
    ) -> Result<(), String> {
        let state = actor.character.adler_mut()?;
        state.karma_stacks = super::awakenings::initial_karma(config.initial_resources.karma)?;
        Ok(())
    }
}
