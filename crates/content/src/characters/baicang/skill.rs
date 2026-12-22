use crate::callbacks::ContentEvent;
use crate::runtime_api::CastContext;
use crate::simulation::events::{GameEventData, ScheduledGameEvent};
use ntesim_core::execution::CausalPriority;

fn handle_domain_cast(
    ctx: &mut CastContext<'_>,
    ability_id: &str,
    awakenings: &ntesim_data::AwakeningSelection,
) -> Result<(), String> {
    if ctx
        .packet_metadata
        .map(|packet| packet.damage_effect_id.as_str())
        != super::primary_packet(ability_id)
    {
        return Err("Baicang domain requires the native Ultimate primary packet".into());
    }
    let duration_us =
        super::buff_duration(awakenings, ability_id).ok_or("Baicang domain duration missing")?;
    let field_start = {
        ctx.time_us
            .checked_add(2_664_744)
            .ok_or("Baicang field start overflow")?
    };
    {
        super::timing::primary(ctx, 2_665_367, 2_871_112)?;
    }
    let baicang = ctx.actor.character.baicang_mut()?;
    baicang.domain_until_us = ctx
        .time_us
        .checked_add(field_start - ctx.time_us)
        .ok_or("Baicang field start overflow")?
        .checked_add(duration_us)
        .ok_or("Baicang domain deadline overflow")?;
    baicang.domain_generation = baicang
        .domain_generation
        .checked_add(1)
        .ok_or("Baicang domain generation overflow")?;
    let generation = baicang.domain_generation;
    let end_time_us = baicang.domain_until_us;
    let interval_us = super::DOMAIN_TICK_INTERVAL_US;

    baicang.fatal_hit_armed = true;
    baicang.domain_start_us = field_start;

    let coordinate: u32 = match ctx.request.actions.get(ctx.command_index) {
        Some(crate::simulation::GameActionCommand::InvokeAbility { array_index, .. }) => {
            (*array_index)
                .try_into()
                .map_err(|_| "Baicang domain coordinate exceeds u32")?
        }
        _ => return Err("Baicang domain requires an admitted native Burst coordinate".into()),
    };
    let coeff = crate::build::resolve_native_packet_coefficient(
        ntesim_data::skill_levels::frozen::tables(),
        &crate::build::PacketCoefficientRequest {
            content_id: &ctx.request.content_id,
            character_id: &ctx.config.character_id,
            ability_id,
            damage_effect_id: "GE_Player_Cang_UltraSkill_Damage",
            array_index: coordinate,
            research_metadata: None,
        },
    )?;
    let atk_rate = coeff.rate;
    let scaling_stat = coeff.scaling_stat;
    let metadata = ctx.child_packet_metadata("GE_Player_Cang_UltraSkill_Damage")?;
    let first_tick_us = field_start
        .checked_add(interval_us)
        .ok_or("Baicang first domain tick overflow")?;
    if first_tick_us <= end_time_us {
        crate::runtime_api::increment_sequence(ctx.sequence)?;
        ctx.queue.push(ScheduledGameEvent {
            time_us: first_tick_us,
            priority: CausalPriority::BuffTickOrExpiry,
            seq: *ctx.sequence,
            data: GameEventData::Content(ContentEvent::BaicangDomainTick {
                actor_index: ctx.actor_index,
                target_index: ctx.target_index,
                command_index: ctx.command_index,
                generation,
                end_time_us,
                interval_us,
                ability_id: ability_id.to_owned(),
                damage_effect_id: "GE_Player_Cang_UltraSkill_Damage".into(),
                atk_rate,
                scaling_stat,
                metadata: std::sync::Arc::new(metadata),
            }),
        });
    }

    crate::runtime_api::increment_sequence(ctx.sequence)?;
    ctx.queue.push(ScheduledGameEvent {
        time_us: end_time_us,
        priority: CausalPriority::SettlementAndDeath,
        seq: *ctx.sequence,
        data: GameEventData::Content(ContentEvent::BaicangDomainEnd {
            actor_index: ctx.actor_index,
            generation,
            fatal_debt: 0,
        }),
    });

    if ctx.request.targets.len() > 1 {
        ctx.scope_primary_capped_aoe_group(
            "GE_Player_Cang_UltraSkill2_Damage",
            super::timing::SKILL_TARGET_CAP,
        )?;
    }

    {
        crate::runtime_api::increment_sequence(ctx.sequence)?;
        ctx.queue.push(ScheduledGameEvent {
            time_us: field_start,
            priority: CausalPriority::BuffTickOrExpiry,
            seq: *ctx.sequence,
            data: GameEventData::Content(ContentEvent::BaicangFieldWords {
                actor_index: ctx.actor_index,
                command_index: ctx.command_index,
                generation,
                array_index: coordinate,
            }),
        });
    }

    Ok(())
}

fn handle_melee_cast(ctx: &mut CastContext<'_>) -> Result<(), String> {
    if super::etd::on_cast(ctx)? {
        return Ok(());
    }
    if super::branches::on_cast(ctx)? {
        return Ok(());
    }
    if super::plunge::on_cast(ctx)? {
        return Ok(());
    }
    if super::riposte::on_cast(ctx)? {
        return Ok(());
    }
    if ctx
        .packet_metadata
        .map(|packet| packet.damage_effect_id.as_str())
        != super::primary_packet("GA_Cang_Melee")
    {
        return Err(
            "Baicang normal chain requires the modeled first packet as its admitted input".into(),
        );
    }
    let state = ctx.actor.character.baicang_mut()?;
    let stage = next_normal_stage(state, ctx.time_us);
    state.normal_stage = (stage + 1) % 5;
    state.normal_started_us = Some({
        ctx.time_us
            .saturating_add(super::timing::NORMAL_RECOVERY[stage])
    });
    let packet = [
        "GE_Player_Cang_Melee1_Damage",
        "GE_Player_Cang_Melee2_Damage",
        "GE_Player_Cang_Melee3_Damage",
        "GE_Player_Cang_Melee4_Damage",
        "GE_Player_Cang_Melee5_Damage",
    ][stage];
    if stage != 0 {
        ctx.replace_native_primary_packet(packet)?;
    }
    {
        super::timing::normal(ctx, stage, packet)?;
        {
            ctx.actor.character.baicang_mut()?.normal_started_us = Some(ctx.actor.locked_until_us);
        }
    }

    Ok(())
}

pub(crate) fn next_normal_stage(state: &super::awakenings::State, now: u64) -> usize {
    if let Some((start, end, stage)) = super::clock::branch_continuation(state)
        && (start..end).contains(&now)
    {
        return stage;
    }
    crate::characters::normal::after_gap(state.normal_stage, state.normal_started_us, now)
}

fn handle_skill_cast(ctx: &mut CastContext<'_>) -> Result<(), String> {
    let (derived_stage, is_derived_active) = {
        let state = ctx.actor.character.baicang_mut()?;
        (
            state.derived_skill_stage,
            state.derived_skill_stage_expires_at_us > ctx.time_us,
        )
    };

    if is_derived_active && derived_stage == 3 {
        ctx.replace_native_primary_packet("GE_Player_Cang_SkillA_Damage")?;
        super::timing::primary(ctx, 216_575, 974_591)?;
        let t2 = ctx.hit_time_us.saturating_add(6);
        ctx.schedule_native_child_packet("GE_Player_Cang_SkillA_Damage2", ctx.target_index, t2)?;
        let t3 = ctx.hit_time_us.saturating_add(109);
        ctx.schedule_native_child_packet("GE_Player_Cang_SkillA_Damage2", ctx.target_index, t3)?;
        let exp_t = ctx.hit_time_us.saturating_add(300_000);
        ctx.schedule_native_child_packet("GE_Player_Cang_SkillA_Damage1", ctx.target_index, exp_t)?;
    } else if is_derived_active && derived_stage == 2 {
        ctx.replace_native_primary_packet("GE_Player_Cang_SkillB_Damage")?;
        super::timing::primary(ctx, 666_652, 971_565)?;
        ctx.scope_primary_capped_aoe_group(
            "GE_Player_Cang_SkillB_Damage",
            super::timing::SKILL_TARGET_CAP,
        )?;
    } else {
        super::timing::primary(ctx, 668_070, 961_682)?;
        ctx.scope_primary_capped_aoe_group(
            "GE_Player_Cang_Skill_Damage",
            super::timing::SKILL_TARGET_CAP,
        )?;
    }

    {
        ctx.actor.ability_cooldowns.insert(
            "GA_Cang_Skill".into(),
            ctx.time_us.saturating_add(14_000_000),
        );
        let state = ctx.actor.character.baicang_mut()?;
        state.derived_skill_stage = 0;
        if ctx.config.awakening.has_effect(1) {
            state
                .skill_stacks_by_command
                .insert(ctx.command_index, state.a1_silence_stacks);
            state.a1_silence_stacks = 0;
        }

        let credits = state.a1_objurgate_credits;
        state.a1_objurgate_credits = 0;
        if credits > 0 {
            let reduction_us = (credits as u64) * 4_000_000;
            if let Some(cd) = ctx.actor.ability_cooldowns.get("GA_Cang_Skill").copied() {
                ctx.actor.ability_cooldowns.insert(
                    "GA_Cang_Skill".into(),
                    cd.saturating_sub(reduction_us).max(ctx.time_us),
                );
            }
        }
    }

    Ok(())
}

pub(crate) fn on_cast(ctx: &mut CastContext<'_>) -> Result<(), String> {
    let actor_config = ctx.config;
    let ability_id = ctx.ability_id;

    if actor_config.character_id != "character:1023" {
        return Ok(());
    }

    if ability_id == "GA_Cang_Skill" {
        super::cancel::drop_unreleased_direct_hits(
            ctx.actor,
            ctx.queue,
            ctx.actor_index,
            ctx.time_us,
        );
    }
    super::entry_jump::on_cast(ctx)?;

    let awakenings = &actor_config.awakening;

    if ability_id == "GA_Cang_Melee" {
        handle_melee_cast(ctx)?;
    } else {
        let state = ctx.actor.character.baicang_mut()?;
        state.normal_stage = 0;
        state.normal_started_us = None;
        state.riposte_ready = false;
    }
    ctx.actor.character.baicang_mut()?.heavy_dodge_until_us = 0;

    if ability_id == "GA_Cang_Skill" {
        handle_skill_cast(ctx)?;
    }

    if ability_id == "GA_Cang_UltraSkill" {
        handle_domain_cast(ctx, ability_id, awakenings)?;
    }
    if ability_id == "GA_Cang_QTE" {
        let recovery = { 1_356_945 };
        super::timing::primary(ctx, 1_000_358, recovery)?;
        ctx.scope_primary_capped_aoe_group(
            "GE_Player_Cang_QTE_Damage",
            super::timing::MELEE_TARGET_CAP,
        )?;
    }

    super::cancel::capture(ctx)?;
    super::clock::capture(ctx)
}

/// The field's own timers are born at its actual montage marker. Time before
/// deployment cannot consume or extend its lifetime/first periodic phase.
pub(crate) fn domain_started(
    ctx: &mut crate::runtime_api::CallbackContext<'_>,
    owner: usize,
    generation: u64,
) -> Result<(), String> {
    let now = ctx.state.current_time_us;
    let actor = &mut ctx.state.actors[owner];
    let state = actor.character.baicang_mut()?;
    if actor.hp == 0 || state.domain_generation != generation {
        return Ok(());
    }
    let duration = super::buff_duration(&ctx.request.actors[owner].awakening, "GA_Cang_UltraSkill")
        .ok_or("Baicang field lifetime missing")?;
    state.domain_start_us = now;
    state.domain_until_us = now
        .checked_add(duration)
        .ok_or("Baicang field lifetime overflow")?;
    let end = state.domain_until_us;
    let events = ctx.queue.drain().collect::<Vec<_>>();
    for mut event in events {
        match &event.data {
            GameEventData::Content(ContentEvent::BaicangDomainTick {
                actor_index,
                generation: live,
                interval_us,
                ..
            }) if *actor_index == owner && *live == generation => {
                event.time_us = now
                    .checked_add(*interval_us)
                    .ok_or("Baicang first tick overflow")?;
                ctx.queue
                    .push_on(ntesim_core::kernel::timing::ClockDomain::World, event);
            }
            GameEventData::Content(ContentEvent::BaicangDomainEnd {
                actor_index,
                generation: live,
                ..
            }) if *actor_index == owner && *live == generation => {
                event.time_us = end;
                ctx.queue.push_on(
                    ntesim_core::kernel::timing::ClockDomain::ObjectLifetime,
                    event,
                );
            }
            _ => ctx.queue.push(event),
        }
    }
    Ok(())
}

pub(crate) fn on_domain_end(
    ctx: &mut crate::runtime_api::CallbackContext<'_>,
    actor_index: usize,
    generation: u64,
) -> Result<(), String> {
    let field = ctx.state.actors[actor_index].character.baicang_mut()?;
    if field.domain_generation == generation && ctx.state.current_time_us >= field.domain_until_us {
        field.fatal_hit_armed = false;
        ctx.queue.retain_raw(|_, event| !matches!(&event.data,
            GameEventData::Content(crate::callbacks::ContentEvent::BaicangDomainTick { actor_index: source, generation: live, .. }
                | crate::callbacks::ContentEvent::BaicangFieldWords { actor_index: source, generation: live, .. })
                if *source == actor_index && *live == generation));
    }
    Ok(())
}

#[allow(clippy::too_many_arguments)]
pub(crate) fn domain_tick(
    ctx: &mut crate::runtime_api::CallbackContext<'_>,
    actor_index: usize,
    target_index: usize,
    command_index: usize,
    generation: u64,
    _end_time_us: u64,
    interval_us: u64,
    ability_id: String,
    damage_effect_id: String,
    atk_rate: ntesim_core::formula::Ratio,
    scaling_stat: crate::simulation::NativeScalingStat,
    metadata: std::sync::Arc<crate::simulation::metadata::ActionPacketMetadata>,
) -> Result<(), String> {
    let end_time_us = match &ctx.state.actors[actor_index].character {
        crate::characters::RuntimeState::Baicang(state) => state.domain_until_us,
        _ => return Err("periodic producer owner mismatch".into()),
    };

    let current = matches!(
        ctx.state.actors[actor_index].character,
        crate::characters::RuntimeState::Baicang(ref state)
            if state.domain_generation == generation && state.domain_until_us >= ctx.state.current_time_us
    );
    if !current {
        return Ok(());
    }
    if ctx.state.actors[actor_index].hp == 0 {
        if let crate::characters::RuntimeState::Baicang(state) =
            &mut ctx.state.actors[actor_index].character
        {
            state.domain_generation = state
                .domain_generation
                .checked_add(1)
                .ok_or("Baicang domain generation overflow")?;
        }
        ctx.trace.detail(|| crate::simulation::GameEventReceipt {
            time_us: ctx.state.current_time_us,
            phase: "BuffTickOrExpiry".into(),
            event_kind: "baicang_domain_cancelled".into(),
            active_actor: ctx.state.active_actor_index,
            hit_index: None,
            from_actor: Some(actor_index),
            to_actor: None,
            energy_change: None,
            energy_fanout: None,
            data: Some(crate::simulation::GameEventPayload {
                reason: Some("owner_defeated".into()),
                ..Default::default()
            }),
        });
        return Ok(());
    }
    let recipients: Vec<_> = { (0..ctx.state.targets.len()).collect() };
    for recipient in recipients {
        if ctx.state.targets[recipient].hp_current == 0 {
            continue;
        }
        crate::runtime_api::increment_sequence(ctx.sequence)?;
        ctx.queue.push(ScheduledGameEvent {
            time_us: ctx.state.current_time_us,
            priority: CausalPriority::HitDelivery,
            seq: *ctx.sequence,
            data: GameEventData::HitDelivery {
                command_index,
                actor_index,
                target_index: recipient,
                ability_id: ability_id.clone(),
                damage_effect_id: damage_effect_id.clone(),
                atk_rate,
                scaling_stat,
                metadata: metadata.clone(),
            },
        });
    }
    let next_tick_us = ctx
        .state
        .current_time_us
        .checked_add(interval_us)
        .ok_or("Baicang next domain tick overflow")?;
    if next_tick_us <= end_time_us {
        crate::runtime_api::increment_sequence(ctx.sequence)?;
        ctx.queue.push(ScheduledGameEvent {
            time_us: next_tick_us,
            priority: CausalPriority::BuffTickOrExpiry,
            seq: *ctx.sequence,
            data: GameEventData::Content(ContentEvent::BaicangDomainTick {
                actor_index,
                target_index,
                command_index,
                generation,
                end_time_us,
                interval_us,
                ability_id,
                damage_effect_id,
                atk_rate,
                scaling_stat,
                metadata,
            }),
        });
    }
    Ok(())
}
