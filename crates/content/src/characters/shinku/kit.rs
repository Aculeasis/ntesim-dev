use crate::registry::traits::{ActionPolicy, CharacterKit, EnergyPolicy, FieldPolicy};
use crate::runtime_api::{
    ActorHitContext, CastContext, DamageContext, DamageSourceContext, HitModifiers,
};
use crate::simulation::state::ActorRuntime;
use crate::simulation::{ExactFraction, GameActorConfig, GameScenarioRequest};

pub(crate) struct Kit;

// Surging Crimson replaces each button even before its gauge or phase is ready.
fn stance_input(
    state: &super::awakenings::State,
    ability: &str,
    now: u64,
) -> Option<(&'static str, u64)> {
    if state.surging_crimson_until_us <= now {
        return None;
    }
    match ability {
        "GA_Shinku_Skill" => Some((
            "GE_Player_Shinku_Skill1_Rage_Damage",
            super::parameters::PARAMETERS.skill_rage_recovery_us,
        )),
        "GA_Shinku_UltraSkill" if state.crimson_judgment_stacks > 0 => Some((
            "GE_Player_Shinku_UltraSkillPre_Rage_Damage",
            super::timing::Montage::Judgment {
                combo: state.crimson_judgment_combo,
            }
            .recovery(),
        )),
        "GA_Shinku_UltraSkill" => Some((
            "GE_Player_Shinku_UltraSkill_Rage_Damage",
            super::parameters::PARAMETERS.verdict_recovery_us,
        )),
        _ => None,
    }
}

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
        super::timing::recovery_lock(actor, ability, now)
    }
    fn on_player_input(
        &self,
        _request: &GameScenarioRequest,
        actor: &mut ActorRuntime,
        _input: crate::simulation::PlayerInput,
    ) -> Result<(), String> {
        let state = actor.character.shinku_mut()?;
        state.action = None;
        Ok(())
    }
    fn select_source_ability(
        &self,
        _request: &GameScenarioRequest,
        actor: &ActorRuntime,
        command: &mut crate::runtime_api::SourceAbility<'_>,
    ) -> Result<(), String> {
        if let Ok(state) = actor.character.shinku() {
            if command.ability_id == "GA_Shinku_Melee" {
                command.recovery_us =
                    super::timing::Montage::normal(state, command.timestamp_us).recovery();
            } else if let Some((effect, recovery)) =
                stance_input(state, command.ability_id, command.timestamp_us)
            {
                command.damage_effect_id = effect;
                command.cooldown_us = 0;
                command.energy_cost = 0;
                command.recovery_us = recovery;
            }
        }
        Ok(())
    }
    fn resource_admission_failure(
        &self,
        request: &GameScenarioRequest,
        command: usize,
        actor: &ActorRuntime,
        ability: &str,
        now: u64,
        _stamina: Option<&crate::simulation::CombatStaminaReport>,
    ) -> Option<crate::simulation::rejection::AdmissionFailure> {
        let state = actor.character.shinku().ok()?;
        // Replayed source commands carry their selected packet. A stale packet
        // must not bypass the live gauge or spend the wrong Burst deadline.
        let message = if request.uses_source_timing()
            && matches!(ability, "GA_Shinku_Skill" | "GA_Shinku_UltraSkill")
            && let Some(crate::simulation::GameActionCommand::InvokeAbility {
                damage_effect_id,
                ..
            }) = request.actions.get(command)
            && Some(damage_effect_id.as_str())
                != stance_input(state, ability, now)
                    .map(|(effect, _)| effect)
                    .or_else(|| super::primary_packet(ability))
        {
            "Shinku input does not match the current stance or Judgment stacks"
        } else if ability != "GA_Shinku_Skill" || state.surging_crimson_until_us <= now {
            return None;
        } else if state.scarlet_descent_casts >= 5 {
            return Some(
                crate::simulation::rejection::AdmissionFailure::rotation_block(
                    crate::simulation::RotationWarningKind::SkillUnavailable,
                    None,
                    "Shinku Scarlet Descent maximum 5 casts per stance reached",
                ),
            );
        } else if !state.has_full_fading_reason() {
            return Some(
                crate::simulation::rejection::AdmissionFailure::rotation_block(
                    crate::simulation::RotationWarningKind::InsufficientResources,
                    None,
                    "Shinku Scarlet Descent requires 12 Fading Reason",
                ),
            );
        } else {
            return None;
        };
        Some(crate::simulation::rejection::AdmissionFailure {
            reason: crate::simulation::GameAdmissionReason::Other {
                message: message.into(),
            },
            message: message.into(),
        })
    }
    fn on_critical_dodge(&self, ctx: &mut CastContext<'_>) -> Result<(), String> {
        super::passive::on_critical_dodge(ctx)
    }
    fn primary_packet(&self, ability: &str) -> Option<&'static str> {
        super::primary_packet(ability)
    }
    fn cooldown_override(&self, actor: &ActorRuntime, ability: &str, effect: &str) -> Option<u64> {
        if ability == "GA_Shinku_UltraSkill" && super::skill::is_burst_followup(effect) {
            return Some(actor.character.shinku().ok()?.followup_unlock_us());
        }
        None
    }
    fn preserves_cooldown(&self, _ability: &str, effect: &str) -> bool {
        super::skill::is_burst_followup(effect)
    }
    fn project_action(
        &self,
        kind: &str,
        _ability: &str,
        timing: &mut crate::runtime_api::ActionTiming,
    ) {
        match kind {
            "attack" => {
                timing.recovery_us = super::parameters::PARAMETERS.normal_recoveries_us[0];
            }
            "skill" => {
                timing.recovery_us = super::parameters::PARAMETERS.skill_recovery_us;
                timing.cooldown_us = super::parameters::PARAMETERS.skill_cooldown_us;
            }
            "burst" => {
                timing.recovery_us = super::parameters::PARAMETERS.burst_default_recovery_us;
                timing.cooldown_us = super::parameters::PARAMETERS.burst_cooldown_us;
            }
            _ => {}
        }
    }
}

impl FieldPolicy for Kit {
    fn interrupt_handler(&self) -> Option<crate::registry::traits::InterruptHandler> {
        Some(super::skill::interrupt)
    }
    fn on_field_entry(
        &self,
        ctx: &mut crate::runtime_api::CallbackContext<'_>,
        owner: usize,
    ) -> Result<(), String> {
        super::passive::on_field_entry(ctx, owner)
    }
    fn single_packet_support(&self) -> Option<&'static crate::runtime_api::SinglePacketSupport> {
        Some(&super::SUPPORT)
    }
    fn on_field_exit(
        &self,
        ctx: &mut crate::runtime_api::CallbackContext<'_>,
        actor: usize,
        continue_redirect: bool,
    ) -> Result<(), String> {
        super::passive::on_field_exit(ctx, actor, continue_redirect)
    }
    fn on_defeat(&self, actor: &mut ActorRuntime) {
        if let Ok(state) = actor.character.shinku_mut() {
            state.surging_crimson_until_us = 0;
            state.normal_stage = 0;
            state.normal_started_us = None;
            state.action = None;
            state.scarlet_descent_casts = 0;
            state.crimson_judgment_stacks = 0;
            state.menacing_gaze_active = false;
            state.watch_stacks = 0;
            state.watch_generation = state.watch_generation.wrapping_add(1);
            if let Some(pool) = &mut state.fading_reason
                && let Ok(max) =
                    ExactFraction::new(super::parameters::PARAMETERS.fading_reason_max.into(), 1)
            {
                let _ = pool.spend_up_to(max);
            }
        }
    }
}

impl EnergyPolicy for Kit {
    fn hit_energy(&self) -> &'static crate::runtime_api::HitEnergy {
        &crate::runtime_api::HitEnergy {
            display_name: "Shinku",
            abilities: &["GA_Shinku_Melee", "GA_Shinku_Skill"],
            source: crate::simulation::GameEnergySource::ShinkuHit,
            event_kind: "shinku_ordinary_hit_energy_grant",
        }
    }
    fn accepts_shared_energy(&self) -> bool {
        false
    }
    fn charge_grant(
        &self,
        _ctx: &mut crate::runtime_api::CallbackContext<'_>,
        _recipient: usize,
        _source: usize,
        _raw: u64,
        _bud_id: u64,
    ) -> Result<Option<bool>, String> {
        Ok(Some(false))
    }
}

impl CharacterKit for Kit {
    fn on_revive(
        &self,
        ctx: &mut crate::runtime_api::CallbackContext<'_>,
        owner: usize,
    ) -> Result<(), String> {
        // Non-A3 starts its clock through the ordinary field entry.
        if ctx.request.actors[owner].awakening.has_effect(3) {
            super::passive::initialize_combat(ctx, owner)?;
        }
        Ok(())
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
    fn defense_ignore(&self, ctx: &DamageSourceContext<'_>) -> Result<ExactFraction, String> {
        super::awakenings::defense_ignore(ctx)
    }
    fn cast_buff_duration(&self, _config: &GameActorConfig, ability: &str) -> Option<u64> {
        super::buff_duration(ability)
    }
    fn on_hit(&self, ctx: &mut ActorHitContext<'_>) -> Result<(), String> {
        super::skill::on_hit(ctx)
    }
    fn packet_cycle_multiplier(&self, effect: &str, resource_multiplier: u32) -> u64 {
        // Watch adds the captured stacks to base Cycle through SumCosmosEfficiency.
        u64::from(resource_multiplier) + u64::from(effect == "GE_Player_Shinku_Watch_Damage")
    }
    fn break_efficiency_bonus(
        &self,
        _config: &GameActorConfig,
        _actor: &ActorRuntime,
        _command_index: usize,
        _ability: &str,
        effect: &str,
    ) -> Result<ExactFraction, String> {
        // Watch's UnbalAccrueEfficiencyAdd is fixed at +1 regardless of stack count.
        ExactFraction::new(u128::from(effect == "GE_Player_Shinku_Watch_Damage"), 1)
    }
    fn initialize_combat(
        &self,
        ctx: &mut crate::runtime_api::CallbackContext<'_>,
        owner: usize,
    ) -> Result<(), String> {
        super::passive::initialize_combat(ctx, owner)
    }
    fn initialize(
        &self,
        _request: &GameScenarioRequest,
        config: &GameActorConfig,
        actor: &mut ActorRuntime,
    ) -> Result<(), String> {
        super::initialize(config, actor)
    }
    fn menacing_gaze(&self) -> Option<crate::runtime_api::GazeSetter> {
        Some(super::passive::set_menacing_gaze)
    }
}
