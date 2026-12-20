use super::parameters::PARAMETERS;
use crate::runtime_api::CastContext;

#[derive(Clone, Debug, Default)]
pub(crate) struct State {
    pub(crate) normal_stage: usize,
    pub(crate) normal_started_us: Option<u64>,
    pub(super) normal_unbound_input_deadline_us: Option<u64>,
    pub(super) ordinary_dash_started_us: Option<u64>,
    pub(crate) gnaw_until_us: u64,
    pub(crate) gnaw_generation: u64,
    pub(crate) gnaw_command: usize,
    pub(crate) pack_until_us: u64,
}

pub(super) const GNAW_PACKET: &str = "GE_Player_Skia_SkillShadowAtk_Damage";
pub(super) const FANG_LOCK: &str = "skia.fang_thrust";
const BOX_CAP: usize = 10;
const NORMAL_IMPACTS_US: [&[u64]; 5] = [
    &[183_333],
    &[150_000, 400_000, 516_667],
    &[149_453, 683_333],
    &[466_913],
    &[150_000, 561_513],
];
const BURST_IMPACTS_US: [u64; 4] = [2_482_032, 3_232_915, 3_336_980, 3_501_793];

pub(crate) fn public_burst_timing() -> (u64, u64, u64) {
    (4_166_666, 15_000_000, BURST_IMPACTS_US[0])
}

pub(crate) fn on_cast(ctx: &mut CastContext<'_>) -> Result<(), String> {
    if ctx.config.character_id != "character:1008" {
        return Ok(());
    }
    super::entry_state::before_cast(ctx)?;
    let state = ctx.actor.character.skia_mut()?;
    state.ordinary_dash_started_us = None;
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
        let state = ctx.actor.character.skia_mut()?;
        let stage = super::timing::next_normal(state, ctx.time_us);
        state.normal_stage = (stage + 1) % 5;
        state.normal_started_us = Some(ctx.time_us);
        if ctx.request.uses_source_timing() {
            super::timing::set_normal_recovery(ctx.actor, stage, ctx.time_us)?;
        }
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
        let offsets = NORMAL_IMPACTS_US[stage];
        if ctx.request.uses_source_timing() {
            ctx.set_primary_timing(offsets[0], ctx.actor.locked_until_us - ctx.time_us)?;
        }
        ctx.scope_primary_capped_aoe_group(packets[0], BOX_CAP)?;
        for (index, packet) in packets.iter().enumerate().skip(1) {
            let time = if ctx.request.uses_source_timing() {
                ctx.time_us
                    .checked_add(offsets[index])
                    .ok_or("Skia Normal impact overflow")?
            } else {
                ctx.hit_time_us
            };
            ctx.schedule_native_capped_aoe_packet(packet, time, BOX_CAP)?;
        }
    } else {
        let state = ctx.actor.character.skia_mut()?;
        state.normal_stage = 0;
        state.normal_started_us = None;
        state.normal_unbound_input_deadline_us = None;
    }

    super::SUPPORT.scope_explicit_cast(ctx)?;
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
        let offsets = if ability_id == "GA_Skia_UltraSkill" {
            &BURST_IMPACTS_US[..]
        } else {
            let (recovery, _, primary) = super::entry_state::public_skill_timing();
            ctx.set_primary_timing(primary, recovery)?;
            &super::entry_state::SKILL_IMPACTS_US[..]
        };
        let primary = super::primary_packet(ability_id).ok_or("Skia primary packet missing")?;
        ctx.scope_primary_capped_aoe_group(primary, BOX_CAP)?;
        for (child, offset) in children.iter().zip(&offsets[1..]) {
            let hit_time = ctx
                .hit_time_us
                .checked_add(*offset - offsets[0])
                .ok_or("Skia impact overflow")?;
            ctx.schedule_native_capped_aoe_packet(child, hit_time, BOX_CAP)?;
        }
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
    // Skill.3 applies three ShadowBase effects after damage, once per recipient.
    if ctx.damage_effect_id != "GE_Player_Skia_Skill3_Damage"
        || ctx.applied_hp_loss == 0
        || !ctx.target_alive
    {
        return Ok(());
    }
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

pub(super) fn schedule_shadow_atk(
    ctx: &mut crate::runtime_api::CallbackContext<'_>,
    actor: usize,
    command: usize,
) -> Result<(), String> {
    let owner = &ctx.request.actors[actor].character_id;
    let aim = ctx.request.aim_target(command);
    let recipients = std::iter::once(aim)
        .chain((0..ctx.state.targets.len()).filter(|&index| index != aim))
        .filter(|&index| {
            ctx.state.targets[index].hp_current > 0
                && crate::simulation::state::target_has_status(
                    &ctx.state.buffs,
                    actor,
                    owner,
                    index,
                    FANG_LOCK,
                )
        })
        .take(BOX_CAP);
    let mut group = None;
    for target in recipients {
        let mut packet = shadow_packet(ctx.request, actor, target, command)?;
        if group.is_none() {
            group = Some(crate::runtime_api::next_packet_group(
                actor,
                &mut ctx.state.actors[actor],
            )?);
        }
        std::sync::Arc::make_mut(&mut packet.metadata)
            .binding
            .energy_group_id = group.clone();
        crate::runtime_api::increment_sequence(ctx.sequence)?;
        ctx.queue
            .push(crate::simulation::events::ScheduledGameEvent {
                time_us: ctx.state.current_time_us,
                priority: ntesim_core::execution::CausalPriority::HitDelivery,
                seq: *ctx.sequence,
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
    }
    Ok(())
}

fn shadow_packet(
    request: &crate::simulation::GameScenarioRequest,
    actor_index: usize,
    target_index: usize,
    command_index: usize,
) -> Result<crate::simulation::events::HitPacket, String> {
    let config = &request.actors[actor_index];
    let coordinate = crate::characters::resonance::skill_coordinate(config, "GA_Skia_Skill")?;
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

impl crate::characters::OwnerState for State {
    fn reset_chain_effects(&mut self) {
        self.gnaw_until_us = 0;
        self.gnaw_generation = self.gnaw_generation.saturating_add(1);
    }
    fn normal_stage(&self, now: u64) -> Option<usize> {
        Some(super::timing::next_normal(self, now))
    }

    fn advance_skill_marker(
        &mut self,
        skill: crate::characters::redirect_swap::ContinuingSkill<'_>,
    ) {
        skill.advance_marker("GA_Skia_Skill", super::entry_state::SKILL_COOLDOWN_US);
    }

    fn pause_owner_timers(
        &mut self,
        from: u64,
        delta: u64,
        world: bool,
        _object: bool,
    ) -> Result<(), String> {
        use crate::simulation::timer_state::future;

        // The Pack already compares relative World times in damage_bonus.
        if world {
            future(&mut self.gnaw_until_us, from, delta)?;
        }
        Ok(())
    }
}
