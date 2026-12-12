use crate::registry::traits::{ActionPolicy, CharacterKit, EnergyPolicy, FieldPolicy};
use crate::runtime_api::{ActorHitContext, CastContext, DamageContext, HitModifiers};
use crate::simulation::state::ActorRuntime;
use crate::simulation::{GameActorConfig, GameScenarioRequest};

pub(crate) struct Kit;

impl ActionPolicy for Kit {
    fn source_cinematic_release(
        &self,
        _actor: &ActorRuntime,
        ability: &str,
    ) -> Option<crate::characters::cinematics::Release> {
        (ability == "GA_Sagiri_UltraSkill").then_some(super::timing::BURST_RELEASE)
    }
    fn commit_input_mode(
        &self,
        _request: &GameScenarioRequest,
        actor: &mut ActorRuntime,
        _input: crate::simulation::PlayerInput,
    ) -> Result<(), String> {
        actor.character.sakiri_mut()?.riposte_ready = false;
        Ok(())
    }
    fn recovery_lock_override(
        &self,
        request: &GameScenarioRequest,
        actor: &ActorRuntime,
        ability: &str,
        now: u64,
    ) -> Option<u64> {
        super::timing::recovery(request, actor, ability, now)
    }
    fn on_player_input(
        &self,
        _request: &GameScenarioRequest,
        actor: &mut ActorRuntime,
        _input: crate::simulation::PlayerInput,
    ) -> Result<(), String> {
        super::timing::clear(actor)
    }
    fn normal_action_override(
        &self,
        actor: &ActorRuntime,
        _now: u64,
    ) -> Option<crate::runtime_api::NormalActionOverride> {
        super::riposte::replacement(actor)
    }
    fn on_critical_dodge(&self, ctx: &mut CastContext<'_>) -> Result<(), String> {
        super::riposte::arm(ctx)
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
        if kind == "skill" {
            timing.cooldown_us = 16_000_000;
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
        if matches!(ability, "GA_Sagiri_Skill" | "GA_Sagiri_Skill2") {
            Redirect::Bound(super::timing::skill_swap_deadline(actor))
        } else {
            Redirect::Query
        }
    }
}

impl FieldPolicy for Kit {
    fn entry_action(
        &self,
        request: &GameScenarioRequest,
        _state: &crate::simulation::state::GameSimulatorState,
        _old: usize,
        _new: usize,
        qualified_support: bool,
    ) -> Result<Option<crate::runtime_api::OwnerEntryAction>, String> {
        Ok(
            qualified_support.then_some(crate::runtime_api::OwnerEntryAction::Support(
                if request.uses_source_timing() {
                    &super::support::SOURCE_ENTRY
                } else {
                    &super::support::ENTRY
                },
            )),
        )
    }
    fn leave_actor(
        &self,
        runtime: &mut ActorRuntime,
        _owner: usize,
        _queue: &mut crate::simulation::timer_queue::EventQueue,
        _now: u64,
        _continue_redirect: bool,
    ) -> Result<(), String> {
        super::timing::clear(runtime)
    }
}

impl EnergyPolicy for Kit {
    fn direct_packet_energy(
        &self,
        ability: &str,
        packet: &str,
    ) -> Option<crate::runtime_api::DirectPacketEnergyPolicy> {
        super::riposte::direct_packet_energy(ability, packet)
            .or_else(|| super::support::direct_packet_energy(ability, packet))
            .or_else(|| {
                (ability == "GA_Sagiri_Melee"
                    && matches!(packet, "GE_Player_Sagiri_AirAttack1_Damage"))
                .then_some(crate::runtime_api::DirectPacketEnergyPolicy {
                    trigger: crate::runtime_api::PacketEnergyTrigger::AppliedHpLoss,
                    event_kind: "sakiri_direct_packet_energy_grant",
                })
            })
    }
    fn hit_energy(&self) -> &'static crate::runtime_api::HitEnergy {
        &crate::runtime_api::HitEnergy {
            display_name: "Sakiri",
            abilities: &["GA_Sagiri_Melee", "GA_Sagiri_Skill"],
            source: crate::simulation::GameEnergySource::SakiriHit,
            event_kind: "sakiri_ordinary_hit_energy_grant",
        }
    }
}

impl CharacterKit for Kit {
    fn on_cast(&self, ctx: &mut CastContext<'_>) -> Result<(), String> {
        if super::riposte::on_cast(ctx)? {
            return Ok(());
        }
        ctx.actor.character.sakiri_mut()?.riposte_ready = false;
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
    fn cancel_after_defeat(&self, effect_id: &str) -> bool {
        super::skill::cancel_after_defeat(effect_id)
    }
    fn on_target_defeated(
        &self,
        config: &GameActorConfig,
        actor: &mut ActorRuntime,
        time_us: u64,
    ) -> Result<(), String> {
        super::awakenings::on_team_defeat(config, actor, time_us)
    }
}
