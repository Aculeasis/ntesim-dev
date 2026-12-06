use super::parameters::PARAMETERS;
use crate::HypothesisId;
use crate::runtime_api::CastContext;

#[derive(Clone, Debug, Default)]
pub(crate) struct State {
    pub(crate) normal_stage: usize,
    pub(crate) normal_started_us: Option<u64>,
    pub(crate) gnaw_until_us: u64,
    pub(crate) gnaw_generation: u64,
    pub(crate) gnaw_command: usize,
    pub(crate) pack_until_us: u64,
    last_lock_command: Option<usize>,
}

pub(crate) const CHAIN_HYPOTHESIS_ID: HypothesisId = HypothesisId::SkiaNormalChainV1;

pub(crate) fn normal_continuation(
    actor: &crate::simulation::state::ActorRuntime,
    ability: &str,
) -> Option<(u64, HypothesisId)> {
    let crate::characters::RuntimeState::Skia(state) = &actor.character else {
        return None;
    };
    if ability != "GA_Skia_Melee" {
        return None;
    }
    let start = state.normal_started_us?;
    let offset = [299_696, 665_497, 846_395, 867_857].get(state.normal_stage.checked_sub(1)?)?;
    (start == actor.last_action_start_us)
        .then(|| start.checked_add(*offset))
        .flatten()
        .map(|deadline| (deadline.min(actor.locked_until_us), CHAIN_HYPOTHESIS_ID))
}

pub(crate) const PACKETS_HYPOTHESIS_ID: HypothesisId = HypothesisId::SkiaSkillBurstPacketsV1;
pub(super) const GNAW_PACKET: &str = "GE_Player_Skia_SkillShadowAtk_Damage";
pub(super) const FANG_LOCK: &str = "skia.fang_thrust";
const BURST_IMPACTS_US: [u64; 4] = [2_482_032, 3_232_915, 3_336_980, 3_501_793];

pub(crate) fn public_burst_timing() -> (u64, u64, u64) {
    (4_166_666, 15_000_000, BURST_IMPACTS_US[0])
}

pub(crate) fn on_cast(ctx: &mut CastContext<'_>) -> Result<(), String> {
    if ctx.config.character_id != "character:1008" {
        return Ok(());
    }
    super::entry_state::before_cast(ctx)?;
    let ability_id = ctx.ability_id;

    if ability_id == "GA_Skia_Melee" {
        if ctx
            .packet_metadata
            .map(|packet| packet.damage_effect_id.as_str())
            != super::primary_packet(ability_id)
        {
            return Err(
                "Skia normal chain requires the modeled first packet as its admitted input".into(),
            );
        }
        ctx.record_hypothesis(CHAIN_HYPOTHESIS_ID)?;
        let state = ctx.actor.character.skia_mut()?;
        state.normal_stage = crate::characters::normal::after_gap(
            state.normal_stage,
            state.normal_started_us,
            ctx.time_us,
        );
        let stage = state.normal_stage;
        state.normal_stage = (stage + 1) % 5;
        state.normal_started_us = Some(ctx.time_us);
        let packets: &[&str] = match stage {
            0 => &["GE_Player_Skia_Melee1_Damage"],
            1 => &[
                "GE_Player_Skia_Melee2_Damage",
                "GE_Player_Skia_Melee2_Damage",
                "GE_Player_Skia_Melee4_Damage",
            ],
            2 => &[
                "GE_Player_Skia_Melee5_Damage",
                "GE_Player_Skia_Melee6_Damage",
            ],
            3 => &["GE_Player_Skia_Melee7_Damage"],
            _ => &[
                "GE_Player_Skia_Melee8_Damage",
                "GE_Player_Skia_Melee9_Damage",
            ],
        };
        if stage != 0 {
            ctx.replace_native_primary_packet(packets[0])?;
        }
        for packet in &packets[1..] {
            ctx.schedule_native_child_packet(packet, ctx.target_index, ctx.hit_time_us)?;
        }
    } else {
        let state = ctx.actor.character.skia_mut()?;
        state.normal_stage = 0;
        state.normal_started_us = None;
    }

    let children: &[&str] = match ctx.ability_id {
        "GA_Skia_Skill" => &[
            "GE_Player_Skia_Skill1_Damage",
            "GE_Player_Skia_Skill1_Damage",
            "GE_Player_Skia_Skill1_Damage",
            "GE_Player_Skia_Skill2_Damage",
            "GE_Player_Skia_Skill3_Damage",
        ],
        "GA_Skia_UltraSkill" => &[
            "GE_Player_Skia_UltraSkill2_Damage",
            "GE_Player_Skia_UltraSkill2_Damage",
            "GE_Player_Skia_UltraSkill2_Damage",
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
                "Skia packet train requires the modeled first packet as its admitted primary"
                    .into(),
            );
        }
        ctx.record_hypothesis(PACKETS_HYPOTHESIS_ID)?;
        if ability_id == "GA_Skia_UltraSkill" {
            // The spread slash reaches all living dummies before the three
            // converge bites; those bites retain their primary-only recipient.
            ctx.scope_primary_aoe("GE_Player_Skia_UltraSkill1_Damage")?;
        }
        for (index, child) in children.iter().enumerate() {
            let hit_time = if ability_id == "GA_Skia_UltraSkill" {
                ctx.hit_time_us
                    .checked_add(BURST_IMPACTS_US[index + 1] - BURST_IMPACTS_US[0])
                    .ok_or("Skia Burst impact overflow")?
            } else {
                ctx.hit_time_us
            };
            ctx.schedule_native_child_packet(child, ctx.target_index, hit_time)?;
        }
    }

    // per 1008AwakenEffect.json / DT_SkiaEffectFigure.json Skia_Leve2CritBase = 0.10, Skia_Leve2Duaration = 15.0
    if ability_id == "GA_Skia_Skill" && ctx.config.awakening.has_effect(2) {
        ctx.refresh_buff(
            "skia.a2_crit_rate",
            ntesim_core::buffs::dispatch::BuffRecipient::SelfActor,
            PARAMETERS.a2_duration_us,
            std::collections::BTreeMap::from([("crit_rate_bonus".into(), PARAMETERS.a2_crit_rate)]),
        )?;
    }
    if ability_id == "GA_Skia_UltraSkill" {
        ctx.actor.character.skia_mut()?.pack_until_us = ctx
            .world_time_us
            .checked_add(PARAMETERS.pack_duration_us)
            .ok_or("Skia Fang Thrust bonus expiry overflow")?;
    }

    super::entry_state::on_cast(ctx)
}

pub(crate) fn on_hit(ctx: &mut crate::runtime_api::ActorHitContext<'_>) -> Result<(), String> {
    if ctx.damage_effect_id != "GE_Player_Skia_Skill1_Damage"
        || ctx.applied_hp_loss == 0
        || !ctx.target_alive
    {
        return Ok(());
    }
    let state = ctx.actor.character.skia_mut()?;
    if state
        .last_lock_command
        .is_none_or(|previous| previous < ctx.command_index)
    {
        state.last_lock_command = Some(ctx.command_index);
        let reductions = if ctx.config.awakening.has_resonance_6() {
            std::collections::BTreeMap::from([(
                "ECharacterElementType::CHARACTER_ELEMENT_TYPE_LAKSHANA".into(),
                PARAMETERS.resonance_skill_resistance_reduction,
            )])
        } else {
            Default::default()
        };
        ctx.refresh_status(
            FANG_LOCK,
            if ctx.config.awakening.has_effect(4) {
                PARAMETERS.a4_mark_duration_us
            } else {
                PARAMETERS.mark_duration_us
            },
            reductions,
        )?;
        if crate::simulation::state::target_tagged_status_stacks(
            ctx.buffs,
            ctx.target_index,
            crate::simulation::reactions::REMORA_STATUS_TAG,
            ctx.world_time_us,
        )? > 0
            && passive_unlocked(ctx.config, 2)?
        {
            crate::runtime_api::increment_sequence(ctx.sequence)?;
            ctx.queue
                .push(crate::simulation::events::ScheduledGameEvent {
                    time_us: ctx.time_us,
                    priority: ntesim_core::execution::CausalPriority::ReactionOrBreak,
                    seq: *ctx.sequence,
                    data: crate::simulation::events::GameEventData::Content(
                        crate::callbacks::ContentEvent::SkiaSuppression {
                            actor_index: ctx.actor_index,
                            target_index: ctx.target_index,
                            command_index: ctx.command_index,
                        },
                    ),
                });
        }
    }
    Ok(())
}

pub(crate) fn suppression(
    ctx: &mut crate::runtime_api::CallbackContext<'_>,
    actor_index: usize,
    target_index: usize,
    command_index: usize,
) -> Result<(), String> {
    if ctx.state.actors[actor_index].hp > 0 && ctx.state.targets[target_index].hp_current > 0 {
        crate::simulation::reactions::apply_remora_from_owner(
            ctx,
            actor_index,
            target_index,
            command_index,
        )?;
    }
    Ok(())
}

pub(super) fn passive_unlocked(
    config: &crate::simulation::GameActorConfig,
    breakthrough: u32,
) -> Result<bool, String> {
    Ok(ntesim_data::skill_levels::breakthrough(
        &config.character_id,
        config.character_level,
        config.character_max_level,
    )? >= breakthrough)
}

pub(crate) fn skill_coordinate(
    config: &crate::simulation::GameActorConfig,
    ability: &str,
) -> Result<usize, String> {
    crate::characters::resonance::skill_coordinate(config, ability)
}

pub(crate) fn schedule_shadow_atk(
    queue: &mut crate::simulation::timer_queue::EventQueue,
    sequence: &mut u64,
    request: &crate::simulation::GameScenarioRequest,
    actor_index: usize,
    target_index: usize,
    time_us: u64,
    command_index: usize,
) -> Result<(), String> {
    let packet = shadow_packet(request, actor_index, target_index, command_index)?;
    crate::runtime_api::increment_sequence(sequence)?;
    queue.push(crate::simulation::events::ScheduledGameEvent {
        time_us,
        priority: ntesim_core::execution::CausalPriority::HitDelivery,
        seq: *sequence,
        data: crate::simulation::events::GameEventData::HitDelivery {
            command_index: packet.command_index,
            actor_index: packet.actor_index,
            target_index: packet.target_index,
            ability_id: packet.ability_id,
            damage_effect_id: packet.damage_effect_id,
            atk_rate: packet.atk_rate,
            scaling_stat: packet.scaling_stat,
            metadata: packet.metadata,
        },
    });
    Ok(())
}

fn shadow_packet(
    request: &crate::simulation::GameScenarioRequest,
    actor_index: usize,
    target_index: usize,
    command_index: usize,
) -> Result<crate::simulation::events::HitPacket, String> {
    let config = &request.actors[actor_index];
    let coordinate = skill_coordinate(config, "GA_Skia_Skill")?;
    let (atk_rate, scaling_stat) = crate::simulation::inputs::coefficient(
        request,
        config,
        "GA_Skia_Skill",
        GNAW_PACKET,
        coordinate,
    )?;
    let metadata = crate::simulation::metadata::resolve_requested_action_packet(
        &request.content_id,
        ntesim_data::skill_levels::frozen::tables(),
        &config.character_id,
        "GA_Skia_Skill",
        GNAW_PACKET,
        None,
        &request.model_assumptions,
    )?;
    Ok(crate::simulation::events::HitPacket {
        command_index,
        actor_index,
        target_index,
        ability_id: "GA_Skia_Skill".into(),
        damage_effect_id: GNAW_PACKET.into(),
        atk_rate,
        scaling_stat,
        resource_multiplier: 1,
        metadata: std::sync::Arc::new(metadata),
    })
}
