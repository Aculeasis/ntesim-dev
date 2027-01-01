use super::timing;
use crate::runtime_api::CastContext;
use crate::simulation::ExactFraction;
use crate::simulation::events::{GameEventData, ScheduledGameEvent};
use crate::simulation::timer_queue::EventQueue;
use ntesim_core::execution::CausalPriority;

const SKILL: &str = "GA_Adler_Skill";
const SKILL_INITIAL: &str = "GE_Player_Adler_Skill2_Damage";
const SKILL_EARLY: &str = "GE_Player_Adler_Skill3_Damage";
const SKILL_DOT: &str = "GE_Player_Adler_Skill_Damage";

pub(crate) fn blessing_shield_id(granter_index: usize) -> String {
    format!("adler.blessing:{granter_index}")
}

pub(crate) fn on_blessing_cast(ctx: &mut CastContext<'_>) -> Result<(), String> {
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
    if ctx.request.uses_source_timing() {
        return schedule_marker(ctx, timing::SKILL_BLESSING, MarkerEffect::Blessing(level));
    }

    let living_sources = ctx
        .team_hp_snapshot
        .iter()
        .enumerate()
        .filter_map(|(index, hp)| (hp.current > 0).then_some(index))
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
    ctx.enqueue_content(
        ctx.time_us,
        CausalPriority::ProcCallback,
        crate::callbacks::ContentEvent::AdlerSkillMarker(SkillMarker {
            actor_index: ctx.actor_index,
            command_index: ctx.command_index,
            effect: MarkerEffect::CastBlessing {
                recipient: ctx.active_actor_index,
                amount,
            },
        }),
    )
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

    let early_contacts = if ctx.request.uses_source_timing() {
        ctx.set_primary_timing(timing::SKILL_ARRIVAL, timing::SKILL_RECOVERY)?;
        schedule_marker(ctx, timing::SKILL_COOLDOWN_MARKER, MarkerEffect::Cooldown)?;
        [
            timing::arrival(ctx, timing::SKILL_FIRST_CONTACT)?,
            timing::arrival(ctx, timing::SKILL_SECOND_CONTACT)?,
        ]
    } else {
        [ctx.hit_time_us; 2]
    };

    on_blessing_cast(ctx)?;

    let targets = std::iter::once(ctx.target_index)
        .chain((0..ctx.targets.len()).filter(|&index| index != ctx.target_index))
        .filter(|&index| ctx.targets[index].hp_current > 0)
        .take(timing::SKILL_TARGET_CAP)
        .collect::<Vec<_>>();
    let primary_group =
        ctx.scope_primary_capped_aoe_group(SKILL_INITIAL, timing::SKILL_TARGET_CAP)?;
    let mut groups = vec![primary_group.clone()];
    for time in early_contacts {
        groups.push(ctx.schedule_native_capped_aoe_packet(
            SKILL_EARLY,
            time,
            timing::SKILL_TARGET_CAP,
        )?);
    }
    if ctx.request.uses_source_timing() {
        schedule_marker(ctx, timing::SKILL_KARMA, MarkerEffect::Karma(groups))?;
    } else {
        capture_karma(ctx.actor.character.adler_mut()?, groups);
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
            primary_group,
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

impl SkillMarker {
    pub(crate) fn timer_clock(&self) -> ntesim_core::kernel::timing::ClockDomain {
        crate::simulation::timer_policy::action(self.actor_index, self.command_index, false)
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
enum MarkerEffect {
    Cooldown,
    Karma(Vec<String>),
    Blessing(u32),
    CastBlessing {
        recipient: usize,
        amount: ExactFraction,
    },
    InstallTrain(SkillTrain),
}

#[derive(Clone, Debug, PartialEq, Eq)]
struct SkillTrain {
    targets: Vec<usize>,
    generation: u64,
    primary_group: String,
    atk_rate: ntesim_core::formula::Ratio,
    scaling_stat: crate::simulation::NativeScalingStat,
    metadata: std::sync::Arc<crate::simulation::metadata::ActionPacketMetadata>,
}

#[derive(Debug)]
struct CastSnapshot {
    actor_index: usize,
    command_index: usize,
    karma: u32,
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
    ctx.enqueue_content(
        time_us,
        CausalPriority::ProcCallback,
        crate::callbacks::ContentEvent::AdlerSkillMarker(SkillMarker {
            actor_index: ctx.actor_index,
            command_index: ctx.command_index,
            effect,
        }),
    )
}

fn capture_karma(state: &mut super::awakenings::State, groups: Vec<String>) {
    let consumed = std::mem::take(&mut state.karma_stacks);
    // A playback shares the input command with the original cast, but each
    // direct contact has a fresh packet group shared by all its recipients.
    if consumed > 0 {
        state
            .skill_karma_by_group
            .extend(groups.into_iter().map(|group| (group, consumed)));
    }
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
        MarkerEffect::Karma(groups) => capture_karma(actor.character.adler_mut()?, groups),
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
        MarkerEffect::CastBlessing { recipient, amount } => {
            let duration = blessing_duration(&ctx.request.actors[actor_index]);
            apply_blessing_shield(ctx, actor_index, recipient, amount, duration)?;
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
            let snapshot = std::sync::Arc::new(CastSnapshot {
                actor_index,
                command_index,
                karma: state
                    .skill_karma_by_group
                    .get(&train.primary_group)
                    .copied()
                    .unwrap_or_default(),
                atk_rate: train.atk_rate,
                scaling_stat: train.scaling_stat,
                metadata: train.metadata,
            });
            // A spread can leave an older cast ticking outside this cast's cap.
            let mut replaced_pending = false;
            for target_index in train.targets {
                if ctx.state.targets[target_index].hp_current == 0 {
                    continue;
                }
                if let Some(previous) = state.skill_trains.get(&target_index) {
                    if previous.generation >= train.generation {
                        continue;
                    }
                    replaced_pending |= previous.tick_pending;
                }
                let mut attachment = Attachment {
                    snapshot: snapshot.clone(),
                    generation: train.generation,
                    started_world_us: ctx.state.mode_clock.relative_us(),
                    deadline_us: end_time_us,
                    tick_pending: false,
                };
                attachment.schedule(ctx.queue, ctx.sequence, target_index, first_tick_us)?;
                state.skill_trains.insert(target_index, attachment);
            }
            if replaced_pending {
                ctx.queue.retain_raw(|_, event| {
                    let GameEventData::Content(crate::callbacks::ContentEvent::AdlerSkillTick(
                        tick,
                    )) = &event.data
                    else {
                        return true;
                    };
                    tick.actor_index != actor_index
                        || state
                            .skill_trains
                            .get(&tick.target_index)
                            .is_some_and(|active| active.generation == tick.generation)
                });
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
    ctx.trace.detail(|| crate::simulation::GameEventReceipt {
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

fn shield_owner(shield_id: &str) -> Option<usize> {
    shield_id
        .strip_prefix("adler.blessing:")
        .and_then(|index| index.parse().ok())
}

pub(crate) fn shield_break_overflow_effect(
    config: &crate::simulation::GameActorConfig,
    owner: usize,
    shield_id: &str,
) -> Option<&'static str> {
    (shield_owner(shield_id) == Some(owner) && config.awakening.has_effect(4))
        .then_some("adler.blessing_shield_overflow")
}

const R6_INCANTATION_BONUS: ExactFraction = ExactFraction {
    numerator: 1,
    denominator: 10,
};

fn r6_blessing_until(ctx: &crate::runtime_api::RecipientContext<'_>) -> Option<u64> {
    if !ctx.source_config.awakening.has_resonance_6() || ctx.source_actor.hp == 0 {
        return None;
    }
    let shield_id = blessing_shield_id(ctx.source_index);
    ctx.team_actors
        .iter()
        .filter(|recipient| recipient.hp > 0)
        .flat_map(|recipient| &recipient.shields)
        .find(|shield| {
            shield.id == shield_id && shield.remaining_hp > 0 && shield.expires_at_us > ctx.time_us
        })
        .map(|shield| shield.expires_at_us)
}

pub(crate) fn recipient_modifiers(
    ctx: &crate::runtime_api::RecipientContext<'_>,
    value: &mut crate::runtime_api::HitModifiers,
) -> Result<(), String> {
    if ctx
        .packet
        .is_some_and(|p| p.element == Some(crate::simulation::metadata::DamageElement::Incantation))
        && r6_blessing_until(ctx).is_some()
    {
        value.damage_bonus = value.damage_bonus.add(R6_INCANTATION_BONUS)?;
    }
    Ok(())
}

pub(crate) fn observe_effects(
    ctx: &mut crate::runtime_api::inspection::EffectInspection<'_>,
) -> Result<(), String> {
    if let Some(until) = r6_blessing_until(&ctx.recipient_context()) {
        ctx.add(
            "adler.r6_blessing",
            ntesim_core::buffs::dispatch::BuffRecipient::TeamAll,
            &[(
                "damage_bonus:ECharacterElementType::CHARACTER_ELEMENT_TYPE_INCANTATION",
                R6_INCANTATION_BONUS,
            )],
            Some((ntesim_core::kernel::timing::ClockDomain::World, until)),
        )?;
    }
    Ok(())
}

#[cfg(test)]
pub(crate) fn r6_incantation_bonus_active(
    request: &crate::simulation::GameScenarioRequest,
    state: &crate::simulation::state::GameSimulatorState,
    now_us: u64,
    packet: &crate::simulation::metadata::PacketMetadata,
) -> bool {
    let mut value = crate::runtime_api::HitModifiers::new(ExactFraction::default()).unwrap();
    for (source_index, source_config) in request.actors.iter().enumerate() {
        if source_config.character_id == "character:1033" {
            recipient_modifiers(
                &crate::runtime_api::RecipientContext {
                    source_index,
                    source_config,
                    source_actor: &state.actors[source_index],
                    team_actors: &state.actors,
                    time_us: now_us,
                    target_count: state.living_target_count(),
                    packet: Some(packet),
                },
                &mut value,
            )
            .unwrap();
        }
    }
    !value.damage_bonus.is_zero()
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

    let source_timing = ctx.request.uses_source_timing();
    let (launch_time_us, rebound_time_us) = if source_timing {
        ctx.actor.switch_action_locked_until_us = timing::arrival(ctx, timing::BURST_SWAP)?;
        ctx.cancel_primary_delivery()?;
        (
            timing::arrival(ctx, timing::BURST_LAUNCH)?,
            timing::arrival(ctx, timing::BURST_REBOUND)?,
        )
    } else {
        (ctx.hit_time_us, ctx.hit_time_us)
    };

    let targets: Vec<_> = ctx
        .targets
        .iter()
        .enumerate()
        .filter_map(|(index, target)| (target.hp_current > 0).then_some(index))
        .collect();
    for strike in 0..5 {
        for &target in &targets {
            if source_timing || strike != 0 || target != ctx.target_index {
                ctx.schedule_native_child_packet(packet, target, launch_time_us)?;
            }
        }
    }
    if let [target] = targets.as_slice() {
        for _ in 0..5 {
            ctx.schedule_native_child_packet(rebound, *target, rebound_time_us)?;
        }
    }
    if ctx.config.awakening.has_effect(5) {
        crate::runtime_api::increment_sequence(ctx.sequence)?;
        let event = ScheduledGameEvent {
            time_us: if source_timing {
                rebound_time_us
            } else {
                ctx.time_us
            },
            priority: CausalPriority::ProcCallback,
            seq: *ctx.sequence,
            data: GameEventData::Content(crate::callbacks::ContentEvent::AdlerA5EnergyGrant {
                actor_index: ctx.actor_index,
            }),
        };
        if source_timing {
            ctx.queue.push_on(
                crate::simulation::timer_policy::action(ctx.actor_index, ctx.command_index, false),
                event,
            );
        } else {
            ctx.queue.push(event);
        }
    }
    if ctx.config.awakening.has_effect(1) && source_timing {
        crate::runtime_api::increment_sequence(ctx.sequence)?;
        ctx.queue.push_on(
            crate::simulation::timer_policy::action(ctx.actor_index, ctx.command_index, false),
            ScheduledGameEvent {
                time_us: rebound_time_us,
                priority: CausalPriority::ProcCallback,
                seq: *ctx.sequence,
                data: GameEventData::Content(crate::callbacks::ContentEvent::AdlerA1KarmaGrant {
                    actor_index: ctx.actor_index,
                }),
            },
        );
    } else if ctx.config.awakening.has_effect(1) {
        ctx.actor.character.adler_mut()?.karma_stacks = 20;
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
    super::SUPPORT.scope_explicit_cast(ctx)?;
    match (ability_id, effect) {
        (SKILL, _) => on_skill_cast(ctx),
        ("GA_Adler_Melee", Some(timing::AIM)) => ctx.set_primary_timing(52_044, 500_000),
        _ => on_burst_cast(ctx),
    }
}

fn on_normal_cast(ctx: &mut CastContext<'_>) -> Result<(), String> {
    const PACKETS: [&[&str]; 5] = [
        &["GE_Player_Adler_Melee1_Damage"],
        &["GE_Player_Adler_Melee2_Damage"],
        &["GE_Player_Adler_Melee3_Damage"; 2],
        &[
            "GE_Player_Adler_Melee4_1_Damage",
            "GE_Player_Adler_Melee4_2_Damage",
            "GE_Player_Adler_Melee4_3_Damage",
        ],
        &["GE_Player_Adler_Melee5_Damage"],
    ];
    let state = ctx.actor.character.adler_mut()?;
    let stage = crate::characters::normal::after_gap(
        state.normal_stage,
        state.normal_started_us,
        ctx.time_us,
    );
    state.normal_stage = (stage + 1) % 5;
    state.normal_started_us = Some(ctx.time_us);
    let contacts = timing::NORMAL_CONTACTS[stage];
    let source_timing = ctx.request.uses_source_timing();
    if source_timing {
        ctx.set_primary_timing(contacts[0], timing::NORMAL_RECOVERY[stage])?;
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
        let time_us = if source_timing {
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
    if ctx.ability_id != SKILL {
        return Ok(bonus);
    }
    let skill_bonus_stacks = if ctx.damage_effect_id == SKILL_DOT {
        state
            .skill_trains
            .get(&ctx.target_index)
            .filter(|train| train.snapshot.command_index == ctx.command_index)
            .map(|train| train.snapshot.karma)
    } else {
        ctx.packet_group_id
            .and_then(|group| state.skill_karma_by_group.get(group).copied())
    }
    .unwrap_or_default();
    if skill_bonus_stacks > 0 {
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
    granter_index: usize,
    new_active_actor: usize,
) -> Result<(), String> {
    if ctx.state.actors[new_active_actor].hp == 0 || ctx.state.actors[granter_index].hp == 0 {
        return Ok(());
    }
    let now_us = ctx.state.current_time_us;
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
    Ok(())
}

#[derive(Clone, Debug)]
pub(crate) struct Attachment {
    snapshot: std::sync::Arc<CastSnapshot>,
    // A spread can change the snapshot without restarting this recipient's clock.
    generation: u64,
    started_world_us: u64,
    pub(super) deadline_us: u64,
    tick_pending: bool,
}

impl Attachment {
    fn schedule(
        &mut self,
        queue: &mut EventQueue,
        sequence: &mut u64,
        target_index: usize,
        time_us: u64,
    ) -> Result<(), String> {
        crate::runtime_api::increment_sequence(sequence)?;
        let tick = SkillTick {
            actor_index: self.snapshot.actor_index,
            target_index,
            generation: self.generation,
        };
        queue.push(ScheduledGameEvent {
            time_us,
            priority: CausalPriority::BuffTickOrExpiry,
            seq: *sequence,
            data: GameEventData::Content(crate::callbacks::ContentEvent::AdlerSkillTick(tick)),
        });
        self.tick_pending = true;
        Ok(())
    }
}

pub(super) fn clear_trains(
    actor: &mut crate::simulation::state::ActorRuntime,
    owner: usize,
    queue: &mut EventQueue,
) -> Result<(), String> {
    use crate::callbacks::ContentEvent;
    actor.character.adler_mut()?.skill_trains.clear();
    queue.retain_raw(|_, event| match &event.data {
        GameEventData::Content(ContentEvent::AdlerSkillTick(tick)) => tick.actor_index != owner,
        GameEventData::Content(ContentEvent::AdlerSkillMarker(SkillMarker {
            actor_index,
            effect: MarkerEffect::InstallTrain(_),
            ..
        })) => *actor_index != owner,
        _ => true,
    });
    Ok(())
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct SkillTick {
    actor_index: usize,
    target_index: usize,
    generation: u64,
}

pub(crate) fn skill_tick(
    ctx: &mut crate::runtime_api::CallbackContext<'_>,
    tick: SkillTick,
) -> Result<(), String> {
    let SkillTick {
        actor_index,
        target_index,
        generation,
    } = tick;
    let actor = &mut ctx.state.actors[actor_index];
    if actor.hp == 0 {
        return Ok(());
    }
    let state = actor.character.adler_mut()?;
    if ctx.state.targets[target_index].hp_current == 0 {
        state.skill_trains.remove(&target_index);
        return Ok(());
    }
    let Some(attachment) = state
        .skill_trains
        .get_mut(&target_index)
        .filter(|active| active.generation == generation)
    else {
        return Ok(());
    };
    attachment.tick_pending = false;
    let train = &attachment.snapshot;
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
    if next_tick_us <= attachment.deadline_us {
        attachment.schedule(ctx.queue, ctx.sequence, target_index, next_tick_us)?;
    }
    Ok(())
}

pub(super) fn spread_source(
    actor: &crate::simulation::state::ActorRuntime,
    target: usize,
    now: u64,
) -> Option<&Attachment> {
    let crate::characters::RuntimeState::Adler(state) = &actor.character else {
        return None;
    };
    state
        .skill_trains
        .get(&target)
        .filter(|active| actor.hp > 0 && now < active.deadline_us)
}

pub(crate) fn spread_train(
    ctx: &mut crate::runtime_api::CallbackContext<'_>,
    mut donor: Attachment,
) -> Result<(), String> {
    let now = ctx.state.current_time_us;
    let world = ctx.state.mode_clock.relative_us();
    let end = now
        .checked_add(super::values::SKILL_TRAIN_DURATION_US)
        .ok_or("Adler spread expiry overflow")?;
    let state = ctx.state.actors[donor.snapshot.actor_index]
        .character
        .adler_mut()?;
    let interval = super::values::SKILL_TICK_INTERVAL_US;
    donor.deadline_us = end;
    donor.tick_pending = false;
    for (target_index, target) in ctx.state.targets.iter().enumerate() {
        if target.hp_current == 0 {
            continue;
        }
        let attachment = state
            .skill_trains
            .entry(target_index)
            .or_insert_with(|| donor.clone());
        if attachment.deadline_us <= now {
            *attachment = donor.clone();
        } else {
            attachment.snapshot.clone_from(&donor.snapshot);
            attachment.deadline_us = end;
        }
        if attachment.tick_pending {
            continue;
        }
        // A live recipient can be between its final tick and expiry.
        // Resume its own phase even when the donor came from another cast.
        let phase = world
            .checked_sub(attachment.started_world_us)
            .ok_or("Adler spread time underflow")?
            % interval;
        let next_tick = now
            .checked_add(interval - phase)
            .ok_or("Adler spread tick overflow")?;
        attachment.schedule(ctx.queue, ctx.sequence, target_index, next_tick)?;
    }
    Ok(())
}

pub(crate) fn attached_dot_stacks(
    actor: &crate::simulation::state::ActorRuntime,
    target: usize,
    now: u64,
) -> u32 {
    u32::from(spread_source(actor, target, now).is_some())
}
