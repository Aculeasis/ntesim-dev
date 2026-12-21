use crate::runtime_api::CastContext;
use crate::simulation::timer_queue::CastId;

#[derive(Clone, Debug, Default)]
pub(crate) struct State {
    pub(crate) normal_stage: usize,
    pub(crate) normal_started_us: Option<u64>,
    pub(crate) evolve_melee_stage: usize,
    pub(crate) evolve_melee_started_us: Option<u64>,
    pub(crate) skill_permission_until_us: Option<u64>,
    pub(crate) finisher_extra_group: Option<String>,
    pub(crate) nova: std::collections::BTreeMap<(usize, u64), super::nova::Accumulator>,
    pub(crate) malice: Option<ntesim_core::kernel::state::ExactPool>,
    pub(crate) malice_packets: std::collections::BTreeSet<String>,
    pub(crate) malice_skill_casts: std::collections::BTreeSet<CastId>,
    pub(crate) malice_extras: std::collections::BTreeMap<String, super::malice::PendingExtra>,
    pub(crate) bird: super::bird::Controller,
    pub(crate) clock: super::clock::State,
    pub(crate) riposte_ready: bool,
    pub(crate) qte_switch_until_us: u64,
    pub(crate) qte_malice_commands: std::collections::BTreeSet<CastId>,
    pub(crate) form: Option<super::form::Form>,
    pub(crate) form_generation: u64,
    pub(crate) out_of_combat: bool,
    pub(crate) combat_generation: u64,
}

pub(crate) fn validate_ability(
    _request: &crate::simulation::GameScenarioRequest,
    actor: &crate::simulation::state::ActorRuntime,
    ability: &str,
) -> Result<(), String> {
    let in_form = super::form::active(actor);
    let is_evolved = matches!(
        ability,
        "GA_BlackBird_Evolve_Melee"
            | "GA_BlackBird_Evolve_Skill"
            | "GA_BlackBird_Evolve_UltraSkill"
            | "GA_BlackBird_Evolve_QTE"
    );
    if in_form {
        if !is_evolved {
            return Err(
                "ordinary abilities cannot be cast while Blackbird transformation form is active"
                    .into(),
            );
        }
    } else if is_evolved {
        return Err("Blackbird evolved abilities require active transformation form".into());
    }
    Ok(())
}

pub(crate) fn permission_admission_failure(
    actor: &crate::simulation::state::ActorRuntime,
    ability: &str,
    now: u64,
) -> Option<crate::simulation::rejection::AdmissionFailure> {
    let crate::characters::RuntimeState::Blackbird(state) = &actor.character else {
        return None;
    };
    if ability != "GA_BlackBird_Evolve_Skill" {
        return None;
    }
    let message = match state.skill_permission_until_us {
        Some(until) if now < until => return None,
        Some(_) => "Blackbird Evolve Skill permission has expired",
        None => "Blackbird Evolve Skill requires active skill permission",
    }
    .to_string();
    Some(crate::simulation::rejection::AdmissionFailure {
        reason: crate::simulation::GameAdmissionReason::RotationBlock {
            category: crate::simulation::RotationWarningKind::SkillUnavailable,
            until_us: None,
            message: message.clone(),
        },
        message,
    })
}

fn cast_normal_melee(ctx: &mut CastContext<'_>) -> Result<(), String> {
    if ctx
        .packet_metadata
        .map(|packet| packet.damage_effect_id.as_str())
        != super::primary_packet(ctx.ability_id)
    {
        return Err(
            "Blackbird normal chain requires the modeled first packet as its admitted input".into(),
        );
    }
    let source_stage = crate::characters::normal::source_stage(ctx);
    let state = ctx.actor.character.blackbird_mut()?;
    let stage = source_stage.unwrap_or_else(|| {
        crate::characters::normal::after_gap(
            state.normal_stage,
            state.normal_started_us,
            ctx.time_us,
        )
    });
    state.normal_stage = (stage + 1) % 5;
    state.normal_started_us = Some(ctx.time_us);
    let packet = [
        "GE_Player_BlackBird_Melee1_Damage",
        "GE_Player_BlackBird_Melee2_Damage",
        "GE_Player_BlackBird_Melee3_Damage",
        "GE_Player_BlackBird_Melee4_Damage",
        "GE_Player_BlackBird_Melee5_Damage",
    ][stage];
    if stage != 0 {
        ctx.replace_native_primary_packet(packet)?;
    }
    ctx.scope_primary_aoe(packet)?;
    for _ in 1..[1, 2, 4, 5, 5][stage] {
        ctx.schedule_native_aoe_packet(packet, ctx.hit_time_us)?;
    }
    Ok(())
}

fn cast_evolve_melee(ctx: &mut CastContext<'_>) -> Result<(), String> {
    if !super::form::active(ctx.actor) {
        return Err("Blackbird Evolve Melee requires active transformation form".into());
    }
    if ctx
        .packet_metadata
        .map(|packet| packet.damage_effect_id.as_str())
        != super::primary_packet(ctx.ability_id)
    {
        return Err(
            "Blackbird evolved normal chain requires the modeled first packet as its admitted input".into(),
        );
    }
    let source_stage = crate::characters::normal::source_stage(ctx);
    let state = ctx.actor.character.blackbird_mut()?;
    let stage = source_stage.unwrap_or_else(|| {
        crate::characters::normal::after_gap(
            state.evolve_melee_stage,
            state.evolve_melee_started_us,
            ctx.time_us,
        )
    });
    state.evolve_melee_stage = (stage + 1) % 5;
    state.evolve_melee_started_us = Some(ctx.time_us);
    let packet = [
        "GE_Player_BlackBird_Evolve_Melee1_Damage",
        "GE_Player_BlackBird_Evolve_Melee2_Damage",
        "GE_Player_BlackBird_Evolve_Melee3_Damage",
        "GE_Player_BlackBird_Evolve_Melee4_Damage",
        "GE_Player_BlackBird_Evolve_Melee5_Damage",
    ][stage];
    if stage != 0 {
        ctx.replace_native_primary_packet(packet)?;
    }
    ctx.scope_primary_aoe(packet)?;
    for _ in 1..[2, 5, 6, 1, 6][stage] {
        ctx.schedule_native_aoe_packet(packet, ctx.hit_time_us)?;
    }
    if stage == 4 {
        let progress_us = 351_288;
        let perm_time_us = ctx.time_us + progress_us;
        crate::runtime_api::increment_sequence(ctx.sequence)?;
        ctx.queue
            .push(crate::simulation::events::ScheduledGameEvent {
                time_us: perm_time_us,
                priority: ntesim_core::execution::CausalPriority::ProcCallback,
                seq: *ctx.sequence,
                data: crate::simulation::events::GameEventData::Content(
                    crate::callbacks::ContentEvent::Blackbird(
                        super::events::Event::SkillPermission {
                            actor_index: ctx.actor_index,
                            command_index: ctx.command_index,
                            progress_us,
                        },
                    ),
                ),
            });
    }
    Ok(())
}

fn cast_children(ctx: &mut CastContext<'_>) -> Result<(), String> {
    let children: &[&str] = match ctx.ability_id {
        "GA_BlackBird_Skill" => &[
            "GE_Player_BlackBird_Skill_Damage",
            "GE_Player_BlackBird_Skill_Damage",
            "GE_Player_BlackBird_Skill_Damage",
        ],
        "GA_BlackBird_UltraSkill" => &[
            "GE_Player_BlackBird_UltraSkill_Damage",
            "GE_Player_BlackBird_UltraSkill_Damage",
            "GE_Player_BlackBird_UltraSkill_Damage",
            "GE_Player_BlackBird_UltraSkill_Damage",
            "GE_Player_BlackBird_UltraSkill_Damage",
            "GE_Player_BlackBird_UltraSkill_Damage",
            "GE_Player_BlackBird_UltraSkill_Damage",
            "GE_Player_BlackBird_UltraSkill_Damage",
        ],
        "GA_BlackBird_Evolve_Skill" => &[
            "GE_Player_BlackBird_Evolve_Skill_Damage",
            "GE_Player_BlackBird_Evolve_Skill_Damage",
            "GE_Player_BlackBird_Evolve_Skill_Damage",
        ],
        "GA_BlackBird_Evolve_UltraSkill" => &[
            "GE_Player_BlackBird_Evolve_UltraSkill_Damage",
            "GE_Player_BlackBird_Evolve_UltraSkill_Damage",
            "GE_Player_BlackBird_Evolve_UltraSkill_Damage",
            "GE_Player_BlackBird_Evolve_UltraSkill_Damage",
            "GE_Player_BlackBird_Evolve_UltraSkill_Damage",
            "GE_Player_BlackBird_Evolve_UltraSkill_Damage",
        ],
        _ => &[],
    };
    if !children.is_empty() {
        if ctx
            .packet_metadata
            .map(|packet| packet.damage_effect_id.as_str())
            != super::primary_packet(ctx.ability_id)
        {
            return Err(
                "Blackbird packet train requires the modeled first packet as its admitted primary"
                    .into(),
            );
        }
        let packet = super::primary_packet(ctx.ability_id).ok_or("Blackbird primary missing")?;
        let primary_group = ctx.scope_primary_aoe_group(packet)?;
        if ctx.ability_id == "GA_BlackBird_Evolve_UltraSkill" {
            // UltraSkill.1 owns the extra. The six UltraSkill.2 hits reuse its main effect ID.
            ctx.actor.character.blackbird_mut()?.finisher_extra_group =
                ctx.config.awakening.has_effect(1).then_some(primary_group);
        }
        for child in children {
            ctx.schedule_native_aoe_packet(child, ctx.hit_time_us)?;
        }
    }
    Ok(())
}

fn cast_evolve_skill(ctx: &mut CastContext<'_>) -> Result<(), String> {
    // Form and permission are checked at player admission. Playback leaves
    // any permission earned since the recording for the next real input.
    if !ctx.is_playback() {
        ctx.actor
            .character
            .blackbird_mut()?
            .skill_permission_until_us = None;
        ctx.actor.ability_cooldowns.insert(
            ctx.ability_id.into(),
            ctx.time_us
                .checked_add(1_000_000)
                .ok_or("cooldown overflow")?,
        );
    }
    if ctx.config.awakening.has_effect(2) {
        crate::runtime_api::increment_sequence(ctx.sequence)?;
        ctx.queue
            .push(crate::simulation::events::ScheduledGameEvent {
                time_us: ctx.time_us,
                priority: ntesim_core::execution::CausalPriority::ResourceCost,
                seq: *ctx.sequence,
                data: crate::simulation::events::GameEventData::Content(
                    crate::callbacks::ContentEvent::Blackbird(super::events::Event::SkillHeal {
                        actor_index: ctx.actor_index,
                        command_index: ctx.command_index,
                    }),
                ),
            });
    }
    Ok(())
}

fn cast_evolve_ultra(ctx: &mut CastContext<'_>) -> Result<(), String> {
    if !super::form::active(ctx.actor) {
        return Err("Blackbird Evolve UltraSkill requires active transformation form".into());
    }
    super::form::end_cast(ctx)?;
    ctx.actor
        .character
        .blackbird_mut()?
        .skill_permission_until_us = None;
    Ok(())
}

pub(crate) fn on_cast(ctx: &mut CastContext<'_>) -> Result<(), String> {
    if ctx.config.character_id != "character:1042" {
        return Ok(());
    }
    let ability_id = ctx.ability_id;
    super::support::on_cast(ctx)?;
    if super::branches::on_cast(ctx)? {
        return super::clock::on_cast(ctx);
    }
    if super::secondary::on_cast(ctx)? {
        return super::clock::on_cast(ctx);
    }
    ctx.actor.character.blackbird_mut()?.riposte_ready = false;

    if ability_id == "GA_BlackBird_Melee" {
        cast_normal_melee(ctx)?;
    } else if ability_id == "GA_BlackBird_Evolve_Melee" {
        cast_evolve_melee(ctx)?;
    } else {
        let state = ctx.actor.character.blackbird_mut()?;
        state.normal_stage = 0;
        state.normal_started_us = None;
        state.evolve_melee_stage = 0;
        state.evolve_melee_started_us = None;
    }

    cast_children(ctx)?;

    if ability_id == "GA_BlackBird_Skill" {
        super::bird::on_skill(ctx)?;
        super::malice::on_skill(ctx)?;
        ctx.actor.cycle_ledger.fill(&mut ctx.actor.cycle)?;
    } else if ability_id == "GA_BlackBird_Evolve_Skill" {
        cast_evolve_skill(ctx)?;
    } else if ability_id == "GA_BlackBird_Evolve_UltraSkill" {
        cast_evolve_ultra(ctx)?;
    }

    super::form::on_cast(ctx)?;
    super::clock::on_cast(ctx)
}

pub(crate) fn on_hit(ctx: &mut crate::runtime_api::ActorHitContext<'_>) -> Result<(), String> {
    super::clock::on_hit(ctx)?;
    super::bird::on_hit(ctx)?;
    super::malice::on_hit(ctx)?;
    if ctx.config.awakening.has_effect(5) && ctx.applied_hp_loss > 0 {
        // Source: DT_BlackBirdEffectFigure.json Buff_BlackBird042_Level5_CutDef_DamageResistPsycheBase = -0.08.
        let reductions = ["PSYCHE", "LAKSHANA", "CHAOS"]
            .into_iter()
            .map(|element| {
                Ok((
                    format!("ECharacterElementType::CHARACTER_ELEMENT_TYPE_{element}"),
                    super::parameters::PARAMETERS.a5_resistance_reduction,
                ))
            })
            .collect::<Result<_, String>>()?;
        ctx.refresh_status(
            "blackbird.revenant",
            super::parameters::PARAMETERS.a5_resistance_duration_us,
            reductions,
        )?;
    }
    Ok(())
}

impl crate::characters::OwnerState for Box<State> {
    fn normal_stage(&self, now: u64) -> Option<usize> {
        let evolved = self.form.is_some();
        if super::clock::riposte_normal(&self.clock, evolved).is_some_and(|w| w.contains(&now)) {
            return Some(if evolved { 2 } else { 1 });
        }
        if evolved {
            Some(crate::characters::normal::after_gap(
                self.evolve_melee_stage,
                self.evolve_melee_started_us,
                now,
            ))
        } else {
            None
        }
    }
    fn fractional_resources(
        &self,
        _now_us: u64,
    ) -> Result<crate::characters::FractionalSummaries, String> {
        super::malice::summary(self).map(crate::characters::state::exact_summaries)
    }

    fn pause_owner_timers(
        &mut self,
        from: u64,
        delta: u64,
        world: bool,
        _object: bool,
    ) -> Result<(), String> {
        use crate::simulation::timer_state::future;

        if world {
            if let Some(form) = &mut self.form {
                form.pause_world(delta)?;
            }
            self.bird.pause_world(from, delta)?;
            // Each B2 accumulator closes with its shared Nova generation.
            for entry in self.nova.values_mut() {
                future(&mut entry.until_us, from, delta)?;
            }
            if let Some(deadline) = &mut self.skill_permission_until_us {
                future(deadline, from, delta)?;
            }
        }
        Ok(())
    }

    fn pause_owner_action(
        &mut self,
        owner: usize,
        start: u64,
        duration: u64,
    ) -> Result<(), String> {
        use crate::simulation::timer_state::future;

        future(&mut self.qte_switch_until_us, start, duration)?;
        self.clock.global_freeze(owner, start, duration)?;
        Ok(())
    }
}
