use super::*;

pub(crate) const BLOSSOM_PARTY_BUD_CAP: usize = 3;
pub(super) const BLOSSOM_PISTIL_INTERVAL_US: u64 = 2_000_000;
pub(super) const BLOSSOM_PISTIL_COUNT: u32 = 5;
// Fixed travel proxy for stationary targets, shared by originals and copies.
pub(super) const PISTIL_FLIGHT_US: u64 = 500_000;

#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct PistilEvent {
    pub bud_id: u64,
    pub snapshot: ReactionSnapshot,
    pub is_copy: bool,
}

#[derive(Clone, Debug)]
pub(crate) struct BudGeneration {
    pub id: u64,
    pub emissions_left: u32,
}

pub(in crate::simulation) fn create_blossom(
    ctx: &mut EventContext<'_>,
    now_us: u64,
    snapshot: ReactionSnapshot,
) -> Result<(), String> {
    let profile = crate::registry::blossom_emission_profile(ctx.request, ctx.state);
    let (count, interval_us) = if let Some(profile) = profile {
        (profile.count, profile.interval_us)
    } else {
        (BLOSSOM_PISTIL_COUNT, BLOSSOM_PISTIL_INTERVAL_US)
    };
    let bud_policy = crate::registry::blossom_bud_policy(ctx.state);
    let bud_cap = bud_policy.bud_cap;
    let num_buds = bud_policy.num_buds;
    for _ in 0..num_buds {
        // Birth order is preserved. Losing Jiuyuan's B2 can leave several
        // originals above the current cap before this activation.
        while ctx.state.reactions.buds.len() >= bud_cap {
            let removed = ctx.state.reactions.buds.remove(0);
            ctx.queue.retain_raw(|_, event| {
                !matches!(
                    &event.data,
                    GameEventData::ReactionPistil(pistil) if pistil.bud_id == removed.id && !pistil.is_copy
                ) && !matches!(
                    &event.data,
                    GameEventData::Content(
                        crate::callbacks::ContentEvent::BlossomBudExpiry {
                            bud_id,
                            is_copy: false,
                        } | crate::callbacks::ContentEvent::IroiBudCopyCheck { bud_id, .. }
                    ) if *bud_id == removed.id
                )
            });
        }
        let bud_id = ctx.state.reactions.allocate_generation();
        ctx.state.reactions.buds.push(BudGeneration {
            id: bud_id,
            emissions_left: count,
        });
        let lifetime_us = u64::from(count)
            .checked_mul(interval_us)
            .ok_or("Blossom lifetime overflow")?;
        crate::runtime_api::increment_sequence(ctx.sequence)?;
        ctx.queue.push_on(
            ntesim_core::kernel::timing::ClockDomain::ObjectLifetime,
            ScheduledGameEvent {
                time_us: now_us
                    .checked_add(lifetime_us)
                    .ok_or("Blossom expiry overflow")?,
                priority: CausalPriority::SettlementAndDeath,
                seq: *ctx.sequence,
                data: GameEventData::Content(crate::callbacks::ContentEvent::BlossomBudExpiry {
                    bud_id,
                    is_copy: false,
                }),
            },
        );
        for emission in 1..=count {
            let delay_us = u64::from(emission) * interval_us;
            schedule(
                ctx,
                now_us
                    .checked_add(delay_us)
                    .ok_or("Blossom pistil deadline overflow")?,
                GameEventData::ReactionPistil(Box::new(PistilEvent {
                    bud_id,
                    snapshot: snapshot.clone(),
                    is_copy: false,
                })),
            )?;
        }
        if crate::registry::blossom_bud_copy_eligible(ctx.request) {
            schedule(
                ctx,
                now_us
                    .checked_add(3_000_000)
                    .ok_or("Bud copy check overflow")?,
                GameEventData::Content(crate::callbacks::ContentEvent::IroiBudCopyCheck {
                    bud_id,
                    snapshot: Box::new(snapshot.clone()),
                }),
            )?;
        }
        trace(
            ctx,
            "reaction_blossom_created",
            Some(snapshot.owner_index),
            || GameEventPayload {
                bud_id: Some(bud_id),
                level: Some(snapshot.level),
                exact_amount: Some(snapshot.cycle_intensity),
                ..Default::default()
            },
        );
    }
    Ok(())
}

pub(crate) fn expire_bud(
    ctx: &mut crate::runtime_api::CallbackContext<'_>,
    bud_id: u64,
    is_copy: bool,
) -> Result<(), String> {
    if is_copy {
        for actor in &mut ctx.state.actors {
            if let Some(owner) = actor.character.owner_state_mut() {
                owner.expire_bud_copy(bud_id);
            }
        }
    } else {
        ctx.state.reactions.buds.retain(|bud| bud.id != bud_id);
    }
    ctx.queue.retain_raw(|_, event| !matches!(&event.data,
        GameEventData::ReactionPistil(pistil) if pistil.bud_id == bud_id && pistil.is_copy == is_copy));
    Ok(())
}

pub(in crate::simulation) fn launch_pistil(
    ctx: &mut EventContext<'_>,
    event: Box<PistilEvent>,
) -> Result<(), String> {
    // Cleanup can cancel pending launches, but never a projectile already in flight.
    if !event.is_copy {
        let buds = &mut ctx.state.reactions.buds;
        let Some(pos) = buds.iter().position(|bud| bud.id == event.bud_id) else {
            return Ok(());
        };
        let bud = &mut buds[pos];
        bud.emissions_left = bud
            .emissions_left
            .checked_sub(1)
            .ok_or("Blossom emission underflow")?;
        if bud.emissions_left == 0 {
            buds.remove(pos);
        }
    }
    let arrival = ctx
        .state
        .current_time_us
        .checked_add(PISTIL_FLIGHT_US)
        .ok_or("Blossom impact deadline overflow")?;
    schedule(ctx, arrival, GameEventData::ReactionPistilImpact(event))
}

pub(in crate::simulation) fn settle_pistil(
    ctx: &mut EventContext<'_>,
    event: PistilEvent,
) -> Result<(), String> {
    let snapshot = event.snapshot;
    let kind = if event.is_copy {
        ReactionDamage::BlossomCopy
    } else {
        ReactionDamage::Blossom
    };
    let base = base_with_intensity(kind, snapshot.level, snapshot.cycle_intensity)?;
    let owner = snapshot.owner_index;
    let buff_ignore = buff_stat(ctx, owner, "def_ignore")?;
    let target_count = ctx.state.targets.len();
    let mut charge_eligible = false;
    let (element, damage_type) = match snapshot.element_key.as_str() {
        "COSMOS" => (
            DamageElement::Cosmos,
            "EExecutionDamageTypeEX::DAMAGE_TYPE_COSMOS",
        ),
        "NATURE" => (
            DamageElement::Nature,
            "EExecutionDamageTypeEX::DAMAGE_TYPE_NATURE",
        ),
        other => return Err(format!("invalid Blossom owner element {other}")),
    };
    let metadata = cached_reaction_metadata(
        "ntesim.reaction.blossom",
        DamageKind::Elemental,
        Some(element),
        damage_type,
        None,
    )?;
    for target_index in 0..target_count {
        if ctx.state.targets[target_index].hp_current == 0 {
            continue;
        }
        charge_eligible |= remora::is_active(ctx, target_index)?;
        let source = crate::runtime_api::DamageSourceContext {
            time_us: ctx.state.current_time_us,
            world_time_us: ctx.state.mode_clock.relative_us(),
            config: &ctx.request.actors[owner],
            actor: &ctx.state.actors[owner],
            actor_index: owner,
            target_index,
            buffs: &ctx.state.buffs,
        };
        let defense_ignore = crate::runtime_api::aggregate_defense_ignore(
            crate::registry::defense_ignore(&source)?,
            buff_ignore,
        )?;
        let defense = defense_factor(
            snapshot.level,
            crate::runtime_api::target_defense(
                &ctx.state.buffs,
                &ctx.state.targets[target_index],
                target_index,
                ctx.state.mode_clock.relative_us(),
            )?,
            ExactFraction::new(0, 1)?,
            defense_ignore,
        )?;
        let resistance = element_resistance(ctx, target_index, &snapshot)?;
        if resistance.alternate.is_some() {
            // Blossom is outside the grouped Temperance kit set.
            ctx.hits.group = None;
        }
        let damage = base.mul(defense)?.mul(resistance.factor)?;
        let trace_data = GameEventPayload {
            target_index: Some(target_index),
            bud_id: Some(event.bud_id),
            copied: event.is_copy.then_some(true),
            ..Default::default()
        };
        let hit_index = ctx.hits.len();
        settle_damage(
            ctx,
            target_index,
            &snapshot,
            damage,
            &metadata,
            trace_data,
            super::damage::ReactionRoll::Fixed,
        )?;
        if ctx.hits[hit_index].applied_hp_loss > 0 {
            crate::registry::on_blossom_pistil_hit(
                &mut crate::runtime_api::CallbackContext {
                    state: ctx.state,
                    request: ctx.request,
                    queue: ctx.queue,
                    sequence: ctx.sequence,
                    trace: ctx.trace,
                },
                ctx.hits,
                hit_index,
                target_index,
            )?;
        }
    }
    if charge_eligible {
        remora::charge(ctx, &snapshot, event.bud_id)?;
    }
    Ok(())
}
