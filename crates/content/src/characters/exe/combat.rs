use super::{
    events::{EchoSource, Event},
    timing::{self, Kind, Window},
    *,
};
use crate::runtime_api::{
    ActorHitContext, CallbackContext, CastContext, NormalActionOverride, OwnedAction,
};
use crate::simulation::{GameHoldInput, metadata::InputActionRole};

const MELEE2: &str = "GE_Player_Exe_Melee2_Damage";
const MELEE3: &str = "GE_Player_Exe_Melee3_Damage";
const MELEE4: &str = "GE_Player_Exe_Melee4_Damage";
const MELEE4_1: &str = "GE_Player_Exe_Melee4_1_Damage";
const MELEE4_2: &str = "GE_Player_Exe_Melee4_2_Damage";
const MELEE5: &str = "GE_Player_Exe_Melee5_Damage";

type Contact = (&'static str, u64);

const NORMAL_HITS: [&[Contact]; 5] = [
    &[(NORMAL, 216_613)],
    &[(MELEE2, 116_545), (MELEE2, 383_324)],
    &[(MELEE3, 416_884), (MELEE3, 466_360), (MELEE3, 516_811)],
    &[
        (MELEE4, 266_084),
        (MELEE4, 316_583),
        (MELEE4_1, 699_911),
        (MELEE4_1, 749_996),
        (MELEE4_2, 1_049_934),
        (MELEE4_2, 1_099_953),
        (MELEE4_2, 1_150_066),
    ],
    &[
        (MELEE5, 216_758),
        (MELEE5, 266_749),
        (MELEE5, 316_826),
        (MELEE5, 366_754),
        (MELEE5, 416_890),
        (MELEE5, 466_737),
    ],
];

// Each pair gives a spawn marker and whether it requires Shader Compile.
type Spawn = (u64, bool);
const NORMAL_SPAWNS: [&[Spawn]; 5] = [
    &[(249_811, true)],
    &[(349_771, true)],
    &[(283_229, true), (483_527, true)],
    &[(66_430, true), (649_616, true)],
    &[(99_790, false), (516_437, true)],
];
const SKILL_SPAWNS: &[Spawn] = &[
    (100_224, false),
    (250_050, true),
    (400_275, false),
    (550_062, true),
    (700_030, false),
    (850_086, true),
    (999_944, false),
    (1_150_018, true),
    (1_299_847, false),
    (1_450_253, true),
];
const BURST_SPAWNS: &[Spawn] = &[
    (2_300_124, false),
    (2_549_830, false),
    (2_800_098, false),
    (3_050_092, false),
    (3_300_219, false),
    (3_550_113, false),
    (3_800_254, false),
    (4_050_057, false),
    (4_300_153, false),
    (4_550_379, false),
];
const QTE_SPAWNS: &[Spawn] = &[(499_715, false), (700_439, true), (800_234, true)];
const RIPOSTE_SPAWNS: &[Spawn] = &[(16_758, true), (217_244, false), (417_004, true)];
const RIPOSTE_SPAWN_TIME: u64 = 166_667;
const RIPOSTE_FIRST_HIT: u64 = 100_000;
const RIPOSTE_HIT_INTERVAL: u64 = 100_000;
const SKILL_HITS: &[Contact] = &[
    (REDIRECT, 250_138),
    (REDIRECT, 300_110),
    (REDIRECT, 350_211),
    (REDIRECT_END, 833_412),
    (REDIRECT_END, 883_513),
    (REDIRECT_END, 933_521),
];
const BURST_SPAWN_TIME: u64 = 3_000_402;
const BURST_TRAINS: &[(Contact, u64, u64)] = &[
    ((ULTIMATE, 150_000), 100_000, 3),
    ((ULTIMATE, 500_000), 100_000, 3),
    ((ULTIMATE, 900_000), 150_000, 4),
    ((ULTIMATE, 1_800_000), 100_000, 3),
    ((ULTIMATE_END, 2_600_000), 100_000, 6),
];

pub(crate) fn validate_inputs(
    request: &crate::simulation::GameScenarioRequest,
) -> Result<(), String> {
    use crate::simulation::GameActionCommand;

    if !request.actors.iter().any(|actor| actor.character_id == ID) {
        return Ok(());
    }
    for action in &request.actions {
        let GameActionCommand::InvokeAbility {
            actor_index,
            damage_effect_id,
            ..
        } = action
        else {
            continue;
        };
        if request.actors[*actor_index].character_id != ID {
            continue;
        }
        match damage_effect_id.as_str() {
            BRANCH => {
                return Err("Exe Network Penetration requires a held Basic Attack input".into());
            }
            RIPOSTE => {
                return Err(
                    "Exe Zero-Latency Response requires a Basic Attack after Critical Dodge".into(),
                );
            }
            _ => {}
        }
    }
    Ok(())
}

pub(crate) fn validate_hold(
    ctx: &crate::runtime_api::HeldAbilityContext<'_>,
) -> Result<(), String> {
    let crate::runtime_api::HeldAbilityContext {
        request,
        command: index,
        ability_id,
        damage_effect_id,
        ..
    } = *ctx;
    if ability_id != MELEE
        || damage_effect_id != NORMAL
        || request.plunge_inputs.contains_key(&index)
    {
        return Err("Exe hold requires a grounded Basic Attack input".into());
    }
    Ok(())
}

pub(crate) fn held(
    actor: &ActorRuntime,
    input: GameHoldInput,
    now: u64,
) -> Result<Option<NormalActionOverride>, String> {
    let active = actor
        .character
        .exe()?
        .action
        .ok_or("Exe hold requires a live Normal section")?;
    let Kind::Normal(stage) = active.kind else {
        return Err("Exe hold requires a live Normal section".into());
    };
    let (begin, end) = timing::HOLD_WINDOWS[stage];
    let progress = now.saturating_sub(active.start);
    if input.duration_us < 50_000
        || input.moving
        || input.reserved_stocks.is_some()
        || progress <= begin
        || progress >= end
    {
        return Err(
            "Exe hold requires at least 0.05 seconds and the matching open Normal hold window"
                .into(),
        );
    }
    Ok(Some(NormalActionOverride {
        packet: BRANCH,
        role: Some(InputActionRole::Normal),
        model: MODEL,
        timing: Some((timing::BRANCH_GATES.recovery, 566_439)),
    }))
}

pub(crate) fn riposte(actor: &ActorRuntime) -> Option<NormalActionOverride> {
    actor
        .character
        .exe()
        .ok()?
        .riposte_ready
        .then_some(NormalActionOverride {
            packet: RIPOSTE,
            role: Some(InputActionRole::CriticalRiposte),
            model: MODEL,
            timing: Some((
                timing::RIPOSTE_GATES.recovery,
                RIPOSTE_SPAWN_TIME + RIPOSTE_FIRST_HIT,
            )),
        })
}

pub(crate) fn on_cast(ctx: &mut CastContext<'_>) -> Result<(), String> {
    ctx.record_hypothesis(MODEL)?;
    let packet = ctx
        .packet_metadata
        .map_or("", |packet| packet.damage_effect_id.as_str());
    let state = ctx.actor.character.exe_mut()?;
    if let Some(old) = state.action {
        timing::cancel(ctx.actor_index, old, ctx.queue, ctx.time_us);
    }
    let kind = match ctx.ability_id {
        MELEE => timing::basic_kind(
            packet,
            crate::characters::normal::after_gap(
                state.normal_stage,
                state.normal_started_us,
                ctx.time_us,
            ) % 5,
        ),
        SKILL => Kind::Skill,
        BURST => Kind::Burst,
        SUPPORT_ABILITY => Kind::Support,
        _ => return Ok(()),
    };
    if let Kind::Normal(stage) = kind {
        state.normal_stage = (stage + 1) % 5;
        state.normal_started_us = Some(ctx.time_us.saturating_add(kind.gates().recovery));
    } else {
        state.normal_stage = 0;
        state.normal_started_us = None;
    }
    state.riposte_ready = false;
    let landing = if kind == Kind::Plunge {
        ctx.request
            .plunge_inputs
            .get(&ctx.command_index)
            .ok_or("Exe plunge requires an authored landing")?
            .landing_delay_us
    } else {
        0
    };
    let start = ctx
        .time_us
        .checked_add(landing)
        .ok_or("Exe action start overflow")?;
    state.action = Some(Window {
        kind,
        command: ctx.command_index,
        start,
    });
    state.spawned_this_action = 0;
    state.armor_pressure = None;
    let recovery = landing + kind.gates().recovery;
    let mut spawns = &[][..];
    match kind {
        Kind::Normal(stage) => {
            schedule(ctx, NORMAL_HITS[stage], recovery)?;
            spawns = NORMAL_SPAWNS[stage];
        }
        Kind::Branch => {
            let source = crate::runtime_api::OwnedAction::capture(ctx)?;
            ctx.cancel_primary_delivery()?;
            ctx.actor.locked_until_us = ctx
                .time_us
                .checked_add(recovery)
                .ok_or("Exe branch recovery overflow")?;
            events::schedule(
                ctx,
                515_942,
                Event::Branch {
                    owner: ctx.actor_index,
                    target: ctx.target_index,
                    source,
                },
            )?;
        }
        Kind::Plunge => {
            ctx.replace_native_primary_packet(PLUNGE)?;
            ctx.set_primary_timing(landing + 133_270, recovery)?;
            let height = ctx.request.plunge_inputs[&ctx.command_index].height_bonus;
            ctx.scale_primary_coefficient(
                PLUNGE,
                ExactFraction::new(1, 1)?.add(ExactFraction::from_ratio(height)?)?,
            )?;
            ctx.scope_primary_aoe_group(PLUNGE)?;
            if ctx.actor.character.exe()?.shader_active(ctx.world_time_us) {
                schedule_echo_spawn(ctx, landing, true, kind)?;
            }
        }
        Kind::Riposte => {
            let source = OwnedAction::capture(ctx)?;
            ctx.set_primary_timing(RIPOSTE_SPAWN_TIME + RIPOSTE_FIRST_HIT, recovery)?;
            ctx.cancel_primary_delivery()?;
            events::schedule(
                ctx,
                RIPOSTE_SPAWN_TIME,
                Event::RiposteCommit {
                    owner: ctx.actor_index,
                    source,
                },
            )?;
            spawns = RIPOSTE_SPAWNS;
        }
        Kind::Skill => {
            schedule(ctx, SKILL_HITS, recovery)?;
            ctx.actor.ability_cooldowns.remove(SKILL);
            events::schedule(
                ctx,
                50_195,
                Event::RedirectCooldown {
                    owner: ctx.actor_index,
                    command: ctx.command_index,
                },
            )?;
            if ctx.config.awakening.has_effect(3) {
                events::schedule(
                    ctx,
                    200_112,
                    Event::Pull {
                        owner: ctx.actor_index,
                        command: ctx.command_index,
                    },
                )?;
            }
            spawns = SKILL_SPAWNS;
        }
        Kind::Burst => {
            let source = OwnedAction::capture(ctx)?;
            ctx.set_primary_timing(BURST_SPAWN_TIME, recovery)?;
            ctx.cancel_primary_delivery()?;
            events::schedule(
                ctx,
                BURST_SPAWN_TIME,
                Event::BurstCommit {
                    owner: ctx.actor_index,
                    source,
                },
            )?;
            events::schedule(
                ctx,
                2_192_948,
                Event::Shader {
                    owner: ctx.actor_index,
                    command: ctx.command_index,
                },
            )?;
            spawns = BURST_SPAWNS;
        }
        Kind::Support => {
            if !matches!(
                ctx.request.actions.get(ctx.command_index),
                Some(crate::simulation::GameActionCommand::SwitchActor { .. })
            ) {
                schedule(ctx, &[(QTE, SUPPORT.entry.hit_delay_us)], recovery)?;
            }
            spawns = QTE_SPAWNS;
        }
    }
    for &(offset, requires_shader) in spawns {
        schedule_echo_spawn(ctx, offset, requires_shader, kind)?;
    }
    Ok(())
}

pub(super) fn commit_riposte(
    ctx: &mut CallbackContext<'_>,
    owner: usize,
    source: OwnedAction,
) -> Result<(), String> {
    let first = ctx
        .state
        .current_time_us
        .checked_add(RIPOSTE_FIRST_HIT)
        .ok_or("Exe Riposte contact overflow")?;
    let second = first
        .checked_add(RIPOSTE_HIT_INTERVAL)
        .ok_or("Exe Riposte contact overflow")?;
    for (time, source) in [(first, source.clone()), (second, source)] {
        events::push(
            ctx.queue,
            ctx.sequence,
            time,
            Event::RiposteHit { owner, source },
        )?;
    }
    Ok(())
}

pub(super) fn commit_burst(
    ctx: &mut CallbackContext<'_>,
    owner: usize,
    source: OwnedAction,
) -> Result<(), String> {
    if ctx.state.actors[owner].hp == 0 {
        return Ok(());
    }
    source.with_cast(ctx, owner, 0, |cast| {
        for &((packet, delay), step, count) in BURST_TRAINS {
            for hit in 0..count {
                let at = cast
                    .time_us
                    .checked_add(delay + hit * step)
                    .ok_or("Exe Ultimate contact overflow")?;
                cast.schedule_native_aoe_group(packet, at)?;
            }
        }
        Ok(())
    })
}

fn schedule(ctx: &mut CastContext<'_>, contacts: &[Contact], recovery: u64) -> Result<(), String> {
    let (&(first, delay), rest) = contacts.split_first().ok_or("Exe action has no contact")?;
    ctx.replace_native_primary_packet(first)?;
    ctx.set_primary_timing(delay, recovery)?;
    ctx.scope_primary_aoe_group(first)?;
    for &(packet, elapsed) in rest {
        let at = ctx
            .time_us
            .checked_add(elapsed)
            .ok_or("Exe contact overflow")?;
        ctx.schedule_native_aoe_group(packet, at)?;
    }
    Ok(())
}

fn schedule_echo_spawn(
    ctx: &mut CastContext<'_>,
    offset: u64,
    requires_shader: bool,
    kind: Kind,
) -> Result<(), String> {
    let source = EchoSource::capture(ctx)?;
    events::schedule(
        ctx,
        offset,
        Event::Spawn {
            owner: ctx.actor_index,
            source,
            kind,
            requires_shader,
        },
    )
}

pub(crate) fn resource_on_hit(ctx: &mut ActorHitContext<'_>) -> Result<(), String> {
    if ctx.applied_hp_loss == 0 || ctx.actor.hp == 0 {
        return Ok(());
    }
    let state = ctx.actor.character.exe_mut()?;
    if let Some(group) = ctx.packet_group_id
        && !state.resource_groups.insert(group.into())
    {
        return Ok(());
    }
    let (raw_frames, rating) = match ctx.damage_effect_id {
        NORMAL => (40, 5),
        MELEE2 | MELEE3 => (80, 5),
        MELEE4 | MELEE4_1 | MELEE4_2 => (80, 10),
        MELEE5 => (0, 0),
        PLUNGE => (50, 10),
        BRANCH => (200, 100),
        RIPOSTE => (500, 150),
        REDIRECT | REDIRECT_END => (167, 50),
        ULTIMATE => (100, 25),
        ULTIMATE_END => (120, 30),
        QTE => (300, 100),
        ECHO => (300, 50),
        SHOCKWAVE => (0, 10),
        _ => return Ok(()),
    };
    let gain = state.gain_frames(ctx.world_time_us, ctx.config, raw_frames);
    state.update_rating(ctx.world_time_us, ctx.config, rating);
    if ctx.config.awakening.has_effect(6) && gain > 0 {
        events::push(
            ctx.queue,
            ctx.sequence,
            ctx.time_us,
            Event::Heal {
                owner: ctx.actor_index,
                frames_milli: gain,
            },
        )?;
    }
    if ctx.damage_effect_id == ECHO
        && super::passive_unlocked(ctx.config, 4)
        && let Some(&due) = ctx.actor.ability_cooldowns.get(SKILL)
        && let Some(reduced) = reduced_redirect_deadline(due, ctx.time_us)
    {
        ctx.actor.ability_cooldowns.insert(SKILL.into(), reduced);
    }
    Ok(())
}

fn reduced_redirect_deadline(deadline: u64, now: u64) -> Option<u64> {
    (deadline.saturating_sub(now) >= 2_000_000).then(|| deadline - 1_000_000)
}

#[cfg(test)]
#[test]
fn burst_overclock_checks_the_live_two_second_boundary() {
    let deadline = 10_000_000;
    for (time, expected) in [
        (7_999_999, Some(9_000_000)),
        (8_000_000, Some(9_000_000)),
        (8_000_001, None),
    ] {
        assert_eq!(reduced_redirect_deadline(deadline, time), expected);
    }
}

pub(crate) fn control(ctx: &mut CallbackContext<'_>, owner: usize) -> Result<(), String> {
    let (actor, request, now) = (
        &mut ctx.state.actors[owner],
        ctx.request,
        ctx.state.current_time_us,
    );
    if request.actors[owner].character_id == ID {
        halt(actor, owner, ctx.queue, now)?;
        actor.character.reset_normal_chain();
    }
    Ok(())
}

pub(crate) fn halt(
    actor: &mut ActorRuntime,
    owner: usize,
    queue: &mut crate::simulation::timer_queue::EventQueue,
    now: u64,
) -> Result<(), String> {
    let state = actor.character.exe_mut()?;
    state.riposte_ready = false;
    if let Some(action) = state.action.take() {
        timing::cancel(owner, action, queue, now);
    }
    if actor.hp == 0 {
        use crate::simulation::events::GameEventData;
        queue.retain(|event| {
            !matches!(&event.data,
                GameEventData::Content(crate::callbacks::ContentEvent::Exe(event))
                if event.owner() == owner
            )
        });
        state.live_echoes.clear();
        state.shader_until_us = 0;
        state.finish_target = None;
    }
    Ok(())
}

pub(crate) fn interrupt(
    ctx: &mut CallbackContext<'_>,
    owner: usize,
    event_index: usize,
) -> Result<crate::simulation::GameActorInterruptReceipt, String> {
    let now = ctx.state.current_time_us;
    let world = ctx.state.mode_clock.relative_us();
    let actor = &mut ctx.state.actors[owner];
    let recovery = actor.locked_until_us;
    let cooldown = actor.ability_cooldowns.get(SKILL).copied();
    let state = actor.character.exe_mut()?;
    let mut interrupted = None;
    let mut cancelled = 0;
    if actor.hp > 0
        && now < recovery
        && let Some(action) = state.action
    {
        let config = &ctx.request.actors[owner];
        let reaches = if let Some(raw) = ctx.request.interrupt_events[event_index].armor_damage {
            let pressure = ExactFraction::from_ratio(raw)?;
            let total = state
                .armor_pressure
                .unwrap_or(ExactFraction::new(0, 1)?)
                .add(pressure)?;
            state.armor_pressure = Some(total);
            let base = if state.shader_active(world) { 2u128 } else { 1 };
            let scale = if config.awakening.has_resonance_6() {
                3u128
            } else {
                2
            };
            !total
                .try_cmp(ExactFraction::new(base * scale, 2)?)
                .map_err(|error| format!("Exe armor pressure comparison: {error:?}"))?
                .is_lt()
        } else {
            true
        };
        if reaches {
            let count_deliveries = |queue: &crate::simulation::timer_queue::EventQueue| {
                queue.iter().filter(|event| matches!(&event.data,
                    crate::simulation::events::GameEventData::HitDelivery { actor_index, command_index, .. }
                    if *actor_index == owner && *command_index == action.command)).count()
            };
            let before = count_deliveries(ctx.queue);
            halt(actor, owner, ctx.queue, now)?;
            actor.character.reset_normal_chain();
            actor.locked_until_us = now;
            interrupted = Some(action.command);
            cancelled = before - count_deliveries(ctx.queue);
        }
    }
    Ok(crate::simulation::GameActorInterruptReceipt {
        time_us: now,
        actor_index: owner,
        event_index,
        interrupted_command_index: interrupted,
        cancelled_hit_deliveries: cancelled,
        recovery_before_us: recovery,
        recovery_after_us: actor.locked_until_us,
        skill_cooldown_before_us: cooldown,
        skill_cooldown_after_us: cooldown,
        field_cancelled: false,
    })
}

pub(crate) fn validate_plunge(
    ctx: &crate::runtime_api::PlungeInputContext<'_>,
) -> Result<(), String> {
    if ctx.metadata.action.ability_id != MELEE
        || ctx.metadata.packet.damage_effect_id != PLUNGE
        || ctx.input.landing_delay_us == 0
        || ctx.input.height_bonus.numerator > ctx.input.height_bonus.denominator
    {
        return Err("Exe Vertical Breach requires an authored airborne landing and a height bonus from 0 to 1".into());
    }
    crate::runtime_api::record_hypothesis_id(ctx.request, &mut Default::default(), MODEL)
}

pub(crate) fn public_plunge() -> crate::build::PublicAction {
    crate::build::PublicAction {
        command: crate::simulation::GameActionCommand::InvokeAbility {
            timestamp_us: 0,
            actor_index: 0,
            ability_id: MELEE.into(),
            damage_effect_id: PLUNGE.into(),
            array_index: 0,
            atk_rate: crate::formula::Ratio::one(),
            scaling_stat: Default::default(),
            energy_cost: 0,
            recovery_us: timing::PLUNGE_GATES.recovery,
            cooldown_us: 0,
            hit_delay_us: 133_270,
        },
        advance_us: timing::PLUNGE_GATES.recovery,
        model_assumptions: super::source_assumptions(),
    }
}
