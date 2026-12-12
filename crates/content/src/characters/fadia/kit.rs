use crate::registry::traits::{ActionPolicy, CharacterKit, EnergyPolicy, FieldPolicy};
use crate::runtime_api::{ActorHitContext, CastContext, DamageContext, HitModifiers};
use crate::simulation::state::ActorRuntime;
use crate::simulation::{ExactFraction, GameActorConfig, GameScenarioRequest};

pub(crate) struct Kit;

impl ActionPolicy for Kit {
    fn inputs(&self) -> crate::registry::traits::InputBindings {
        crate::registry::traits::InputBindings {
            jump: true,
            stamina: crate::registry::traits::StaminaProfile::DashAndJump(
                "Fadia Dodge/Jump requires an explicit stamina profile",
            ),
            back_dash: true,
            ..Default::default()
        }
    }
    fn recovery_lock_override(
        &self,
        req: &GameScenarioRequest,
        actor: &ActorRuntime,
        input: &str,
        now: u64,
    ) -> Option<u64> {
        super::clock::controls::recovery(req, actor, input, now)
    }
    fn validate_player_input_state(
        &self,
        _req: &GameScenarioRequest,
        actor: &ActorRuntime,
    ) -> Result<(), String> {
        if matches!(&actor.character,crate::characters::RuntimeState::Fadia(s) if s.out_of_combat) {
            return Err("Fadia action requires being in combat".into());
        }
        Ok(())
    }
    fn validate_plunge(
        &self,
        ctx: &crate::runtime_api::PlungeInputContext<'_>,
    ) -> Result<(), String> {
        if ctx.metadata.packet.damage_effect_id != super::secondary::PLUNGE {
            return Err("Fadia plunge requires the native landing packet".into());
        }
        ctx.validate_recovery(294920, "Fadia plunge deadline overflow")
    }
    fn normal_action_override(
        &self,
        actor: &ActorRuntime,
        _now: u64,
    ) -> Option<crate::runtime_api::NormalActionOverride> {
        super::secondary::replacement(actor)
    }
    fn on_critical_dodge(&self, ctx: &mut CastContext<'_>) -> Result<(), String> {
        ctx.actor.character.fadia_mut()?.riposte_ready = true;
        Ok(())
    }
    fn on_player_input(
        &self,
        _req: &GameScenarioRequest,
        actor: &mut ActorRuntime,
        _input: crate::simulation::PlayerInput,
    ) -> Result<(), String> {
        actor.character.fadia_mut()?.riposte_ready = false;
        Ok(())
    }
    fn validate_packet_admission(
        &self,
        config: &GameActorConfig,
        actor: &ActorRuntime,
        ability: &str,
        packet_effect: &str,
        time_us: u64,
    ) -> Result<(), String> {
        super::skill::validate_admission(config, actor, ability, packet_effect, time_us)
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
        Some((super::secondary::PLUNGE, None))
    }
    fn supports_hp_packet(&self, ability_id: &str, effect_id: &str) -> bool {
        (ability_id == "GA_Fadia_Transfer" && effect_id == "GE_Player_Fadia_ZhouYin_Damage")
            || (ability_id == "GA_Fadia_Skill"
                && matches!(
                    effect_id,
                    "GE_Player_Fadia_Skill1_Damage"
                        | "GE_Player_Fadia_Skill2_Damage"
                        | "GE_Player_Fadia_Skill3_Damage"
                        | "GE_Player_Fadia_ZhouYin_Damage"
                ))
            || (matches!(ability_id, "GA_Fadia_Melee" | "GA_Fadia_UltraSkill")
                && matches!(
                    effect_id,
                    "GE_Player_Fadia_UltraSkill1_Damage"
                        | "GE_Player_Fadia_UltraSkill2_Damage"
                        | "GE_Player_Fadia_UltraSkill3_Damage"
                        | "GE_Player_Fadia_UltraSkillMelee1_Damage"
                        | "GE_Player_Fadia_UltraSkillMelee2_Damage"
                        | "GE_Player_Fadia_UltraSkillMelee3_Damage"
                        | "GE_Player_Fadia_UltraSkillMelee4_Damage"
                        | "GE_Player_Fadia_UltraSkillMelee5_Damage"
                        | "GE_Player_Fadia_UltraSkillMelee6_Damage"
                        | "GE_Player_Fadia_UltraSkillMelee7_Damage"
                        | "GE_Player_Fadia_UltraSkillMelee8_Damage"
                ))
    }
}

impl FieldPolicy for Kit {
    fn on_defeat(&self, actor: &mut ActorRuntime) {
        if let crate::characters::RuntimeState::Fadia(s) = &mut actor.character {
            s.riposte_ready = false;
            s.lilith_until_us = None;
            s.high_q = false;
            s.marks.clear();
        }
    }
    fn entry_action(
        &self,
        _req: &GameScenarioRequest,
        state: &crate::simulation::state::GameSimulatorState,
        _old: usize,
        new: usize,
        qualified_support: bool,
    ) -> Result<Option<crate::runtime_api::OwnerEntryAction>, String> {
        if state.actors[new].locked_until_us > state.current_time_us
            || matches!(&state.actors[new].character,crate::characters::RuntimeState::Fadia(s) if s.out_of_combat)
        {
            return Ok(None);
        }
        Ok(
            qualified_support.then_some(crate::runtime_api::OwnerEntryAction::Support(
                &super::secondary::ENTRY,
            )),
        )
    }
    fn on_party_entry(
        &self,
        ctx: &mut crate::runtime_api::CallbackContext<'_>,
        owner: usize,
        _entering: usize,
        trigger: crate::simulation::GameCausalTrigger,
    ) -> Result<(), String> {
        if trigger == crate::simulation::GameCausalTrigger::InitialState {
            super::stats::enter(ctx, owner)?;
        }
        Ok(())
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
        super::clock::interrupt(ctx, owner, event)
    }
    fn leave_actor(
        &self,
        runtime: &mut ActorRuntime,
        _owner: usize,
        queue: &mut crate::simulation::timer_queue::EventQueue,
        _now: u64,
        continue_redirect: bool,
    ) -> Result<(), String> {
        runtime.character.fadia_mut()?.lilith_until_us = None;
        if !continue_redirect {
            super::clock::stop(runtime, queue)?;
        }
        let state = runtime.character.fadia_mut()?;
        state.normal_stage = 0;
        state.normal_started_us = None;
        state.lilith_until_us = None;
        state.high_q = false;
        state.riposte_ready = false;
        Ok(())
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
        super::stats::transition(ctx, actor, event)
    }
}

impl EnergyPolicy for Kit {
    fn direct_packet_energy(
        &self,
        _ability: &str,
        packet: &str,
    ) -> Option<crate::runtime_api::DirectPacketEnergyPolicy> {
        packet.starts_with("GE_Player_Fadia_").then_some(
            crate::runtime_api::DirectPacketEnergyPolicy {
                trigger: crate::runtime_api::PacketEnergyTrigger::AppliedHpLoss,
                event_kind: "fadia_hit_energy",
            },
        )
    }
    fn hit_energy(&self) -> &'static crate::runtime_api::HitEnergy {
        &crate::runtime_api::HitEnergy {
            display_name: "Fadia",
            abilities: &["GA_Fadia_Melee"],
            source: crate::simulation::GameEnergySource::FadiaHit,
            event_kind: "fadia_ordinary_hit_energy_grant",
        }
    }
}

impl CharacterKit for Kit {
    fn crit_rate_bonus(&self, ctx: &DamageContext<'_>) -> Result<ExactFraction, String> {
        super::effects::crit_rate_bonus(ctx)
    }
    fn observes_vitals(&self, _request: &GameScenarioRequest, _config: &GameActorConfig) -> bool {
        true
    }
    fn on_vitals_changed(
        &self,
        ctx: &mut crate::runtime_api::CallbackContext<'_>,
        owner: usize,
        changes: &[crate::simulation::vitals::HpChange],
        trigger: crate::simulation::GameCausalTrigger,
    ) -> Result<(), String> {
        super::effects::changed(ctx, owner, changes, trigger)
    }
    fn damage_bonus(
        &self,
        ctx: &DamageContext<'_>,
        modifiers: HitModifiers,
    ) -> Result<HitModifiers, String> {
        super::effects::damage(ctx, modifiers)
    }
    fn initialize(
        &self,
        _request: &GameScenarioRequest,
        _config: &GameActorConfig,
        actor: &mut ActorRuntime,
    ) -> Result<(), String> {
        {
            actor.character.fadia_mut()?.clock = Some(Box::default());
        }
        Ok(())
    }
    fn on_hit(&self, ctx: &mut ActorHitContext<'_>) -> Result<(), String> {
        super::clock::contact(ctx)?;
        super::effects::connected(ctx)
    }
    fn on_cast(&self, ctx: &mut CastContext<'_>) -> Result<(), String> {
        super::skill::on_cast(ctx)
    }
    fn nova_removed(
        &self,
        ctx: &mut crate::runtime_api::CallbackContext<'_>,
        owner: usize,
        target: usize,
        _generation: u64,
        _command: usize,
        ended: bool,
    ) -> Result<Option<crate::runtime_api::NovaEndEffect>, String> {
        if ended {
            super::stats::nova_end(ctx, owner, target)?;
        }
        Ok(None)
    }
}
