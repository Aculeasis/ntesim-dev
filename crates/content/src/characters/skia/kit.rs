use crate::registry::traits::{ActionPolicy, CharacterKit, EnergyPolicy, FieldPolicy};
use crate::runtime_api::{ActorHitContext, CastContext, DamageContext, HitModifiers};
use crate::simulation::state::ActorRuntime;
use crate::simulation::{GameActorConfig, GameScenarioRequest};

pub(crate) struct Kit;

impl ActionPolicy for Kit {
    fn recovery_lock_override(
        &self,
        request: &GameScenarioRequest,
        actor: &ActorRuntime,
        ability: &str,
        now: u64,
    ) -> Option<u64> {
        if ability == "dash"
            && let crate::characters::RuntimeState::Skia(state) = &actor.character
            && now < state.gnaw_until_us
        {
            return Some(actor.locked_until_us.max(state.gnaw_until_us));
        }
        if !request.uses_source_timing() {
            return None;
        }
        super::timing::recovery(request, actor, ability, now)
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
        if input == crate::simulation::PlayerInput::Dash {
            super::timing::committed_dash(ctx, actor, command_index)?;
        }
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
                super::entry_state::public_skill_timing();
        }
        if kind == "burst" {
            (timing.recovery_us, timing.cooldown_us, timing.hit_delay_us) =
                super::skill::public_burst_timing();
        }
    }
    fn redirect_deadline(
        &self,
        actor: &ActorRuntime,
        ability: &str,
        _command: usize,
        _held: bool,
    ) -> crate::characters::redirect_swap::Redirect {
        use crate::characters::redirect_swap::Redirect;
        if ability == "GA_Skia_Skill" {
            Redirect::Bound(super::entry_state::skill_swap_deadline(actor))
        } else {
            Redirect::Query
        }
    }
}

impl FieldPolicy for Kit {
    fn single_packet_support_for(
        &self,
        request: &GameScenarioRequest,
    ) -> Option<&'static crate::runtime_api::SinglePacketSupport> {
        request
            .uses_source_timing()
            .then_some(&super::SOURCE_SUPPORT)
            .or_else(|| self.single_packet_support())
    }
    fn single_packet_support(&self) -> Option<&'static crate::runtime_api::SinglePacketSupport> {
        Some(&super::SUPPORT)
    }
    fn on_field_exit(
        &self,
        ctx: &mut crate::runtime_api::CallbackContext<'_>,
        actor: usize,
        _continue_redirect: bool,
    ) -> Result<(), String> {
        super::entry_state::leave(ctx, actor);
        Ok(())
    }
    fn on_defeat(&self, actor: &mut ActorRuntime) {
        if let crate::characters::RuntimeState::Skia(state) = &mut actor.character {
            *state = Default::default();
        }
    }
}

impl EnergyPolicy for Kit {
    fn hit_energy(&self) -> &'static crate::runtime_api::HitEnergy {
        &crate::runtime_api::HitEnergy {
            display_name: "Skia",
            abilities: &["GA_Skia_Melee", "GA_Skia_Skill"],
            source: crate::simulation::GameEnergySource::SkiaHit,
            event_kind: "skia_ordinary_hit_energy_grant",
        }
    }
}

impl CharacterKit for Kit {
    fn reads_owned_status_counts(&self) -> bool {
        true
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
    fn cast_buff_duration(&self, config: &GameActorConfig, ability: &str) -> Option<u64> {
        super::buff_duration(&config.awakening, ability)
    }
    fn on_hit(&self, ctx: &mut ActorHitContext<'_>) -> Result<(), String> {
        super::skill::on_hit(ctx)
    }
}
