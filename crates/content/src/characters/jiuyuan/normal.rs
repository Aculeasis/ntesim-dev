//! Ordinary attack timing from Kuhara_Melee_Pre and Kuhara_Melee_001..005.
use crate::callbacks::ContentEvent;
use crate::runtime_api::{ActorHitContext, CallbackContext, CastContext};
use crate::simulation::{
    GameActorInterruptReceipt, GameScenarioRequest,
    events::{GameEventData, ScheduledGameEvent},
    state::ActorRuntime,
    timer_queue::EventQueue,
};

pub(crate) const MODEL: crate::HypothesisId = crate::HypothesisId::JiuyuanNormalClockV1;
const MELEE: &str = "GA_Kuhara_Melee";
const HITSTOP_DELAY_US: u64 = 16_666;

struct Stage {
    hits: &'static [(&'static str, u64)],
    next_us: u64,
    skill_us: u64,
    move_us: u64,
    bullet_us: Option<u64>,
}

// Next Normal uses the JumpSection marker plus its frame delay at 60 FPS.
const STAGES: [Stage; 5] = [
    Stage {
        hits: &[("GE_Player_Kuhara_Melee1_Damage", 150_041)],
        next_us: 299_995,
        skill_us: 1_050_162,
        move_us: 550_064,
        bullet_us: None,
    },
    Stage {
        hits: &[
            ("GE_Player_Kuhara_Melee2_Damage", 157_547),
            ("GE_Player_Kuhara_Melee2_1_Damage", 333_333),
        ],
        next_us: 533_335,
        skill_us: 1_150_089,
        move_us: 733_408,
        bullet_us: None,
    },
    Stage {
        hits: &[
            ("GE_Player_Kuhara_Melee3_Damage", 433_314),
            ("GE_Player_Kuhara_Melee3_1_Damage", 499_936),
            ("GE_Player_Kuhara_Melee3_2_Damage", 800_066),
        ],
        next_us: 866_669,
        skill_us: 1_100_474,
        move_us: 1_216_846,
        bullet_us: Some(816_364),
    },
    Stage {
        hits: &[
            ("GE_Player_Kuhara_Melee4_Damage", 107_728),
            ("GE_Player_Kuhara_Melee4_1_Damage", 400_044),
            ("GE_Player_Kuhara_Melee4_2_Damage", 616_560),
            ("GE_Player_Kuhara_Melee4_3_Damage", 733_292),
        ],
        next_us: 899_952,
        skill_us: 1_500_499,
        move_us: 1_216_846,
        bullet_us: None,
    },
    Stage {
        hits: &[("GE_Player_Kuhara_Melee5_Damage", 333_362)],
        next_us: 666_935,
        skill_us: 666_935,
        move_us: 1_216_846,
        bullet_us: Some(349_995),
    },
];

#[derive(Clone, Copy, Debug)]
pub(crate) struct Action {
    command: usize,
    skill_at: u64,
    move_at: u64,
}

pub(crate) fn accepted(request: &GameScenarioRequest) -> bool {
    request
        .model_assumptions
        .get(MODEL.as_str())
        .map(String::as_str)
        == Some(MODEL.description())
}

pub(super) fn schedule(ctx: &mut CastContext<'_>, stage: usize, entry: bool) -> Result<(), String> {
    let profile = &STAGES[stage];
    let source_clock = accepted(ctx.request);
    ctx.record_hypothesis(if source_clock {
        MODEL
    } else {
        super::skill::CHAIN_HYPOTHESIS_ID
    })?;
    let (primary, impact) = profile.hits[0];
    if source_clock {
        ctx.set_primary_timing(
            if stage == 0 && entry { 150_018 } else { impact },
            profile.next_us,
        )?;
        ctx.actor.character.jiuyuan_mut()?.normal_action = Some(Action {
            command: ctx.command_index,
            skill_at: deadline(ctx.time_us, profile.skill_us)?,
            move_at: deadline(ctx.time_us, profile.move_us)?,
        });
    }
    if stage != 0 {
        ctx.replace_native_primary_packet(primary)?;
    }
    for &(effect, progress) in &profile.hits[1..] {
        let time_us = if source_clock {
            deadline(ctx.time_us, progress)?
        } else {
            ctx.hit_time_us
        };
        ctx.schedule_native_child_packet(effect, ctx.target_index, time_us)?;
    }
    if let Some(progress) = profile.bullet_us {
        if source_clock {
            crate::runtime_api::increment_sequence(ctx.sequence)?;
            ctx.queue.push(ScheduledGameEvent {
                time_us: deadline(ctx.time_us, progress)?,
                priority: crate::execution::CausalPriority::ProcCallback,
                seq: *ctx.sequence,
                data: GameEventData::Content(ContentEvent::JiuyuanNormalBullet {
                    actor_index: ctx.actor_index,
                    command_index: ctx.command_index,
                }),
            });
        } else {
            super::resource::add(ctx.actor, 1)?;
        }
    }
    Ok(())
}

fn deadline(start: u64, offset: u64) -> Result<u64, String> {
    start
        .checked_add(offset)
        .ok_or_else(|| "Jiuyuan Normal deadline overflow".into())
}

fn belongs(event: &GameEventData, owner: usize, command: usize) -> bool {
    match event {
        GameEventData::HitDelivery {
            actor_index,
            command_index,
            damage_effect_id,
            ..
        } => {
            *actor_index == owner
                && *command_index == command
                && STAGES.iter().any(|stage| {
                    stage
                        .hits
                        .iter()
                        .any(|(effect, _)| *effect == damage_effect_id)
                })
        }
        GameEventData::Content(ContentEvent::JiuyuanNormalBullet {
            actor_index,
            command_index,
        }) => *actor_index == owner && *command_index == command,
        GameEventData::Content(ContentEvent::JiuyuanPactApply(app)) => {
            app.actor_index == owner && app.command_index == command
        }
        _ => false,
    }
}

pub(crate) fn contact(ctx: &mut ActorHitContext<'_>) -> Result<(), String> {
    let duration = match ctx.damage_effect_id {
        "GE_Player_Kuhara_Melee4_2_Damage" | "GE_Player_Kuhara_Melee4_3_Damage" => 33_333,
        "GE_Player_Kuhara_Melee5_Damage" => 66_666,
        _ => return Ok(()),
    };
    if ctx.applied_hp_loss == 0 {
        return Ok(());
    }
    let Some(action) = &mut ctx.actor.character.jiuyuan_mut()?.normal_action else {
        return Ok(());
    };
    if action.command != ctx.command_index {
        return Ok(());
    }
    // These Normal contacts have disjoint full-stop windows. Only markers
    // after the onset move, including the remaining gates and queued hits.
    let onset = deadline(ctx.time_us, HITSTOP_DELAY_US)?;
    let command = action.command;
    action.pause(onset, duration)?;
    crate::simulation::timer_state::future(&mut ctx.actor.locked_until_us, onset, duration)?;
    let actor_index = ctx.actor_index;
    ctx.queue.update_events_in_place(
        |event| belongs(&event.data, actor_index, command),
        |projected, _| {
            let mut time = projected;
            crate::simulation::timer_state::future(&mut time, onset, duration)?;
            Ok(Some(time))
        },
    )?;
    Ok(())
}

impl Action {
    pub(crate) fn pause(&mut self, from: u64, duration: u64) -> Result<(), String> {
        crate::simulation::timer_state::future(&mut self.skill_at, from, duration)?;
        crate::simulation::timer_state::future(&mut self.move_at, from, duration)
    }
}

pub(crate) fn recovery(actor: &ActorRuntime, input: &str) -> Option<(u64, crate::HypothesisId)> {
    let crate::characters::RuntimeState::Jiuyuan(state) = &actor.character else {
        return None;
    };
    let action = state.normal_action?;
    let deadline = match input {
        "GA_Kuhara_Skill" | "GA_Kuhara_UltraSkill" => action.skill_at,
        "dash" => action.move_at,
        MELEE => actor.locked_until_us,
        _ => return None,
    };
    Some((deadline, MODEL))
}

pub(crate) fn stop(
    actor: &mut ActorRuntime,
    queue: &mut EventQueue,
    owner: usize,
) -> Result<usize, String> {
    let Some(action) = actor.character.jiuyuan_mut()?.normal_action.take() else {
        return Ok(0);
    };
    let mut hits = 0;
    queue.retain(|event| {
        let cancelled = belongs(&event.data, owner, action.command);
        hits += usize::from(cancelled && matches!(event.data, GameEventData::HitDelivery { .. }));
        !cancelled
    });
    Ok(hits)
}

pub(crate) fn interrupt(
    ctx: &mut CallbackContext<'_>,
    owner: usize,
    event_index: usize,
) -> Result<GameActorInterruptReceipt, String> {
    let now = ctx.state.current_time_us;
    let actor = &mut ctx.state.actors[owner];
    let before = actor.locked_until_us;
    let living = actor.hp > 0;
    let active = actor
        .character
        .jiuyuan_mut()?
        .normal_action
        .filter(|action| living && now < before.max(action.skill_at).max(action.move_at));
    let mut hits = 0;
    if active.is_some() {
        hits = stop(actor, ctx.queue, owner)?;
        let state = actor.character.jiuyuan_mut()?;
        state.normal_stage = 0;
        state.normal_started_us = None;
        actor.locked_until_us = now;
    }
    let skill_cd = actor.ability_cooldowns.get("GA_Kuhara_Skill").copied();
    Ok(GameActorInterruptReceipt {
        event_index,
        actor_index: owner,
        time_us: now,
        interrupted_command_index: active.map(|action| action.command),
        cancelled_hit_deliveries: hits,
        recovery_before_us: before,
        recovery_after_us: actor.locked_until_us,
        skill_cooldown_before_us: skill_cd,
        skill_cooldown_after_us: skill_cd,
        field_cancelled: false,
    })
}
