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
        super::timing::recovery_lock(actor, ability, now)
    }
    fn on_player_input(
        &self,
        _request: &GameScenarioRequest,
        actor: &mut ActorRuntime,
        _input: crate::simulation::PlayerInput,
    ) -> Result<(), String> {
        actor.character.shinku_mut()?.action = None;
        Ok(())
    }
    fn select_source_command(
        &self,
        request: &GameScenarioRequest,
        actor: &ActorRuntime,
        command: &mut crate::simulation::GameActionCommand,
    ) -> Result<(), String> {
        if let crate::simulation::GameActionCommand::InvokeAbility {
            ability_id,
            damage_effect_id,
            energy_cost,
            cooldown_us,
            recovery_us,
            timestamp_us,
            ..
        } = command
            && let Ok(state) = actor.character.shinku()
        {
            let in_rage = state.surging_crimson_until_us > *timestamp_us;
            if ability_id == "GA_Shinku_Melee" {
                *recovery_us = super::timing::Montage::normal(state, *timestamp_us).recovery();
            } else if ability_id == "GA_Shinku_UltraSkill" && !in_rage {
                let is_boss = request.targets.first().is_some_and(|target| target.is_boss);
                *recovery_us = if is_boss {
                    super::parameters::PARAMETERS.burst_boss_recovery_us
                } else {
                    super::parameters::PARAMETERS.burst_default_recovery_us
                };
            } else if in_rage {
                if ability_id == "GA_Shinku_Skill"
                    && state.has_full_fading_reason()
                    && state.scarlet_descent_casts < 5
                    && state.skill_rage_ready_us <= *timestamp_us
                {
                    *damage_effect_id = "GE_Player_Shinku_Skill1_Rage_Damage".into();
                    *cooldown_us = 0;
                    *energy_cost = 0;
                    *recovery_us = super::parameters::PARAMETERS.skill_rage_recovery_us;
                } else if ability_id == "GA_Shinku_UltraSkill"
                    && state.surging_crimson_until_us.saturating_sub(*timestamp_us) <= 4_000_000
                {
                    if state.crimson_judgment_stacks > 0 {
                        *damage_effect_id = "GE_Player_Shinku_UltraSkillPre_Rage_Damage".into();
                        *cooldown_us = 0;
                        *energy_cost = 0;
                        *recovery_us = super::timing::Montage::Judgment {
                            combo: state.crimson_judgment_combo,
                        }
                        .recovery();
                    } else {
                        *damage_effect_id = "GE_Player_Shinku_UltraSkill_Rage_Damage".into();
                        *cooldown_us = 0;
                        *energy_cost = 0;
                        *recovery_us = super::parameters::PARAMETERS.verdict_recovery_us;
                    }
                }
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
        let in_rage = state.surging_crimson_until_us > now;
        if let Some(crate::simulation::GameActionCommand::InvokeAbility {
            damage_effect_id, ..
        }) = request.actions.get(command)
            && super::skill::is_burst_followup(damage_effect_id)
        {
            return None;
        }
        if in_rage {
            if ability == "GA_Shinku_Skill" {
                if state.skill_rage_ready_us > now {
                    return Some(crate::simulation::rejection::AdmissionFailure {
                        reason: crate::simulation::GameAdmissionReason::Cooldown {
                            until_us: state.skill_rage_ready_us,
                        },
                        message: format!(
                            "Shinku Scarlet Descent is on cooldown until {}us",
                            state.skill_rage_ready_us
                        ),
                    });
                }
                if !state.has_full_fading_reason() {
                    return Some(crate::simulation::rejection::AdmissionFailure {
                        reason: crate::simulation::GameAdmissionReason::Other {
                            message: "Shinku Scarlet Descent requires 12 Fading Reason".into(),
                        },
                        message: "Shinku Scarlet Descent requires 12 Fading Reason".into(),
                    });
                }
                if state.scarlet_descent_casts >= 5 {
                    return Some(crate::simulation::rejection::AdmissionFailure {
                        reason: crate::simulation::GameAdmissionReason::Other {
                            message: "Shinku Scarlet Descent maximum 5 casts per stance reached"
                                .into(),
                        },
                        message: "Shinku Scarlet Descent maximum 5 casts per stance reached".into(),
                    });
                }
            } else if ability == "GA_Shinku_UltraSkill" {
                let remaining = state.surging_crimson_until_us.saturating_sub(now);
                if remaining > 4_000_000 {
                    let ready_at = state.surging_crimson_until_us - 4_000_000;
                    return Some(crate::simulation::rejection::AdmissionFailure {
                        reason: crate::simulation::GameAdmissionReason::Cooldown {
                            until_us: ready_at,
                        },
                        message: format!("Shinku Crimson Judgment is locked until {ready_at}us"),
                    });
                }
            }
        }
        None
    }
    fn on_critical_dodge(&self, ctx: &mut CastContext<'_>) -> Result<(), String> {
        super::passive::on_critical_dodge(ctx)
    }
    fn primary_packet(&self, ability: &str) -> Option<&'static str> {
        super::primary_packet(ability)
    }
    fn cooldown_override(&self, actor: &ActorRuntime, ability: &str, effect: &str) -> Option<u64> {
        if ability != "GA_Shinku_UltraSkill" {
            return None;
        }
        if super::skill::is_burst_followup(effect) {
            Some(0)
        } else {
            actor
                .character
                .shinku()
                .ok()
                .map(|state| state.paid_burst_until_us)
        }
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
    fn redirect_overrides_switch(&self) -> bool {
        true
    }
    fn redirect_deadline(
        &self,
        actor: &ActorRuntime,
        _ability: &str,
        _command: usize,
        _held: bool,
    ) -> crate::characters::redirect_swap::Redirect {
        // The previous Skill override is a Move fallback, not an independent switch binding.
        crate::characters::redirect_swap::Redirect::Bound(super::timing::skill_swap_deadline(actor))
    }
}

impl FieldPolicy for Kit {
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
        _continue_redirect: bool,
    ) -> Result<(), String> {
        super::passive::on_field_exit(ctx, actor)
    }
    fn on_defeat(&self, actor: &mut ActorRuntime) {
        if let Ok(state) = actor.character.shinku_mut() {
            state.surging_crimson_until_us = 0;
            state.skill_rage_ready_us = 0;
            state.normal_stage = 0;
            state.normal_started_us = None;
            state.action = None;
            state.scarlet_descent_casts = 0;
            state.crimson_judgment_stacks = 0;
            state.menacing_gaze_active = false;
            state.watch_stacks = 0;
            state.watch_next_tick_us = 0;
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
