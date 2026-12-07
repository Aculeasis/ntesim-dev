use super::timing;
use crate::HypothesisId;
use crate::runtime_api::CastContext;
use crate::simulation::ExactFraction;
use crate::simulation::events::{GameEventData, ScheduledGameEvent};
use ntesim_core::execution::CausalPriority;

const SKILL: &str = "GA_Adler_Skill";
const SKILL_INITIAL: &str = "GE_Player_Adler_Skill2_Damage";
const SKILL_EARLY: &str = "GE_Player_Adler_Skill3_Damage";
const SKILL_DOT: &str = "GE_Player_Adler_Skill_Damage";

pub(crate) const BLESSING_HYPOTHESIS_ID: HypothesisId = HypothesisId::AdlerBlessingShieldV1;

pub(crate) const A4_OVERFLOW_HYPOTHESIS_ID: HypothesisId = HypothesisId::AdlerBlessingA4OverflowV1;

pub(crate) const R6_HYPOTHESIS_ID: HypothesisId = HypothesisId::AdlerBlessingR6V1;

pub(crate) const SKILL_TRAIN_HYPOTHESIS_ID: HypothesisId = HypothesisId::AdlerSkillTrainV1;
pub(crate) const SKILL_ALL_IN_RANGE_HYPOTHESIS_ID: HypothesisId =
    HypothesisId::AdlerSkillAllInRangeDummyV1;
pub(crate) const KARMA_HYPOTHESIS_ID: HypothesisId = HypothesisId::AdlerKarmaV1;

pub(crate) fn blessing_shield_id(granter_index: usize) -> String {
    format!("adler.blessing:{granter_index}")
}

pub(crate) fn on_blessing_cast(ctx: &mut CastContext<'_>) -> Result<(), String> {
    ctx.record_hypothesis(BLESSING_HYPOTHESIS_ID)?;
    let array_index = match ctx.request.actions.get(ctx.command_index) {
        Some(crate::simulation::GameActionCommand::InvokeAbility { array_index, .. }) => {
            *array_index
        }
        _ => return Err("Adler Skill shield requires an admitted ability coordinate".into()),
    };
    let level = u32::try_from(array_index)
        .ok()
        .and_then(|index| index.checked_add(1))
        .ok_or("Adler Skill shield level exceeds native curve coordinates")?;
    if timing::selected(ctx.request) {
        return schedule_marker(ctx, timing::SKILL_BLESSING, MarkerEffect::Blessing(level));
    }
    let living_sources = ctx
        .team_hp_snapshot
        .iter()
        .enumerate()
        .filter_map(|(index, (hp, _))| (*hp > 0).then_some(index))
        .collect();
    let amount = blessing_amount(
        ctx.request,
        ctx.buffs,
        ctx.actor_index,
        ctx.active_actor_index,
        ctx.world_time_us,
        &living_sources,
        level,
    )?;
    let duration_us = blessing_duration(ctx.config);
    crate::runtime_api::increment_sequence(ctx.sequence)?;
    ctx.queue.push(ScheduledGameEvent {
        time_us: ctx.time_us,
        priority: CausalPriority::ProcCallback,
        seq: *ctx.sequence,
        data: GameEventData::Content(crate::callbacks::ContentEvent::AdlerBlessingShield {
            granter_index: ctx.actor_index,
            recipient_index: ctx.active_actor_index,
            amount,
            duration_us,
        }),
    });
    Ok(())
}

fn blessing_amount(
    request: &crate::simulation::GameScenarioRequest,
    buffs: &ntesim_core::buffs::dispatch::BuffManager,
    source: usize,
    active: usize,
    world_us: u64,
    living_sources: &std::collections::BTreeSet<usize>,
    level: u32,
) -> Result<ExactFraction, String> {
    let scaling = super::values::blessing(level)?;
    let flat = ExactFraction::new(scaling.flat.into(), 1)?;
    let coefficient = ExactFraction::from_ratio(scaling.defense_coefficient)?;
    let live_stats = buffs
        .get_stat_modifiers_for_actor_with_living_sources(source, active, world_us, living_sources)
        .map_err(|error| format!("Adler Skill live DEF query failed: {error:?}"))?;
    flat.add(coefficient.mul(crate::runtime_api::source_def(
        request,
        source,
        &live_stats,
    )?)?)
}

fn blessing_duration(config: &crate::simulation::GameActorConfig) -> u64 {
    if config.awakening.has_effect(6) {
        12_000_000
    } else {
        8_000_000
    }
}

fn on_skill_cast(ctx: &mut CastContext<'_>) -> Result<(), String> {
    if ctx
        .packet_metadata
        .map(|packet| packet.damage_effect_id.as_str())
        != Some(SKILL_INITIAL)
    {
        return Err("Adler Skill requires its modeled Skill2 initial packet".into());
    }
    ctx.record_hypothesis(SKILL_TRAIN_HYPOTHESIS_ID)?;
    ctx.record_hypothesis(SKILL_ALL_IN_RANGE_HYPOTHESIS_ID)?;
    ctx.record_hypothesis(KARMA_HYPOTHESIS_ID)?;
    ctx.record_hypothesis(
        crate::characters::packet_semantics::ADLER_SKILL_DOT_PACKET_HYPOTHESIS_ID,
    )?;
    let timed = timing::selected(ctx.request);
    if timed {
        ctx.record_hypothesis(timing::MODEL)?;
        ctx.set_primary_timing(timing::SKILL_ARRIVAL, timing::SKILL_RECOVERY)?;
        schedule_marker(ctx, timing::SKILL_COOLDOWN_MARKER, MarkerEffect::Cooldown)?;
        schedule_marker(ctx, timing::SKILL_KARMA, MarkerEffect::Karma)?;
    } else {
        capture_karma(ctx.actor.character.adler_mut()?, ctx.command_index);
    }
    on_blessing_cast(ctx)?;

    let targets = std::iter::once(ctx.target_index)
        .chain((0..ctx.targets.len()).filter(|&index| index != ctx.target_index))
        .filter(|&index| ctx.targets[index].hp_current > 0)
        .take(timing::SKILL_TARGET_CAP)
        .collect::<Vec<_>>();
    ctx.scope_primary_capped_aoe_group(SKILL_INITIAL, timing::SKILL_TARGET_CAP)?;
    let early_contacts = if timed {
        [
            timing::arrival(ctx, timing::SKILL_FIRST_CONTACT)?,
            timing::arrival(ctx, timing::SKILL_SECOND_CONTACT)?,
        ]
    } else {
        [ctx.hit_time_us; 2]
    };
    for time in early_contacts {
        ctx.schedule_native_capped_aoe_packet(SKILL_EARLY, time, timing::SKILL_TARGET_CAP)?;
    }
    let coordinate = match ctx.request.actions.get(ctx.command_index) {
        Some(crate::simulation::GameActionCommand::InvokeAbility { array_index, .. }) => {
            *array_index
        }
        _ => return Err("Adler Skill requires an admitted native coordinate".into()),
    };
    let coeff = crate::build::resolve_native_packet_coefficient(
        ntesim_data::skill_levels::frozen::tables(),
        &crate::build::PacketCoefficientRequest {
            content_id: &ctx.request.content_id,
            character_id: &ctx.config.character_id,
            ability_id: ctx.ability_id,
            damage_effect_id: SKILL_DOT,
            array_index: coordinate
                .try_into()
                .map_err(|_| "Adler Skill coordinate exceeds u32")?,
            research_metadata: None,
            model_assumptions: &ctx.request.model_assumptions,
        },
    )?;
    let metadata = ctx.child_packet_metadata(SKILL_DOT)?;
    let state = ctx.actor.character.adler_mut()?;
    state.skill_cast_generation = state
        .skill_cast_generation
        .checked_add(1)
        .ok_or("Adler Skill generation overflow")?;
    let generation = state.skill_cast_generation;
    schedule_marker(
        ctx,
        ctx.hit_time_us - ctx.time_us,
        MarkerEffect::InstallTrain(SkillTrain {
            targets,
            generation,
            atk_rate: coeff.rate,
            scaling_stat: coeff.scaling_stat,
            metadata: std::sync::Arc::new(metadata),
        }),
    )
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct SkillMarker {
    actor_index: usize,
    command_index: usize,
    effect: MarkerEffect,
}

#[derive(Clone, Debug, PartialEq, Eq)]
enum MarkerEffect {
    Cooldown,
    Karma,
    Blessing(u32),
    InstallTrain(SkillTrain),
}

#[derive(Clone, Debug, PartialEq, Eq)]
struct SkillTrain {
    targets: Vec<usize>,
    generation: u64,
    atk_rate: ntesim_core::formula::Ratio,
    scaling_stat: crate::simulation::NativeScalingStat,
    metadata: std::sync::Arc<crate::simulation::metadata::ActionPacketMetadata>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct InstalledTrain {
    generation: u64,
    command_index: usize,
    started_world_us: u64,
    atk_rate: ntesim_core::formula::Ratio,
    scaling_stat: crate::simulation::NativeScalingStat,
    metadata: std::sync::Arc<crate::simulation::metadata::ActionPacketMetadata>,
}

fn schedule_marker(
    ctx: &mut CastContext<'_>,
    offset: u64,
    effect: MarkerEffect,
) -> Result<(), String> {
    let time_us = timing::arrival(ctx, offset)?;
    crate::runtime_api::increment_sequence(ctx.sequence)?;
    ctx.queue.push_on(
        crate::simulation::timer_policy::action(ctx.actor_index, ctx.command_index, false),
        ScheduledGameEvent {
            time_us,
            priority: CausalPriority::ProcCallback,
            seq: *ctx.sequence,
            data: GameEventData::Content(crate::callbacks::ContentEvent::AdlerSkillMarker(
                SkillMarker {
                    actor_index: ctx.actor_index,
                    command_index: ctx.command_index,
                    effect,
                },
            )),
        },
    );
    Ok(())
}

fn capture_karma(state: &mut super::awakenings::State, command: usize) {
    let consumed = std::mem::take(&mut state.karma_stacks);
    state.skill_bonus_by_command.insert(command, consumed);
}

pub(crate) fn apply_marker(
    ctx: &mut crate::runtime_api::CallbackContext<'_>,
    marker: SkillMarker,
) -> Result<(), String> {
    let SkillMarker {
        actor_index,
        command_index,
        effect,
    } = marker;
    let now = ctx.state.current_time_us;
    let actor = &mut ctx.state.actors[actor_index];
    if actor.hp == 0 {
        return Ok(());
    }
    match effect {
        MarkerEffect::Cooldown => {
            let ready = now
                .checked_add(timing::SKILL_COOLDOWN)
                .ok_or("Adler cooldown overflow")?;
            actor.ability_cooldowns.insert(SKILL.into(), ready);
        }
        MarkerEffect::Karma => capture_karma(actor.character.adler_mut()?, command_index),
        MarkerEffect::Blessing(level) => {
            let living_sources = ctx
                .state
                .actors
                .iter()
                .enumerate()
                .filter_map(|(index, actor)| (actor.hp > 0).then_some(index))
                .collect();
            let active = ctx.state.active_actor_index;
            let amount = blessing_amount(
                ctx.request,
                &ctx.state.buffs,
                actor_index,
                active,
                ctx.state.mode_clock.relative_us(),
                &living_sources,
                level,
            )?;
            let duration = blessing_duration(&ctx.request.actors[actor_index]);
            apply_blessing_shield(ctx, actor_index, active, amount, duration)?;
        }
        MarkerEffect::InstallTrain(train) => {
            let interval_us = super::values::SKILL_TICK_INTERVAL_US;
            let first_tick_us = now
                .checked_add(interval_us)
                .ok_or("Adler first Skill tick overflow")?;
            let end_time_us = now
                .checked_add(super::values::SKILL_TRAIN_DURATION_US)
                .ok_or("Adler Skill train end overflow")?;
            let state = actor.character.adler_mut()?;
            if state
                .skill_train
                .as_ref()
                .is_some_and(|active| active.generation > train.generation)
            {
                return Ok(());
            }
            let installed = std::sync::Arc::new(InstalledTrain {
                generation: train.generation,
                command_index,
                started_world_us: ctx.state.mode_clock.relative_us(),
                atk_rate: train.atk_rate,
                scaling_stat: train.scaling_stat,
                metadata: train.metadata,
            });
            let targets = train
                .targets
                .into_iter()
                .filter(|&target| ctx.state.targets[target].hp_current > 0)
                .collect::<Vec<_>>();
            state.skill_train = Some(installed.clone());
            state.skill_deadlines = targets
                .iter()
                .map(|&target| (target, end_time_us))
                .collect();
            for target_index in targets {
                schedule_tick(
                    ctx,
                    first_tick_us,
                    SkillTick {
                        actor_index,
                        target_index,
                        train: installed.clone(),
                    },
                )?;
            }
        }
    }
    Ok(())
}

pub(crate) fn apply_blessing_shield(
    ctx: &mut crate::runtime_api::CallbackContext<'_>,
    granter_index: usize,
    recipient_index: usize,
    raw_amount: ExactFraction,
    duration_us: u64,
) -> Result<(), String> {
    if ctx.state.actors[granter_index].hp == 0 || ctx.state.actors[recipient_index].hp == 0 {
        return Ok(());
    }
    let outgoing_shield_bonus = ctx.outgoing_shield_bonus(granter_index, recipient_index)?;
    let awakening_bonus = if ctx.request.actors[granter_index].awakening.has_effect(3) {
        ExactFraction::new(1, 5)?
    } else {
        ExactFraction::new(0, 1)?
    };
    let amount = raw_amount
        .mul(
            ExactFraction::new(1, 1)?
                .add(outgoing_shield_bonus)?
                .add(awakening_bonus)?,
        )?
        .round_u64()?;
    let max_hp = crate::simulation::state::effective_hp_max(
        &ctx.state.buffs,
        ctx.state.actors[recipient_index].hp_max_base,
        &ctx.state.actors[recipient_index].hp_max_static_bonus,
        recipient_index,
        ctx.state.actors[recipient_index].hp_max,
    )?;
    let id = blessing_shield_id(granter_index);
    let now_us = ctx.state.current_time_us;
    let expires_at_us = crate::simulation::state::replace_actor_shield(
        &mut ctx.state.actors[recipient_index],
        max_hp,
        now_us,
        &id,
        &id,
        amount,
        duration_us,
    )?;
    ctx.trace.push(crate::simulation::GameEventReceipt {
        time_us: now_us,
        phase: "ProcCallback".into(),
        event_kind: "adler_blessing_shield".into(),
        active_actor: ctx.state.active_actor_index,
        hit_index: None,
        from_actor: Some(granter_index),
        to_actor: Some(recipient_index),
        energy_change: None,
        energy_fanout: None,
        data: Some(crate::simulation::GameEventPayload {
            amount: Some(amount),
            expires_at_us: Some(expires_at_us),
            ..Default::default()
        }),
    });
    Ok(())
}

pub(crate) fn shield_owner(shield_id: &str) -> Option<usize> {
    shield_id
        .strip_prefix("adler.blessing:")
        .and_then(|index| index.parse().ok())
}

pub(crate) fn is_a4_shield(
    request: &crate::simulation::GameScenarioRequest,
    shield_id: &str,
) -> bool {
    shield_owner(shield_id).is_some_and(|owner| {
        request.actors.get(owner).is_some_and(|actor| {
            actor.character_id == "character:1033" && actor.awakening.has_effect(4)
        })
    })
}

pub(crate) fn recipient_modifiers(
    ctx: &crate::runtime_api::RecipientContext<'_>,
    mut value: crate::runtime_api::HitModifiers,
) -> Result<crate::runtime_api::HitModifiers, String> {
    if ctx.source_config.awakening.has_resonance_6()
        && ctx.source_actor.hp > 0
        && ctx.packet.is_some_and(|p| {
            p.element == Some(crate::simulation::metadata::DamageElement::Incantation)
        })
    {
        let shield_id = blessing_shield_id(ctx.source_index);
        let shield_active = ctx.team_actors.iter().any(|recipient| {
            recipient.hp > 0
                && recipient.shields.iter().any(|shield| {
                    shield.id == shield_id
                        && shield.remaining_hp > 0
                        && shield.expires_at_us > ctx.time_us
                })
        });
        if shield_active {
            value = value.add_damage(crate::simulation::ExactFraction::new(1, 10)?)?;
            value.record_hypothesis(ctx.request, R6_HYPOTHESIS_ID)?;
        }
    }
    Ok(value)
}

#[cfg(test)]
pub(crate) fn r6_incantation_bonus_active(
    request: &crate::simulation::GameScenarioRequest,
    state: &crate::simulation::state::GameSimulatorState,
    now_us: u64,
    packet: &crate::simulation::metadata::PacketMetadata,
) -> bool {
    if packet.element != Some(crate::simulation::metadata::DamageElement::Incantation) {
        return false;
    }
    for (granter_index, granter) in request.actors.iter().enumerate() {
        if granter.character_id != "character:1033"
            || !granter.awakening.has_resonance_6()
            || state
                .actors
                .get(granter_index)
                .is_none_or(|actor| actor.hp == 0)
        {
            continue;
        }
        let shield_id = blessing_shield_id(granter_index);
        if state.actors.iter().any(|recipient| {
            recipient.hp > 0
                && recipient.shields.iter().any(|shield| {
                    shield.id == shield_id
                        && shield.remaining_hp > 0
                        && shield.expires_at_us > now_us
                })
        }) {
            return true;
        }
    }
    false
}

pub(crate) fn a4_overflow_cap(
    request: &crate::simulation::GameScenarioRequest,
    state: &crate::simulation::state::GameSimulatorState,
    source_index: usize,
) -> Result<Option<u64>, String> {
    if !request.actors.get(source_index).is_some_and(|actor| {
        actor.character_id == "character:1033" && actor.awakening.has_effect(4)
    }) || state
        .actors
        .get(source_index)
        .is_none_or(|actor| actor.hp == 0)
    {
        return Ok(None);
    }
    let living_sources = state
        .actors
        .iter()
        .enumerate()
        .filter_map(|(index, actor)| (actor.hp > 0).then_some(index))
        .collect::<std::collections::BTreeSet<_>>();
    let live_stats = state
        .buffs
        .get_stat_modifiers_for_actor_with_living_sources(
            source_index,
            state.active_actor_index,
            state.mode_clock.relative_us(),
            &living_sources,
        )
        .map_err(|error| format!("Adler A4 live DEF query failed: {error:?}"))?;
    let def = crate::runtime_api::source_def(request, source_index, &live_stats)?;
    Ok(Some(def.mul(ExactFraction::new(1, 2)?)?.round_u64()?))
}

pub(crate) const CHAIN_HYPOTHESIS_ID: HypothesisId = HypothesisId::AdlerNormalChainV1;

pub(crate) const BURST_HYPOTHESIS_ID: HypothesisId = HypothesisId::AdlerBurstSunyasV1;

pub(crate) const A5_ENERGY_HYPOTHESIS_ID: HypothesisId = HypothesisId::AdlerA5BurstEnergyRefundV1;

fn on_burst_cast(ctx: &mut CastContext<'_>) -> Result<(), String> {
    if ctx.ability_id != "GA_Adler_UltraSkill" {
        return Ok(());
    }
    let packet = "GE_Player_Adler_UltraSkill_Damage";
    let rebound = "GE_Player_Adler_UltraSkill_Damage1";
    if ctx
        .packet_metadata
        .map(|metadata| metadata.damage_effect_id.as_str())
        != Some(packet)
    {
        return Err("Adler Burst requires its modeled native primary packet".into());
    }
    if ctx.targets.len() != ctx.request.targets.len() {
        return Err("Adler Burst requires live target population at admission".into());
    }
    let timed = timing::selected(ctx.request);
    let use_intervals = timed
        || ctx
            .request
            .model_assumptions
            .contains_key(HypothesisId::AdlerBurstIntervalsV1.as_str());
    if use_intervals {
        if timed {
            ctx.record_hypothesis(timing::MODEL)?;
            ctx.actor.switch_action_locked_until_us = timing::arrival(ctx, timing::BURST_SWAP)?;
        }
        ctx.record_hypothesis(HypothesisId::AdlerBurstIntervalsV1)?;
        let targets: Vec<_> = ctx
            .targets
            .iter()
            .enumerate()
            .filter_map(|(index, target)| (target.hp_current > 0).then_some(index))
            .collect();
        let is_sole = targets.len() == 1;
        ctx.cancel_primary_delivery()?;
        let volley1_time_us = timing::arrival(ctx, timing::BURST_LAUNCH)?;
        for _ in 0..5 {
            for &target in &targets {
                ctx.schedule_native_child_packet(packet, target, volley1_time_us)?;
            }
        }
        if is_sole {
            let volley2_time_us = timing::arrival(ctx, timing::BURST_REBOUND)?;
            for _ in 0..5 {
                ctx.schedule_native_child_packet(rebound, targets[0], volley2_time_us)?;
            }
        }
        let callback_time_us = timing::arrival(ctx, timing::BURST_REBOUND)?;
        if ctx.config.awakening.has_effect(5) {
            ctx.record_hypothesis(A5_ENERGY_HYPOTHESIS_ID)?;
            crate::runtime_api::increment_sequence(ctx.sequence)?;
            ctx.queue.push_on(
                crate::simulation::timer_policy::action(ctx.actor_index, ctx.command_index, false),
                ScheduledGameEvent {
                    time_us: callback_time_us,
                    priority: CausalPriority::ProcCallback,
                    seq: *ctx.sequence,
                    data: GameEventData::Content(
                        crate::callbacks::ContentEvent::AdlerA5EnergyGrant {
                            actor_index: ctx.actor_index,
                        },
                    ),
                },
            );
        }
        if ctx.config.awakening.has_effect(1) {
            ctx.record_hypothesis(KARMA_HYPOTHESIS_ID)?;
            crate::runtime_api::increment_sequence(ctx.sequence)?;
            ctx.queue.push_on(
                crate::simulation::timer_policy::action(ctx.actor_index, ctx.command_index, false),
                ScheduledGameEvent {
                    time_us: callback_time_us,
                    priority: CausalPriority::ProcCallback,
                    seq: *ctx.sequence,
                    data: GameEventData::Content(
                        crate::callbacks::ContentEvent::AdlerA1KarmaGrant {
                            actor_index: ctx.actor_index,
                        },
                    ),
                },
            );
        }
        return Ok(());
    }

    ctx.record_hypothesis(BURST_HYPOTHESIS_ID)?;
    if ctx.config.awakening.has_effect(5) {
        ctx.record_hypothesis(A5_ENERGY_HYPOTHESIS_ID)?;
        crate::runtime_api::increment_sequence(ctx.sequence)?;
        ctx.queue.push(ScheduledGameEvent {
            time_us: ctx.time_us,
            priority: CausalPriority::ProcCallback,
            seq: *ctx.sequence,
            data: GameEventData::Content(crate::callbacks::ContentEvent::AdlerA5EnergyGrant {
                actor_index: ctx.actor_index,
            }),
        });
    }
    if ctx.config.awakening.has_effect(1) {
        ctx.record_hypothesis(KARMA_HYPOTHESIS_ID)?;
        let state = ctx.actor.character.adler_mut()?;
        state.karma_stacks = state.karma_stacks.saturating_add(20).min(20);
    }
    let targets: Vec<_> = ctx
        .targets
        .iter()
        .enumerate()
        .filter_map(|(index, target)| (target.hp_current > 0).then_some(index))
        .collect();
    let strikes = if targets.len() == 1 { 10 } else { 5 };
    for strike in 0..strikes {
        let effect = if strike < 5 { packet } else { rebound };
        for &target in &targets {
            if strike != 0 || target != ctx.target_index {
                ctx.schedule_native_child_packet(effect, target, ctx.hit_time_us)?;
            }
        }
    }
    Ok(())
}

pub(crate) fn on_cast(ctx: &mut CastContext<'_>) -> Result<(), String> {
    let ability_id = ctx.ability_id;
    if super::riposte::on_cast(ctx)? {
        return Ok(());
    }

    if ctx
        .packet_metadata
        .is_some_and(|packet| super::plunge::is_plunge_packet(&packet.damage_effect_id))
    {
        ctx.actor.character.reset_normal_chain();
        super::plunge::on_cast(ctx)?;
        return Ok(());
    }

    let effect = ctx
        .packet_metadata
        .map(|packet| packet.damage_effect_id.as_str());
    if ability_id == "GA_Adler_Melee" && effect == super::primary_packet(ability_id) {
        return on_normal_cast(ctx);
    }

    ctx.actor.character.reset_normal_chain();
    match (ability_id, effect) {
        (SKILL, _) => on_skill_cast(ctx),
        ("GA_Adler_Melee", Some(timing::AIM)) if timing::selected(ctx.request) => {
            ctx.record_hypothesis(timing::MODEL)?;
            ctx.set_primary_timing(52_044, 500_000)
        }
        _ => on_burst_cast(ctx),
    }
}

fn on_normal_cast(ctx: &mut CastContext<'_>) -> Result<(), String> {
    const PACKETS: [&[&str]; 5] = [
        &["GE_Player_Adler_Melee1_Damage"],
        &["GE_Player_Adler_Melee2_Damage"],
        &["GE_Player_Adler_Melee3_Damage"; 7],
        &[
            "GE_Player_Adler_Melee4_1_Damage",
            "GE_Player_Adler_Melee4_2_Damage",
            "GE_Player_Adler_Melee4_3_Damage",
        ],
        &["GE_Player_Adler_Melee5_Damage"],
    ];
    ctx.record_hypothesis(CHAIN_HYPOTHESIS_ID)?;
    let state = ctx.actor.character.adler_mut()?;
    let stage = crate::characters::normal::after_gap(
        state.normal_stage,
        state.normal_started_us,
        ctx.time_us,
    );
    state.normal_stage = (stage + 1) % 5;
    state.normal_started_us = Some(ctx.time_us);
    let timed = timing::selected(ctx.request);
    let contacts = timing::NORMAL_CONTACTS[stage];
    if timed {
        ctx.record_hypothesis(timing::MODEL)?;
        ctx.set_primary_timing(contacts[0], timing::NORMAL_RECOVERY[stage])?;
    }
    if stage == 3 {
        ctx.record_hypothesis(HypothesisId::AdlerNormalChain13V1)?;
    }
    let (primary, rest) = PACKETS[stage].split_first().expect("nonempty Normal stage");
    if stage != 0 {
        ctx.replace_native_primary_packet(primary)?;
    }
    // Melee1/2/4 use the area selectors. Melee3/5 are designated projectiles.
    let area = matches!(stage, 0 | 1 | 3);
    if area {
        ctx.scope_primary_capped_aoe_group(primary, timing::MELEE_TARGET_CAP)?;
    }
    for (&packet, &offset) in rest.iter().zip(&contacts[1..]) {
        let time_us = if timed {
            timing::arrival(ctx, offset)?
        } else {
            ctx.hit_time_us
        };
        if area {
            ctx.schedule_native_capped_aoe_packet(packet, time_us, timing::MELEE_TARGET_CAP)?;
        } else {
            ctx.schedule_native_child_packet(packet, ctx.target_index, time_us)?;
        }
    }
    Ok(())
}

pub(crate) fn damage_bonus(
    ctx: &crate::runtime_api::DamageContext<'_>,
    mut bonus: crate::runtime_api::HitModifiers,
) -> Result<crate::runtime_api::HitModifiers, String> {
    let crate::characters::RuntimeState::Adler(state) = &ctx.actor.character else {
        return Ok(bonus);
    };
    let skill_bonus_stacks = state
        .skill_bonus_by_command
        .get(&ctx.command_index)
        .copied()
        .unwrap_or_default();
    if ctx.ability_id == "GA_Adler_Skill" && skill_bonus_stacks > 0 {
        let per_stack = if ctx.config.awakening.has_effect(2) {
            3
        } else {
            2
        };
        bonus = bonus.add_final(ExactFraction::new(
            u128::from(skill_bonus_stacks) * per_stack,
            100,
        )?)?;
    }
    Ok(bonus)
}

pub(crate) fn on_hit(ctx: &mut crate::runtime_api::ActorHitContext<'_>) -> Result<(), String> {
    if ctx.applied_hp_loss == 0 || ctx.actor.hp == 0 {
        return Ok(());
    }
    if ctx.damage_effect_id == super::riposte::PACKET {
        return super::riposte::on_hit(ctx);
    }
    let gain = match ctx.damage_effect_id {
        "GE_Player_Adler_Aim_Damage" => 2,
        "GE_Player_Adler_Melee1_Damage"
        | "GE_Player_Adler_Melee2_Damage"
        | "GE_Player_Adler_Melee3_Damage"
        | "GE_Player_Adler_Melee4_1_Damage"
        | "GE_Player_Adler_Melee4_2_Damage"
        | "GE_Player_Adler_Melee4_3_Damage"
        | "GE_Player_Adler_Melee5_Damage"
        | "GE_Player_Adler_AirAttack_Damage" => 1,
        _ => return Ok(()),
    };
    crate::runtime_api::record_hypothesis_id(
        ctx.request,
        ctx.execution_assumptions,
        KARMA_HYPOTHESIS_ID,
    )?;
    let state = ctx.actor.character.adler_mut()?;
    if ctx
        .packet_group_id
        .is_some_and(|group| !state.karma_packets.insert(group.into()))
    {
        return Ok(());
    }
    state.karma_stacks = state
        .karma_stacks
        .saturating_add(gain)
        .min(super::awakenings::KARMA_CAPACITY);
    Ok(())
}

pub(crate) fn transfer_party_shield(
    ctx: &mut crate::runtime_api::CallbackContext<'_>,
    new_active_actor: usize,
) -> Result<(), String> {
    if ctx.state.actors[new_active_actor].hp == 0 {
        return Ok(());
    }
    let interception = ctx
        .request
        .model_assumptions
        .contains_key(HypothesisId::AdlerBlessingPartyInterceptionV1.as_str());
    if !interception {
        return Ok(());
    }
    let now_us = ctx.state.current_time_us;
    for (granter_index, granter) in ctx.request.actors.iter().enumerate() {
        if granter.character_id != "character:1033" || ctx.state.actors[granter_index].hp == 0 {
            continue;
        }
        let shield_id = blessing_shield_id(granter_index);
        let actor_count = ctx.state.actors.len();
        for other in 0..actor_count {
            if other == new_active_actor {
                continue;
            }
            if let Some(pos) = ctx.state.actors[other]
                .shields
                .iter()
                .position(|s| s.id == shield_id && s.remaining_hp > 0 && s.expires_at_us > now_us)
            {
                let shield = ctx.state.actors[other].shields.remove(pos);
                crate::runtime_api::record_hypothesis_id(
                    ctx.request,
                    &mut ctx.state.execution_model_assumptions,
                    HypothesisId::AdlerBlessingPartyInterceptionV1,
                )?;
                let max_hp = crate::simulation::state::effective_hp_max(
                    &ctx.state.buffs,
                    ctx.state.actors[new_active_actor].hp_max_base,
                    &ctx.state.actors[new_active_actor].hp_max_static_bonus,
                    new_active_actor,
                    ctx.state.actors[new_active_actor].hp_max,
                )?;
                let duration_remaining = shield.expires_at_us.saturating_sub(now_us);
                crate::simulation::state::replace_actor_shield(
                    &mut ctx.state.actors[new_active_actor],
                    max_hp,
                    now_us,
                    &shield.id,
                    &shield.source,
                    shield.remaining_hp,
                    duration_remaining,
                )?;
            }
        }
    }
    Ok(())
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct SkillTick {
    actor_index: usize,
    target_index: usize,
    train: std::sync::Arc<InstalledTrain>,
}

fn schedule_tick(
    ctx: &mut crate::runtime_api::CallbackContext<'_>,
    time_us: u64,
    tick: SkillTick,
) -> Result<(), String> {
    crate::runtime_api::increment_sequence(ctx.sequence)?;
    ctx.queue.push(ScheduledGameEvent {
        time_us,
        priority: CausalPriority::BuffTickOrExpiry,
        seq: *ctx.sequence,
        data: GameEventData::Content(crate::callbacks::ContentEvent::AdlerSkillTick(tick)),
    });
    Ok(())
}

pub(crate) fn skill_tick(
    ctx: &mut crate::runtime_api::CallbackContext<'_>,
    tick: SkillTick,
) -> Result<(), String> {
    let SkillTick {
        actor_index,
        target_index,
        ref train,
    } = tick;
    let actor = &ctx.state.actors[actor_index];
    if actor.hp == 0 || ctx.state.targets[target_index].hp_current == 0 {
        return Ok(());
    }
    let crate::characters::RuntimeState::Adler(state) = &actor.character else {
        return Ok(());
    };
    if !state
        .skill_train
        .as_ref()
        .is_some_and(|active| active.generation == train.generation)
    {
        return Ok(());
    }
    let Some(&end_time_us) = state.skill_deadlines.get(&target_index) else {
        return Ok(());
    };
    crate::runtime_api::record_hypothesis_id(
        ctx.request,
        &mut ctx.state.execution_model_assumptions,
        SKILL_TRAIN_HYPOTHESIS_ID,
    )?;
    crate::runtime_api::increment_sequence(ctx.sequence)?;
    ctx.queue.push(ScheduledGameEvent {
        time_us: ctx.state.current_time_us,
        priority: CausalPriority::HitDelivery,
        seq: *ctx.sequence,
        data: GameEventData::HitDelivery {
            command_index: train.command_index,
            actor_index,
            target_index,
            ability_id: SKILL.into(),
            damage_effect_id: SKILL_DOT.into(),
            atk_rate: train.atk_rate,
            scaling_stat: train.scaling_stat,
            metadata: train.metadata.clone(),
        },
    });
    let next_tick_us = ctx
        .state
        .current_time_us
        .checked_add(super::values::SKILL_TICK_INTERVAL_US)
        .ok_or("Adler next Skill tick overflow")?;
    if next_tick_us <= end_time_us {
        schedule_tick(ctx, next_tick_us, tick)?;
    }
    Ok(())
}

pub(crate) fn spread_source(
    actor: &crate::simulation::state::ActorRuntime,
    target: usize,
    now: u64,
) -> bool {
    actor.hp > 0
        && matches!(&actor.character,crate::characters::RuntimeState::Adler(state) if state.skill_deadlines.get(&target).is_some_and(|end|now<*end))
}
pub(crate) fn spread_train(
    ctx: &mut crate::runtime_api::CallbackContext<'_>,
    owner: usize,
) -> Result<(), String> {
    let now = ctx.state.current_time_us;
    let world = ctx.state.mode_clock.relative_us();
    let end = now
        .checked_add(super::values::SKILL_TRAIN_DURATION_US)
        .ok_or("Adler spread expiry overflow")?;
    let state = ctx.state.actors[owner].character.adler_mut()?;
    let train = state
        .skill_train
        .as_ref()
        .ok_or("Adler spread donor has no installed train")?
        .clone();
    let interval = super::values::SKILL_TICK_INTERVAL_US;
    let phase = world
        .checked_sub(train.started_world_us)
        .ok_or("Adler spread time underflow")?
        % interval;
    let next_tick = now
        .checked_add(interval - phase)
        .ok_or("Adler spread tick overflow")?;
    let mut new_recipients = Vec::new();
    for (target_index, target) in ctx.state.targets.iter().enumerate() {
        if target.hp_current == 0 {
            continue;
        }
        let previous = state.skill_deadlines.insert(target_index, end);
        if previous.is_none_or(|deadline| deadline < next_tick) {
            new_recipients.push(target_index);
        }
    }
    for target_index in new_recipients {
        schedule_tick(
            ctx,
            next_tick,
            SkillTick {
                actor_index: owner,
                target_index,
                train: train.clone(),
            },
        )?;
    }
    Ok(())
}

pub(crate) fn attached_dot_stacks(
    actor: &crate::simulation::state::ActorRuntime,
    target: usize,
    now: u64,
) -> u32 {
    if actor.hp == 0 {
        return 0;
    }
    match &actor.character {
        crate::characters::RuntimeState::Adler(state) => u32::from(
            state
                .skill_deadlines
                .get(&target)
                .is_some_and(|end| now < *end),
        ),
        _ => 0,
    }
}
