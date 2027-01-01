use super::config::GearProcConfig;
use super::source_stats;
use crate::runtime_api::CastContext;
use std::borrow::Cow;

pub(crate) fn needs_successful_skill_finish(config: &crate::simulation::GameActorConfig) -> bool {
    config.gear_procs.iter().any(|proc| {
        matches!(
            proc,
            GearProcConfig::GoldWool { .. }
                | GearProcConfig::NorosAtk { .. }
                | GearProcConfig::WorldrainDamage { .. }
                | GearProcConfig::CrowbarBreak { .. }
                | GearProcConfig::ShadowCreedAtk { .. }
        )
    })
}

pub(crate) fn on_successful_skill_finish(
    ctx: &mut crate::runtime_api::CallbackContext<'_>,
    owner: usize,
) -> Result<(), String> {
    crate::weapons::gold_wool::on_skill_finish(ctx, owner)?;
    crate::weapons::noros::on_skill_finish(ctx, owner)?;
    let config = &ctx.request.actors[owner];
    if ctx.state.actors[owner].hp > 0
        && crate::registry::skill_gear_trigger_on_finish(ctx.request, config)
    {
        let now = ctx.state.mode_clock.relative_us();
        crate::weapons::worldrain::grant(config, &mut ctx.state.buffs, owner, now)?;
        crate::weapons::crowbar::grant(config, &mut ctx.state.buffs, owner, now)?;
    }
    crate::sets::shadow_creed::on_skill_finish(ctx, owner)
}

pub(crate) fn on_switch(
    ctx: &mut crate::runtime_api::CallbackContext<'_>,
    previous_actor: usize,
) -> Result<(), String> {
    crate::weapons::spider::on_switch(ctx, previous_actor);
    crate::weapons::motor_candy::on_switch(ctx, previous_actor)?;
    crate::weapons::bit_game::on_switch(ctx, previous_actor)
}

pub(crate) fn on_healing(
    ctx: &mut crate::runtime_api::CallbackContext<'_>,
    source: usize,
    recipient: usize,
    gross: u64,
) -> Result<(), String> {
    crate::weapons::wrong_gate::on_healing(ctx, source, recipient, gross)
}

/// Only the participant's own effects can influence the triggering impact.
/// Team listeners run once on the resolved reaction below.
pub(crate) fn apply_participant_effects(
    request: &crate::simulation::GameScenarioRequest,
    actor_index: usize,
    time_us: u64,
    reaction: &ntesim_data::reaction_values::ReactionResult,
    buffs: &mut Cow<'_, ntesim_core::buffs::dispatch::BuffManager>,
) -> Result<bool, String> {
    crate::sets::diabolos::on_reaction_participation(request, actor_index, time_us, reaction, buffs)
}

pub(crate) fn on_reaction_participation(
    ctx: &mut crate::runtime_api::CallbackContext<'_>,
    participants: [usize; 2],
    reaction: &ntesim_data::reaction_values::ReactionResult,
) -> Result<(), String> {
    if participants[0] == participants[1]
        || participants
            .iter()
            .any(|index| ctx.state.actors[*index].hp == 0)
    {
        return Ok(());
    }
    // Prepare participant and team-listener effects before publishing any state.
    let mut buffs = Cow::Borrowed(&ctx.state.buffs);
    let mut receipts = Vec::new();
    for actor_index in 0..ctx.state.actors.len() {
        if ctx.state.actors[actor_index].hp == 0 {
            continue;
        }
        let participant_triggered = participants.contains(&actor_index)
            && apply_participant_effects(
                ctx.request,
                actor_index,
                ctx.state.mode_clock.relative_us(),
                reaction,
                &mut buffs,
            )?;
        let team_triggered = crate::sets::street_boxer::on_team_reaction(
            ctx.request,
            actor_index,
            ctx.state.mode_clock.relative_us(),
            reaction,
            &mut buffs,
        )?;
        if (participant_triggered || team_triggered) && ctx.trace.detailed() {
            receipts.push(crate::simulation::GameEventReceipt {
                time_us: ctx.state.current_time_us,
                phase: "ReactionOrBreak".into(),
                event_kind: "reaction_equipment_window".into(),
                active_actor: ctx.state.active_actor_index,
                hit_index: None,
                from_actor: None,
                to_actor: Some(actor_index),
                energy_change: None,
                energy_fanout: None,
                data: Some(crate::simulation::GameEventPayload {
                    reaction: Some(format!("{reaction:?}")),
                    ..Default::default()
                }),
            });
        }
    }
    if let Cow::Owned(buffs) = buffs {
        ctx.state.buffs = buffs;
    }
    ctx.trace.extend_details(receipts);
    Ok(())
}

pub(crate) fn schedule_cast_buff(
    ctx: &mut CastContext<'_>,
    event: crate::callbacks::ContentEvent,
) -> Result<(), String> {
    crate::runtime_api::increment_sequence(ctx.sequence)?;
    ctx.queue
        .push(crate::simulation::events::ScheduledGameEvent {
            time_us: ctx.time_us,
            priority: ntesim_core::execution::CausalPriority::BuffTickOrExpiry,
            seq: *ctx.sequence,
            data: crate::simulation::events::GameEventData::Content(event),
        });
    Ok(())
}

pub(crate) fn on_cast(ctx: &mut CastContext<'_>) -> Result<(), String> {
    let defer_skill = ctx.action_metadata.input_role
        == Some(crate::simulation::metadata::InputActionRole::RedirectSkill)
        && crate::registry::skill_gear_trigger_on_finish(ctx.request, ctx.config);
    dispatch_cast(ctx, defer_skill)
}

pub(crate) fn on_research_cast(ctx: &mut CastContext<'_>) -> Result<(), String> {
    // Authored packets bypass the character kit, so no SkillFinish can follow.
    dispatch_cast(ctx, false)
}

fn dispatch_cast(ctx: &mut CastContext<'_>, defer_skill: bool) -> Result<(), String> {
    crate::sets::hp_suit::on_cast(ctx)?;
    crate::weapons::be_happy::on_cast(ctx)?;
    crate::weapons::nakupeda::on_cast(ctx)?;
    if !defer_skill {
        crate::weapons::noros::on_cast(ctx)?;
    }
    crate::weapons::bopu::on_cast(ctx)?;
    if !defer_skill {
        crate::weapons::gold_wool::on_cast(ctx)?;
    }
    crate::weapons::motor_candy::on_cast(ctx)?;
    if !defer_skill {
        crate::sets::shadow_creed::on_cast(ctx)?;
    }
    crate::sets::lost_radiance::on_cast(ctx)?;
    crate::weapons::knight_candy::on_cast(ctx)?;
    crate::weapons::oraora::on_cast(ctx)?;
    crate::weapons::boxing_candy::on_cast(ctx)?;
    crate::weapons::paper_plane::on_cast(ctx)?;
    if !defer_skill {
        crate::weapons::worldrain::on_cast(ctx)?;
    }
    crate::weapons::prokaryon::on_cast(ctx)?;
    crate::weapons::appliance::on_cast(ctx)?;
    crate::weapons::blast_candy::on_cast(ctx)?;
    crate::weapons::twinbirds::on_cast(ctx)?;
    crate::weapons::eternal_waltz::on_cast(ctx)?;
    crate::weapons::castle::on_cast(ctx)?;
    crate::weapons::raging_flames::on_cast(ctx)?;
    crate::weapons::far_side_moon::on_cast(ctx)?;
    crate::weapons::lunarphase::on_cast(ctx)?;
    crate::weapons::forgotten::on_cast(ctx)?;
    crate::weapons::koinobori::on_cast(ctx)?;
    crate::weapons::wrong_gate::on_cast(ctx)?;
    crate::weapons::marching_beyond_time::on_cast(ctx)?;
    crate::weapons::spider::on_cast(ctx)?;
    crate::weapons::mind_royale::cast::on_cast(ctx)?;
    crate::weapons::good_boy::cast::on_cast(ctx)?;
    crate::weapons::butterfly::on_cast(ctx)?;
    crate::weapons::kite::on_cast(ctx)?;
    if !defer_skill {
        crate::weapons::crowbar::on_cast(ctx)?;
    }
    crate::weapons::thief_candy::on_cast(ctx)?;
    crate::weapons::rose::on_cast(ctx)?;
    crate::weapons::tiger_tally::on_cast(ctx)?;
    crate::weapons::echoes_on_hold::on_cast(ctx)?;
    crate::sets::speedy_hedgehog::on_cast(ctx)?;
    Ok(())
}

pub(super) type DamageEffect = fn(
    &crate::runtime_api::DamageContext<'_>,
    &crate::simulation::metadata::PacketMetadata,
    crate::runtime_api::HitModifiers,
) -> Result<crate::runtime_api::HitModifiers, String>;

/// Select handlers once, in settlement order. Each handler still reads live
/// state and applies its own stacking, eligibility and packet checks.
pub(super) fn damage_effects(config: &crate::simulation::GameActorConfig) -> Box<[DamageEffect]> {
    use crate::{sets, weapons};
    let mut effects: Vec<DamageEffect> = Vec::new();
    macro_rules! equipped {
        ($proc:ident, config, $handler:path) => {
            equipped!($proc, |ctx, packet, value| $handler(
                ctx.config, packet, value
            ));
        };
        ($proc:ident, context, $handler:path) => {
            equipped!($proc, |ctx, _, value| $handler(ctx, value));
        };
        ($proc:ident, $handler:expr) => {
            if config
                .gear_procs
                .iter()
                .any(|proc| matches!(proc, GearProcConfig::$proc { .. }))
            {
                effects.push($handler);
            }
        };
    }

    // Buff and runtime-state readers remain unconditional, including effects
    // provided by a different actor.
    equipped!(PaperPlaneDamage, config, weapons::paper_plane::damage_bonus);
    equipped!(WorldrainDamage, config, weapons::worldrain::damage_bonus);
    equipped!(GoldWool, config, weapons::gold_wool::damage_bonus);
    equipped!(ProkaryonDamage, config, weapons::prokaryon::damage_bonus);
    equipped!(ApplianceDamage, config, weapons::appliance::damage_bonus);
    equipped!(Twinbirds, config, weapons::twinbirds::damage_bonus);
    equipped!(RagingFlames, weapons::raging_flames::damage_bonus);
    equipped!(FarSideMoon, weapons::far_side_moon::damage_bonus);
    equipped!(OraoraBasicAttackDamage, weapons::oraora::damage_bonus);
    equipped!(LonePawn, config, weapons::lone_pawn::damage_bonus);
    equipped!(Moon, config, weapons::moon::damage_bonus);
    equipped!(
        BoxingCandyDamage,
        context,
        weapons::boxing_candy::damage_bonus
    );
    equipped!(ForgottenHpStats, context, weapons::forgotten::hit_modifiers);
    equipped!(KoinoboriStats, context, weapons::koinobori::hit_modifiers);
    equipped!(GoldRecord, weapons::gold_record::hit_modifiers);
    effects.push(weapons::marching_beyond_time::damage_bonus);
    equipped!(ButterflyDamage, weapons::butterfly::damage_bonus);
    equipped!(MamenFons, weapons::mamen::damage_bonus);
    equipped!(KiteAtk, weapons::kite::damage_bonus);
    equipped!(WhaleAtk, weapons::whale::damage_bonus);
    equipped!(JiaojuanBreak, weapons::jiaojuan::damage_bonus);
    equipped!(YaodaoParry, weapons::yaodao::damage_bonus);
    equipped!(PoliceRatBoss, weapons::police_rat::damage_bonus);
    equipped!(RoseThorn, weapons::rose::damage_bonus);
    equipped!(TigerTallyAtk, weapons::tiger_tally::damage_bonus);
    effects.push(weapons::black_book::damage_bonus);
    equipped!(DottedHorizon, weapons::dotted_horizon::damage_bonus);
    effects.push(weapons::echoes_on_hold::damage_bonus);
    equipped!(DevilsBloodDamage, context, sets::devils_blood::damage_bonus);
    equipped!(DiabolosChaosIgnore, sets::diabolos::damage_bonus);
    equipped!(BitGame, weapons::bit_game::damage_bonus);
    effects.into()
}

pub(crate) fn damage_bonus(
    ctx: &crate::runtime_api::DamageContext<'_>,
    packet: &crate::simulation::metadata::PacketMetadata,
    modifiers: crate::runtime_api::HitModifiers,
) -> Result<crate::runtime_api::HitModifiers, String> {
    let mut modifiers = modifiers.add_atk_percent(source_stats::atk_percent(
        ctx.config,
        ctx.actor,
        ctx.buffs,
        ctx.actor_index,
        ctx.time_us,
        ctx.team_has_three_elements,
    )?)?;
    for effect in ctx.actor.equipment.prepared.damage_effects.iter() {
        modifiers = effect(ctx, packet, modifiers)?;
    }
    Ok(modifiers)
}

pub(crate) fn observe_team_admission(
    request: &crate::simulation::GameScenarioRequest,
    state: &mut crate::simulation::state::GameSimulatorState,
    actor_index: usize,
    command_index: usize,
    action: &crate::simulation::metadata::ActionMetadata,
) -> Result<(), String> {
    crate::weapons::marching_beyond_time::observe_team_admission(
        request,
        state,
        actor_index,
        action.input_role,
    )?;
    crate::weapons::black_book::observe_team_admission(
        request,
        state,
        actor_index,
        command_index,
        action,
    )
}

pub(crate) fn on_target_break_damage(
    ctx: &mut crate::runtime_api::CallbackContext<'_>,
    target_index: usize,
) -> Result<(), String> {
    crate::weapons::black_book::on_target_break_damage(ctx, target_index)
}

pub(crate) fn crit_rate_bonus(
    config: &crate::simulation::GameActorConfig,
    buffs: &impl crate::runtime_api::BuffStatsView,
) -> Result<crate::simulation::ExactFraction, String> {
    weapon_crit_rate_bonus(config)?.add(crate::sets::street_boxer::crit_rate_bonus(config, buffs)?)
}

pub(super) fn weapon_crit_rate_bonus(
    config: &crate::simulation::GameActorConfig,
) -> Result<crate::simulation::ExactFraction, String> {
    use crate::simulation::ExactFraction;
    let mut total = ExactFraction::new(0, 1)?;
    for proc in &config.gear_procs {
        if let GearProcConfig::DemonBlade {
            crit_rate_bonus, ..
        }
        | GearProcConfig::FarSideMoon {
            crit_rate_bonus, ..
        }
        | GearProcConfig::LonePawn {
            crit_rate_bonus, ..
        } = proc
        {
            total = total.add(ExactFraction::from_ratio(*crit_rate_bonus)?)?;
        }
    }
    Ok(total)
}

pub(crate) fn on_hit(
    ctx: &mut CastContext<'_>,
    critical: bool,
    target_index: usize,
) -> Result<(), String> {
    crate::weapons::rose::on_hit(ctx)?;
    crate::weapons::knight_candy::on_hit(ctx, critical)?;
    crate::weapons::oraora::on_hit(ctx)?;
    crate::weapons::demon_blade::on_hit(ctx)?;
    crate::weapons::lone_pawn::on_hit(ctx)?;
    crate::weapons::moon::on_hit(ctx)?;
    crate::weapons::spider::on_hit(ctx)?;
    crate::weapons::bit_game::on_hit(ctx)?;
    crate::weapons::nest_bird::on_hit(ctx, target_index)?;
    crate::weapons::yaodao::on_hit(ctx)
}

/// Only wearer effects that need no native skill category or action admission.
pub(crate) fn on_reaction_hit(ctx: &mut CastContext<'_>, critical: bool) -> Result<(), String> {
    crate::weapons::rose::on_hit(ctx)?;
    crate::weapons::knight_candy::on_hit(ctx, critical)?;
    crate::weapons::demon_blade::on_hit(ctx)?;
    crate::weapons::lone_pawn::on_hit(ctx)?;
    crate::weapons::bit_game::on_hit(ctx)
}

pub(crate) fn on_hp_loss_hit(
    ctx: &mut CastContext<'_>,
    packet_group_id: Option<&str>,
) -> Result<(), String> {
    crate::sets::quiet_manor::on_hit(ctx)?;
    crate::weapons::gold_record::on_hit(ctx)?;
    crate::weapons::dotted_horizon::on_hp_loss_hit(ctx)?;
    crate::weapons::echoes_on_hold::on_hp_loss_hit(ctx, packet_group_id)
}

pub(crate) fn on_control_attempt(
    ctx: &mut CastContext<'_>,
    kind: crate::simulation::GameControlKind,
) -> Result<(), String> {
    crate::weapons::good_boy::on_control_attempt(ctx, kind)
}

pub(crate) fn on_broken_target_hit(
    ctx: &mut crate::runtime_api::CallbackContext<'_>,
    actor_index: usize,
    target_index: usize,
) -> Result<(), String> {
    crate::weapons::rose::on_broken_target_hit(ctx, actor_index, target_index)
}

pub(crate) fn on_team_hit(
    ctx: &mut crate::runtime_api::CallbackContext<'_>,
    actor_index: usize,
    packet: &crate::simulation::metadata::PacketMetadata,
    callback_time_us: u64,
) -> Result<(), String> {
    crate::sets::crimson::on_team_hit(ctx, actor_index, packet, callback_time_us)?;
    crate::sets::fireflies::hit::on_team_hit(ctx, actor_index, packet, callback_time_us)
}

pub(crate) fn on_damage_received(
    ctx: &mut crate::runtime_api::CallbackContext<'_>,
    actor_index: usize,
    actual_hp_loss: u64,
) -> Result<(), String> {
    crate::weapons::bittercake::on_damage_received(ctx, actor_index, actual_hp_loss)?;
    crate::sets::hp_suit::on_damage_received(ctx, actor_index, actual_hp_loss)
}

pub(crate) fn on_target_defeated(
    ctx: &mut crate::runtime_api::CallbackContext<'_>,
    actor_index: usize,
    target_index: usize,
) -> Result<(), String> {
    crate::weapons::be_happy::on_target_defeated(ctx, actor_index, target_index)?;
    crate::weapons::whale::on_target_defeated(ctx, actor_index, target_index)?;
    crate::weapons::rishi::on_target_defeated(ctx, actor_index, target_index)
}
