use crate::registry::traits::{ActionPolicy, CharacterKit, EnergyPolicy, FieldPolicy};
use crate::runtime_api::{ActorHitContext, CastContext, DamageContext, HitModifiers};
use crate::simulation::state::ActorRuntime;
use crate::simulation::{ExactFraction, GameActorConfig, GameScenarioRequest};

pub(crate) struct Kit;

impl ActionPolicy for Kit {
    fn inputs(&self) -> crate::registry::traits::InputBindings {
        crate::registry::traits::InputBindings {
            stamina: crate::registry::traits::StaminaProfile::CriticalOnly,
            ..Default::default()
        }
    }
    fn recovery_lock_override(
        &self,
        request: &GameScenarioRequest,
        actor: &ActorRuntime,
        ability: &str,
        now: u64,
    ) -> Option<u64> {
        if !request.uses_source_timing() {
            return None;
        }
        super::timing::continuation(request, actor, ability, now)
    }
    fn on_player_input(
        &self,
        _request: &GameScenarioRequest,
        actor: &mut ActorRuntime,
        input: crate::simulation::PlayerInput,
    ) -> Result<(), String> {
        let state = actor.character.aurelia_mut()?;
        state.riposte_normal_window = None;
        if input == crate::simulation::PlayerInput::Dash {
            state.riposte_ready = false;
            state.normal_stage = 0;
            state.normal_started_us = None;
        }
        Ok(())
    }
    fn validate_plunge(
        &self,
        ctx: &crate::runtime_api::PlungeInputContext<'_>,
    ) -> Result<(), String> {
        super::plunge::validate_input(ctx)
    }
    fn normal_action_override(
        &self,
        actor: &ActorRuntime,
        _now: u64,
    ) -> Option<crate::runtime_api::NormalActionOverride> {
        super::riposte::replacement(actor)
    }
    fn on_critical_dodge(&self, ctx: &mut CastContext<'_>) -> Result<(), String> {
        let in_staccato = {
            let state = ctx.actor.character.aurelia()?;
            state.is_in_staccato(ctx.time_us)
        };
        super::cadenza::handle_a2_trigger(ctx)?;
        if in_staccato {
            super::staccato::handle_staccato_critical_dodge(ctx)?;
        } else {
            ctx.actor.character.aurelia_mut()?.riposte_ready = true;
        }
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
    fn project_action(
        &self,
        kind: &str,
        _ability: &str,
        timing: &mut crate::runtime_api::ActionTiming,
    ) {
        if let Some(values) = super::timing::public(kind) {
            (timing.recovery_us, timing.cooldown_us, timing.hit_delay_us) = values;
        }
        if kind == "attack" {
            timing.advance_us = Some(super::timing::SCHEDULED_NORMAL_ADVANCE);
        }
    }
    fn normal_plunge(&self) -> Option<(&'static str, Option<(u64, u64)>)> {
        Some((
            super::plunge::PACKET,
            Some((super::plunge::CONTACT_US, super::plunge::RECOVERY_US)),
        ))
    }
    fn redirect_deadline(
        &self,
        _actor: &ActorRuntime,
        _ability: &str,
        _command: usize,
        _held: bool,
    ) -> crate::characters::redirect_swap::Redirect {
        crate::characters::redirect_swap::Redirect::Bound(None)
    }
}

impl FieldPolicy for Kit {
    fn single_packet_support(&self) -> Option<&'static crate::runtime_api::SinglePacketSupport> {
        Some(&super::SUPPORT)
    }
    fn on_field_exit(
        &self,
        ctx: &mut crate::runtime_api::CallbackContext<'_>,
        actor: usize,
        _continue_redirect: bool,
    ) -> Result<(), String> {
        ctx.state.actors[actor]
            .character
            .aurelia_mut()?
            .riposte_ready = false;
        super::staccato::end(
            &mut ctx.state.actors[actor],
            &mut ctx.state.buffs,
            ctx.queue,
            actor,
            &ctx.request.actors[actor].character_id,
        )
    }
}

impl EnergyPolicy for Kit {
    fn direct_packet_energy(
        &self,
        ability: &str,
        packet: &str,
    ) -> Option<crate::runtime_api::DirectPacketEnergyPolicy> {
        super::riposte::direct_packet_energy(ability, packet).or_else(|| {
            (ability == "GA_Mitsuki_Melee"
                && matches!(
                    packet,
                    "GE_Player_Mitsuki_EvadeBranch_Damage"
                        | "GE_Player_Mitsuki_EvadeBranch_Power_Damage"
                        | "GE_Player_Mitsuki_AirAttack_Damage"
                ))
            .then_some(crate::runtime_api::DirectPacketEnergyPolicy {
                trigger: crate::runtime_api::PacketEnergyTrigger::AppliedHpLoss,
                event_kind: "aurelia_direct_packet_energy_grant",
            })
        })
    }
    fn hit_energy(&self) -> &'static crate::runtime_api::HitEnergy {
        &crate::runtime_api::HitEnergy {
            display_name: "Aurelia",
            abilities: &["GA_Mitsuki_Melee", "GA_Mitsuki_Skill"],
            source: crate::simulation::GameEnergySource::AureliaHit,
            event_kind: "aurelia_ordinary_hit_energy_grant",
        }
    }
}

impl CharacterKit for Kit {
    fn on_cast(&self, ctx: &mut CastContext<'_>) -> Result<(), String> {
        super::on_cast(ctx)
    }
    fn on_hit(&self, ctx: &mut ActorHitContext<'_>) -> Result<(), String> {
        super::crescendo::on_hit(ctx)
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
    fn nova_removed(
        &self,
        ctx: &mut crate::runtime_api::CallbackContext<'_>,
        owner: usize,
        target: usize,
        _generation: u64,
        command: usize,
        ended: bool,
    ) -> Result<Option<crate::runtime_api::NovaEndEffect>, String> {
        if ended {
            super::harmonics::schedule_harmonics_if_eligible(ctx, owner, target, command)?;
        }
        Ok(None)
    }
}
