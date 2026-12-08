use super::parameters::PARAMETERS;
use crate::HypothesisId;
use crate::runtime_api::{ActorHitContext, CastContext, HitContext};
use crate::simulation::{
    GameActionCommand, GameScenarioRequest, events::GameEventData, state::ActorRuntime,
};
use ntesim_core::kernel::timing::ClockDomain;

#[derive(Clone, Debug, Default)]
pub(crate) struct State {
    pub(crate) breakthrough: u64,
    pub(crate) normal_stage: usize,
    pub(crate) normal_started_us: Option<u64>,
    pub(crate) normal_action: Option<super::normal::Action>,
    last_skill_pause_us: Option<u64>,
    pub(crate) bullets: u8,
    pub(crate) pact_generation: u64,
    pub(crate) pacts: std::collections::BTreeMap<usize, super::pact::Pact>,
}

pub(crate) const CHAIN_HYPOTHESIS_ID: HypothesisId = HypothesisId::JiuyuanNormalChainV1;

pub(crate) const PACKETS_HYPOTHESIS_ID: HypothesisId = HypothesisId::JiuyuanSkillBurstPacketsV1;

pub(crate) const ALL_IN_RANGE_HYPOTHESIS_ID: HypothesisId =
    HypothesisId::JiuyuanAoeAllInRangeDummyV1;
const SKILL_HIT_US: u64 = 166_614;
// Round the opening gate up so its integer coordinate does not permit an early input.
const SKILL_RECOVERY_US: u64 = 1_449_923;
const SKILL_CONNECTED_RECOVERY_US: u64 = 1_654_087;
const SKILL_PROJECTILE_PAUSE_US: u64 = 16_666;
const SKILL_SLAM_PAUSE_US: u64 = 154_166;
const BURST_SWITCH_US: u64 = 5_599_719;
const BURST_FINAL_US: u64 = 5_283_316;
const BURST_GROW_US: u64 = 999_811;
const SKILL_BULLETS_US: u64 = 1_383_303;
const SKILL_CHILD_US: [u64; 5] = [516_593, 649_971, 916_628, 916_628, 1_416_646];
const SKILL_SOURCE_BULLETS_US: u64 = 1_333_305;
const SKILL_SOURCE_CHILD_US: [u64; 5] = [516_593, 633_305, 883_296, 883_296, 1_366_648];
const BURST_CHILD_US: [u64; 11] = [
    3_166_982,
    3_466_575,
    3_708_534,
    4_300_010,
    4_349_895,
    4_400_004,
    4_450_077,
    4_500_118,
    4_550_333,
    4_600_006,
    BURST_FINAL_US,
];

pub(crate) fn public_timing(kind: &str) -> Option<(u64, u64, u64)> {
    match kind {
        "skill" => Some((SKILL_CONNECTED_RECOVERY_US, 16_149_968, SKILL_HIT_US)),
        "burst" => Some((5_600_104, 15_000_000, 2_500_000)),
        _ => None,
    }
}

fn source_skill(request: &GameScenarioRequest) -> bool {
    request.uses_source_timing() && super::pact::accepted(request)
}

pub(crate) fn burst_switch(actor: &ActorRuntime, request: &GameScenarioRequest) -> Option<u64> {
    if !request.uses_source_timing() {
        return None;
    }
    let ClockDomain::Action { context, .. } = actor.action_clock? else {
        return None;
    };
    let command = request
        .actions
        .get(usize::try_from(context.generation).ok()?)?;
    (matches!(command, GameActionCommand::InvokeAbility { ability_id, .. }
        if ability_id == "GA_Kuhara_UltraSkill")
        && command.timestamp_us() == actor.last_action_start_us)
        .then_some(actor.switch_action_locked_until_us)
}

pub(crate) fn contact(ctx: &mut ActorHitContext<'_>) -> Result<(), String> {
    if !source_skill(ctx.request)
        || ctx.applied_hp_loss == 0
        || ctx.actor_index != ctx.active_actor_index
        || !matches!(ctx.actor.action_clock, Some(ClockDomain::Action { context, .. })
            if context.generation == ctx.command_index as u64)
    {
        return Ok(());
    }
    let pause = match ctx.damage_effect_id {
        "GE_Player_Kuhara_Skill2_Damage" => SKILL_PROJECTILE_PAUSE_US,
        "GE_Player_Kuhara_Skill3_Damage" => SKILL_SLAM_PAUSE_US,
        _ => return Ok(()),
    };
    let state = ctx.actor.character.jiuyuan_mut()?;
    if state.last_skill_pause_us == Some(ctx.time_us) {
        return Ok(());
    }
    state.last_skill_pause_us = Some(ctx.time_us);

    // Each connected emission pauses later montage work once. Simultaneous
    // projectiles and recipients have already been emitted at this boundary.
    let owner = ctx.actor_index;
    let command = ctx.command_index;
    let now = ctx.time_us;
    crate::simulation::timer_state::future(&mut ctx.actor.locked_until_us, now, pause)?;
    ctx.queue.update_events_in_place(
        |event| match &event.data {
            GameEventData::HitDelivery {
                actor_index,
                command_index,
                damage_effect_id,
                ..
            } => {
                *actor_index == owner
                    && *command_index == command
                    && matches!(
                        damage_effect_id.as_str(),
                        "GE_Player_Kuhara_Skill2_Damage" | "GE_Player_Kuhara_Skill3_Damage"
                    )
            }
            GameEventData::Content(crate::callbacks::ContentEvent::JiuyuanSkillBullets {
                actor_index,
                command_index,
            }) => *actor_index == owner && *command_index == command,
            _ => false,
        },
        |mut projected, _| {
            crate::simulation::timer_state::future(&mut projected, now, pause)?;
            Ok(Some(projected))
        },
    )
}

fn handle_melee(ctx: &mut CastContext<'_>) -> Result<(), String> {
    let packet_id = ctx
        .packet_metadata
        .map(|packet| packet.damage_effect_id.as_str());
    if packet_id == Some("GE_Player_Kuhara_BranchPower_Damage") {
        let state = ctx.actor.character.jiuyuan_mut()?;
        if state.bullets == 0 {
            return Err("Jiuyuan has no Rose Pact Bullets for a powered shot".into());
        }
        state.normal_stage = 0;
        state.normal_started_us = None;
        let count = state.bullets.min(super::resource::CAPACITY);
        state.bullets = 0;
        if count > 1 {
            for k in 1..count {
                ctx.schedule_native_child_packet(
                    "GE_Player_Kuhara_BranchPower_Damage",
                    ctx.target_index,
                    ctx.hit_time_us + 250_000 * (k as u64),
                )?;
            }
        }
    } else if packet_id == super::primary_packet(ctx.ability_id) {
        let state = ctx.actor.character.jiuyuan_mut()?;
        let stage = crate::characters::normal::after_gap(
            state.normal_stage,
            state.normal_started_us,
            ctx.time_us,
        );
        let entry = !state.normal_started_us.is_some_and(|start| {
            ctx.time_us.saturating_sub(start) <= crate::characters::normal::RESET_GAP_US
        });
        state.normal_stage = (stage + 1) % 5;
        state.normal_started_us = Some(ctx.time_us);
        super::normal::schedule(ctx, stage, entry)?;
    } else {
        let state = ctx.actor.character.jiuyuan_mut()?;
        state.normal_stage = 0;
        state.normal_started_us = None;
    }
    Ok(())
}

fn schedule_packet_train(ctx: &mut CastContext<'_>) -> Result<(), String> {
    let children: &[&str] = match ctx.ability_id {
        "GA_Kuhara_Skill" => &[
            "GE_Player_Kuhara_Skill2_Damage",
            "GE_Player_Kuhara_Skill2_Damage",
            "GE_Player_Kuhara_Skill2_Damage",
            "GE_Player_Kuhara_Skill2_Damage",
            "GE_Player_Kuhara_Skill3_Damage",
        ],
        "GA_Kuhara_UltraSkill" => &[
            "GE_Player_Kuhara_UltraSkill2_Damage",
            "GE_Player_Kuhara_UltraSkill2_Damage",
            "GE_Player_Kuhara_UltraSkill2_Damage",
            "GE_Player_Kuhara_UltraSkill3_Damage",
            "GE_Player_Kuhara_UltraSkill3_Damage",
            "GE_Player_Kuhara_UltraSkill3_Damage",
            "GE_Player_Kuhara_UltraSkill3_Damage",
            "GE_Player_Kuhara_UltraSkill3_Damage",
            "GE_Player_Kuhara_UltraSkill3_Damage",
            "GE_Player_Kuhara_UltraSkill3_Damage",
            "GE_Player_Kuhara_UltraSkill4_Damage",
        ],
        _ => &[],
    };
    if children.is_empty() {
        return Ok(());
    }
    if ctx
        .packet_metadata
        .map(|packet| packet.damage_effect_id.as_str())
        != super::primary_packet(ctx.ability_id)
    {
        return Err(
            "Jiuyuan packet train requires the modeled first packet as its admitted primary".into(),
        );
    }
    ctx.record_hypothesis(PACKETS_HYPOTHESIS_ID)?;
    if ctx.request.targets.len() > 1 {
        ctx.record_hypothesis(ALL_IN_RANGE_HYPOTHESIS_ID)?;
    }
    let primary_target = ctx.target_index;
    let targets: Vec<_> = std::iter::once(primary_target)
        .chain((0..ctx.targets.len()).filter(|&index| index != primary_target))
        .filter(|&index| ctx.targets[index].hp_current > 0)
        .collect();
    let primary_packet = super::primary_packet(ctx.ability_id).ok_or("missing Jiuyuan primary")?;
    let pact_active = super::pact::accepted(ctx.request);
    let offsets: &[u64] = if ctx.ability_id == "GA_Kuhara_UltraSkill" {
        &BURST_CHILD_US
    } else if source_skill(ctx.request) {
        &SKILL_SOURCE_CHILD_US
    } else {
        &SKILL_CHILD_US
    };
    for (ordinal, target_index) in targets.into_iter().enumerate() {
        if target_index != primary_target {
            ctx.schedule_native_child_packet(primary_packet, target_index, ctx.hit_time_us)?;
        }
        for (&packet, &offset) in children.iter().zip(offsets) {
            match packet {
                "GE_Player_Kuhara_Skill3_Damage" if ordinal >= 10 => continue,
                "GE_Player_Kuhara_UltraSkill4_Damage" if ordinal >= 30 => continue,
                _ => {}
            }
            let hit_time_us = if pact_active {
                ctx.time_us
                    .checked_add(offset)
                    .ok_or("Jiuyuan packet time overflow")?
            } else {
                ctx.hit_time_us
            };
            ctx.schedule_native_child_packet(packet, target_index, hit_time_us)?;
        }
    }
    Ok(())
}

pub(crate) fn on_cast(ctx: &mut CastContext<'_>) -> Result<(), String> {
    if ctx.config.character_id != "character:1055" {
        return Ok(());
    }

    super::normal::stop(ctx.actor, ctx.queue, ctx.actor_index)?;
    if ctx.ability_id == "GA_Kuhara_Melee" {
        handle_melee(ctx)?;
    } else {
        let state = ctx.actor.character.jiuyuan_mut()?;
        state.normal_stage = 0;
        state.normal_started_us = None;
    }

    if ctx.ability_id == "GA_Kuhara_Skill" {
        if source_skill(ctx.request) {
            ctx.set_primary_timing(SKILL_HIT_US, SKILL_RECOVERY_US)?;
            ctx.actor.character.jiuyuan_mut()?.last_skill_pause_us = None;
            // The start switch lock has no verified release notify. Preserve
            // the prior switch fallback even when a missed contact shortens recovery.
            ctx.actor.switch_action_locked_until_us = ctx
                .time_us
                .checked_add(SKILL_CONNECTED_RECOVERY_US)
                .ok_or("Jiuyuan Skill switch fallback overflow")?;
        }
        if super::pact::accepted(ctx.request) {
            let bullet_progress = if source_skill(ctx.request) {
                SKILL_SOURCE_BULLETS_US
            } else {
                SKILL_BULLETS_US
            };
            crate::runtime_api::increment_sequence(ctx.sequence)?;
            ctx.queue
                .push(crate::simulation::events::ScheduledGameEvent {
                    time_us: ctx
                        .time_us
                        .checked_add(bullet_progress)
                        .ok_or("Jiuyuan ammunition marker overflow")?,
                    priority: ntesim_core::execution::CausalPriority::ProcCallback,
                    seq: *ctx.sequence,
                    data: crate::simulation::events::GameEventData::Content(
                        crate::callbacks::ContentEvent::JiuyuanSkillBullets {
                            actor_index: ctx.actor_index,
                            command_index: ctx.command_index,
                        },
                    ),
                });
        } else {
            super::resource::add(ctx.actor, 4)?;
        }
    }
    if ctx.ability_id == "GA_Kuhara_UltraSkill" && ctx.request.uses_source_timing() {
        ctx.actor.switch_action_locked_until_us = ctx
            .time_us
            .checked_add(BURST_SWITCH_US)
            .ok_or("Jiuyuan Burst switch gate overflow")?;
    }
    if ctx.ability_id == "GA_Kuhara_UltraSkill" && super::pact::accepted(ctx.request) {
        crate::runtime_api::increment_sequence(ctx.sequence)?;
        ctx.queue
            .push(crate::simulation::events::ScheduledGameEvent {
                time_us: ctx
                    .time_us
                    .checked_add(BURST_GROW_US)
                    .ok_or("Jiuyuan maturation marker overflow")?,
                priority: ntesim_core::execution::CausalPriority::ProcCallback,
                seq: *ctx.sequence,
                data: crate::simulation::events::GameEventData::Content(
                    crate::callbacks::ContentEvent::JiuyuanForceGrow {
                        actor_index: ctx.actor_index,
                        command_index: ctx.command_index,
                    },
                ),
            });
    }

    schedule_packet_train(ctx)?;
    super::pact::on_cast(ctx)
}

pub(crate) fn before_hit(ctx: &mut HitContext<'_>) -> Result<(), String> {
    // When Secrets Take Shape binds the target on its final hit. The shared
    // Melee action also owns earlier stages, aimed/branch/plunge and Pact packets;
    // matching the action alone would incorrectly apply or refresh their Pact.
    let natural = super::pact::accepted(ctx.request);
    let applies_pact = (ctx.ability_id == "GA_Kuhara_Skill"
        || (!natural && ctx.ability_id == "GA_Kuhara_UltraSkill"))
        || (ctx.ability_id == "GA_Kuhara_Melee"
            && ctx.damage_effect_id == "GE_Player_Kuhara_Melee5_Damage");
    if applies_pact
        && (!natural
            || !crate::simulation::state::target_has_status(
                &ctx.buffs,
                ctx.actor_index,
                &ctx.config.character_id,
                ctx.target_index,
                super::pact::STATUS,
            ))
    {
        let reductions = if ctx.config.awakening.has_resonance_6() {
            std::collections::BTreeMap::from([(
                "ECharacterElementType::CHARACTER_ELEMENT_TYPE_NATURE".into(),
                PARAMETERS.resonance_resistance_reduction,
            )])
        } else {
            Default::default()
        };
        let duration = if natural {
            super::pact::NATURAL_DURATION_US + 200_000
        } else {
            PARAMETERS.pact_duration_us
        };
        ctx.refresh_status(super::pact::STATUS, duration, reductions)?;
    }
    Ok(())
}

impl State {
    pub(crate) fn pause_owner_timers(
        &mut self,
        _from: u64,
        delta: u64,
        world: bool,
        _object: bool,
    ) -> Result<(), String> {
        use crate::simulation::timer_state::anchor;

        if world {
            for pact in self.pacts.values_mut() {
                anchor(&mut pact.planted_us, delta)?;
                anchor(&mut pact.matures_us, delta)?;
                anchor(&mut pact.deadline_us, delta)?;
                if let crate::characters::jiuyuan::pact::PactPhase::Closing { closes_at_us } =
                    &mut pact.phase
                {
                    anchor(closes_at_us, delta)?;
                }
            }
        }
        Ok(())
    }

    pub(crate) fn pause_owner_action(
        &mut self,
        _owner: usize,
        start: u64,
        duration: u64,
    ) -> Result<(), String> {
        if let Some(action) = &mut self.normal_action {
            action.pause(start, duration)?;
        }
        Ok(())
    }
}
