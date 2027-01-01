//! Natural Rose Pact attachment train; active settlement remains a separate owner branch.
use crate::formula::Ratio;
use crate::runtime_api::{CallbackContext, CastContext};
use crate::simulation::ExactFraction;
use crate::simulation::NativeScalingStat;
use crate::simulation::events::{GameEventData, ScheduledGameEvent};
use crate::simulation::metadata::ActionPacketMetadata;
use ntesim_core::execution::CausalPriority;

const SEED_US: u64 = 5_000_000;
const BUD_US: u64 = super::parameters::PARAMETERS.pact_duration_us;
pub(crate) const NATURAL_DURATION_US: u64 = SEED_US + BUD_US;
pub(crate) const STATUS: &str = "jiuyuan.rose_pact";
const PERIOD_US: u64 = 1_000_000;
const CLOSING_US: u64 = 200_000;
pub(super) const STATUS_DURATION_US: u64 = NATURAL_DURATION_US + CLOSING_US;
const SETTLEMENT_TARGET_CAP: usize = 30;
const SEED: &str = "GE_Player_Kuhara_Seed_Damage";
const END: &str = "GE_Player_Kuhara_BudEnd_Damage";
const BOOM: &str = "GE_Player_Kuhara_BudBoom_Damage";
const PISTIL_FOLLOWUP: &str = "GE_Player_Kuhara_SeedReaction_Damage";

#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct Packet {
    pub(crate) ratio: Ratio,
    pub(crate) scaling: NativeScalingStat,
    pub(crate) metadata: std::sync::Arc<ActionPacketMetadata>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct Application {
    pub(crate) actor_index: usize,
    pub(crate) command_index: usize,
    pub(crate) target_index: usize,
    pub(crate) seed: Packet,
    pub(crate) end: Packet,
    pub(crate) bud_boom: Packet,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum PactPhase {
    Seed,
    Bud { final_tick_delay_us: u64 },
    Closing { closes_at_us: u64 },
}

#[derive(Clone, Debug)]
pub(crate) struct Pact {
    pub(crate) generation: u64,
    pub(crate) planted_us: u64,
    pub(crate) matures_us: u64,
    pub(crate) deadline_us: u64,
    pub(crate) phase: PactPhase,
    pub(crate) accumulated_hp_loss: u64,
    companion_hp_loss: Option<Vec<u64>>,
    pub(crate) application: Application,
}

impl Pact {
    /// Project the next natural removal without changing the combat clock.
    pub(crate) fn projected_close_us(&self) -> Result<u64, String> {
        let last_tick = match self.phase {
            PactPhase::Seed => self.matures_us.checked_add(BUD_US),
            PactPhase::Bud {
                final_tick_delay_us,
            } => self.deadline_us.checked_add(final_tick_delay_us),
            PactPhase::Closing { closes_at_us } => return Ok(closes_at_us),
        };
        last_tick
            .and_then(|time| time.checked_add(CLOSING_US))
            .ok_or_else(|| "Pact deadline overflow".into())
    }

    fn advance_seed(&mut self, now: u64) -> Result<(), String> {
        self.matures_us = self.matures_us.saturating_sub(2_000_000);
        if self.matures_us <= now {
            // Powered shots preserve the Seed cadence. If the Bud starts between
            // ticks, its settlement waits for the first tick at or after expiry.
            self.deadline_us = now.checked_add(BUD_US).ok_or("deadline overflow")?;
            let offset = (self.deadline_us - self.planted_us) % PERIOD_US;
            self.phase = PactPhase::Bud {
                final_tick_delay_us: (PERIOD_US - offset) % PERIOD_US,
            };
        }
        Ok(())
    }
}

#[test]
fn jiuyuan_pact_powered_growth_preserves_tick_alignment() {
    let request = crate::dsl::compiler::compile_scenario(
        include_str!("../../../../../examples/jiuyuan-natural-pact-cycles.nte"),
        Default::default(),
    )
    .unwrap()
    .request;
    let packet = |id| project(&request, &request.actors[0], None, id, 0).unwrap();
    let mut pact = Pact {
        generation: 1,
        planted_us: 0,
        matures_us: SEED_US,
        deadline_us: NATURAL_DURATION_US,
        phase: PactPhase::Seed,
        accumulated_hp_loss: 0,
        companion_hp_loss: None,
        application: Application {
            actor_index: 0,
            command_index: 0,
            target_index: 0,
            seed: packet(SEED),
            end: packet(END),
            bud_boom: packet(BOOM),
        },
    };
    assert_eq!(pact.projected_close_us().unwrap(), 30_200_000);
    pact.advance_seed(1_000_000).unwrap();
    assert_eq!(pact.projected_close_us().unwrap(), 28_200_000);
    pact.advance_seed(1_250_000).unwrap();
    assert_eq!(pact.deadline_us, 26_250_000);
    assert_eq!(pact.projected_close_us().unwrap(), 27_200_000);
}

pub(crate) fn on_cast(ctx: &mut CastContext<'_>) -> Result<(), String> {
    let packet = ctx
        .packet_metadata
        .map(|packet| packet.damage_effect_id.as_str());
    let planting = ctx.ability_id == "GA_Kuhara_Skill"
        || (ctx.ability_id == "GA_Kuhara_Melee"
            && (packet == Some("GE_Player_Kuhara_Melee5_Damage")
                || (packet == Some("GE_Player_Kuhara_Melee1_Damage")
                    && ctx.actor.character.jiuyuan_mut()?.normal_stage == 0)));
    if !planting {
        return Ok(());
    }
    let coordinate = normal_coordinate(ctx.config)?;
    let seed = project(ctx.request, ctx.config, Some(ctx), SEED, coordinate)?;
    let end = project(ctx.request, ctx.config, Some(ctx), END, coordinate)?;
    let bud_boom = project(ctx.request, ctx.config, Some(ctx), BOOM, coordinate)?;
    let recipients = if ctx.ability_id == "GA_Kuhara_Skill" {
        super::recipients(ctx, super::BOX_CAP)
    } else {
        vec![ctx.target_index]
    };
    for target_index in recipients {
        ctx.enqueue_content(
            ctx.hit_time_us,
            CausalPriority::ProcCallback,
            crate::callbacks::ContentEvent::JiuyuanPactApply(Box::new(Application {
                actor_index: ctx.actor_index,
                command_index: ctx.command_index,
                target_index,
                seed: seed.clone(),
                end: end.clone(),
                bud_boom: bud_boom.clone(),
            })),
        )?;
    }
    Ok(())
}

fn normal_coordinate(config: &crate::simulation::GameActorConfig) -> Result<u32, String> {
    let breakthrough = ntesim_data::skill_levels::breakthrough(
        &config.character_id,
        config.character_level,
        config.character_max_level,
    )?;
    crate::build::skill_levels::effective_skill_array_index(
        ntesim_data::skill_levels::frozen::tables(),
        &config.character_id,
        "GA_Kuhara_Melee",
        config
            .talent_levels
            .map_or(config.purchased_skill_level, |levels| levels[0]),
        breakthrough,
        &config.awakening,
    )
}

fn project(
    request: &crate::simulation::GameScenarioRequest,
    config: &crate::simulation::GameActorConfig,
    cast: Option<&CastContext<'_>>,
    effect: &str,
    coordinate: u32,
) -> Result<Packet, String> {
    let tables = ntesim_data::skill_levels::frozen::tables();
    let coeff = crate::build::resolve_native_packet_coefficient(
        tables,
        &crate::build::PacketCoefficientRequest {
            content_id: &request.content_id,
            character_id: &config.character_id,
            ability_id: "GA_Kuhara_Melee",
            damage_effect_id: effect,
            array_index: coordinate,
            research_metadata: None,
        },
    )?;
    let mut ratio = coeff.rate;
    if effect == SEED && config.awakening.has_effect(2) {
        ratio.numerator = ratio
            .numerator
            .checked_mul(2)
            .ok_or("Pact A2 coefficient overflow")?;
    }
    let scaling = coeff.scaling_stat;
    let metadata = std::sync::Arc::new(if let Some(cast) = cast {
        cast.child_packet_metadata(effect)?
    } else {
        crate::simulation::metadata::resolve_requested_action_packet(
            &request.content_id,
            tables,
            &config.character_id,
            "GA_Kuhara_Melee",
            effect,
            None,
        )?
    });
    Ok(Packet {
        ratio,
        scaling,
        metadata,
    })
}

pub(crate) fn on_pistil_hit(
    ctx: &mut CallbackContext<'_>,
    hits: &[crate::simulation::hit_history::SettledHit],
    hit_index: usize,
    target_index: usize,
) -> Result<(), String> {
    if ctx.state.targets[target_index].hp_current == 0 {
        return Ok(());
    }
    for actor_index in 0..ctx.state.actors.len() {
        let actor = &ctx.state.actors[actor_index];
        let crate::characters::RuntimeState::Jiuyuan(owner) = &actor.character else {
            continue;
        };
        if actor.hp == 0 || owner.breakthrough < 4 {
            continue;
        }
        let config = &ctx.request.actors[actor_index];
        let command_index = ctx.state.origins.register_from_hit(
            ctx.request,
            crate::simulation::GameAutonomousEventReceipt {
                actor_index,
                active_actor_index: ctx.state.active_actor_index,
                ability_id: "GA_Kuhara_Melee".into(),
                time_us: ctx.state.current_time_us,
                trigger: crate::simulation::GameCausalTrigger::SettledHit { hit_index },
                recipient_healing: None,
            },
            hits,
        )?;
        if let Some(pact) = owner.pacts.get(&target_index) {
            let mut application = pact.application.clone();
            application.command_index = command_index;
            let followup = project(ctx.request, config, None, PISTIL_FOLLOWUP, 0)?;
            emit(ctx, &application, &followup)?;
        } else {
            let coordinate = normal_coordinate(config)?;
            let tick_coordinate = if hits[hit_index].actor_index == actor_index {
                coordinate
            } else {
                // Model an ally's Pistil as planting at Normal level 1 (zero-based row).
                0
            };
            let application = Application {
                actor_index,
                command_index,
                target_index,
                seed: project(ctx.request, config, None, SEED, tick_coordinate)?,
                end: project(ctx.request, config, None, END, coordinate)?,
                bud_boom: project(ctx.request, config, None, BOOM, coordinate)?,
            };
            apply(ctx, application)?;
        }
    }
    Ok(())
}

pub(crate) fn apply(ctx: &mut CallbackContext<'_>, application: Application) -> Result<(), String> {
    let Application {
        actor_index,
        target_index,
        ..
    } = application;
    if ctx.state.actors[actor_index].hp == 0 || ctx.state.targets[target_index].hp_current == 0 {
        return Ok(());
    }
    let now = ctx.state.current_time_us;
    let state = ctx.state.actors[actor_index].character.jiuyuan_mut()?;
    let pacts = &mut state.pacts;
    if let Some(existing) = pacts.get(&target_index)
        && !matches!(existing.phase, PactPhase::Closing { .. })
    {
        return Ok(()); // Seed and Bud both NeverRefresh/NeverReset.
    }
    state.pact_generation = state
        .pact_generation
        .checked_add(1)
        .ok_or("Pact generation overflow")?;
    let generation = state.pact_generation;
    let reductions = if ctx.request.actors[actor_index].awakening.has_resonance_6() {
        std::collections::BTreeMap::from([(
            "ECharacterElementType::CHARACTER_ELEMENT_TYPE_NATURE".into(),
            super::parameters::PARAMETERS.resonance_resistance_reduction,
        )])
    } else {
        Default::default()
    };
    crate::simulation::state::apply_target_status(
        &mut ctx.state.buffs,
        crate::simulation::state::TargetStatusDeclaration {
            source_actor: actor_index,
            source: "character:1055".into(),
            target_index,
            id: STATUS.into(),
            now_us: ctx.state.mode_clock.relative_us(),
            duration_us: STATUS_DURATION_US,
            reductions,
        },
    )?;
    pacts.insert(
        target_index,
        Pact {
            generation,
            planted_us: now,
            matures_us: now.checked_add(SEED_US).ok_or("Pact matures overflow")?,
            deadline_us: now
                .checked_add(NATURAL_DURATION_US)
                .ok_or("Pact deadline overflow")?,
            phase: PactPhase::Seed,
            accumulated_hp_loss: 0,
            companion_hp_loss: ctx.request.actors[actor_index]
                .awakening
                .has_effect(2)
                .then(Vec::new),
            application,
        },
    );
    schedule_tick(
        ctx,
        actor_index,
        target_index,
        now,
        now.checked_add(PERIOD_US).ok_or("Pact tick overflow")?,
    )
}

fn schedule_tick(
    ctx: &mut CallbackContext<'_>,
    actor_index: usize,
    target_index: usize,
    planted_us: u64,
    time_us: u64,
) -> Result<(), String> {
    ctx.enqueue_content(
        time_us,
        CausalPriority::ProcCallback,
        crate::callbacks::ContentEvent::JiuyuanPactTick {
            actor_index,
            target_index,
            planted_us,
        },
    )
}

pub(crate) fn tick(
    ctx: &mut CallbackContext<'_>,
    actor_index: usize,
    target_index: usize,
    planted_us: u64,
) -> Result<(), String> {
    let now = ctx.state.current_time_us;
    let actor = &mut ctx.state.actors[actor_index];
    let pacts = &mut actor.character.jiuyuan_mut()?.pacts;
    if actor.hp == 0 || ctx.state.targets[target_index].hp_current == 0 {
        pacts.remove(&target_index);
        return Ok(());
    }
    let Some(pact) = pacts
        .get_mut(&target_index)
        .filter(|pact| pact.planted_us == planted_us)
    else {
        return Ok(());
    };
    if matches!(pact.phase, PactPhase::Closing { .. }) {
        return Ok(());
    }
    let seed_packet = pact.application.seed.clone();
    let end_packet = pact.application.end.clone();
    let app = pact.application.clone();
    let deadline = pact.deadline_us;
    let matures = pact.matures_us;
    let generation = pact.generation;

    match pact.phase {
        PactPhase::Seed => {
            emit(ctx, &app, &seed_packet)?;
            let actor = &mut ctx.state.actors[actor_index];
            let pact = actor
                .character
                .jiuyuan_mut()?
                .pacts
                .get_mut(&target_index)
                .unwrap();
            if now >= matures {
                pact.phase = PactPhase::Bud {
                    final_tick_delay_us: 0,
                };
                pact.deadline_us = now.checked_add(BUD_US).ok_or("Pact deadline overflow")?;
            }
            schedule_tick(
                ctx,
                actor_index,
                target_index,
                planted_us,
                now.checked_add(PERIOD_US)
                    .ok_or("Pact next tick overflow")?,
            )?;
        }
        PactPhase::Bud { .. } => {
            emit(ctx, &app, &seed_packet)?;
            if now >= deadline {
                emit(ctx, &app, &end_packet)?;
                let closes_at_us = now.checked_add(CLOSING_US).ok_or("closing overflow")?;
                let pact = ctx.state.actors[actor_index]
                    .character
                    .jiuyuan_mut()?
                    .pacts
                    .get_mut(&target_index)
                    .ok_or("Pact disappeared before natural closure")?;
                pact.phase = PactPhase::Closing { closes_at_us };
                schedule_close(ctx, actor_index, target_index, generation, closes_at_us)?;
            } else {
                schedule_tick(
                    ctx,
                    actor_index,
                    target_index,
                    planted_us,
                    now.checked_add(PERIOD_US)
                        .ok_or("Pact next tick overflow")?,
                )?;
            }
        }
        PactPhase::Closing { .. } => {}
    }
    Ok(())
}

pub(crate) fn consume_bud(
    ctx: &mut CallbackContext<'_>,
    actor_index: usize,
    target_index: usize,
    command_index: usize,
    is_burst: bool,
) -> Result<(), String> {
    let now = ctx.state.current_time_us;
    let actor = &mut ctx.state.actors[actor_index];
    let pacts = &mut actor.character.jiuyuan_mut()?.pacts;
    let Some(pact) = pacts.get_mut(&target_index) else {
        return Ok(());
    };
    if !matches!(pact.phase, PactPhase::Bud { .. })
        || actor.hp == 0
        || ctx.state.targets[target_index].hp_current == 0
    {
        return Ok(());
    }
    let closes_at_us = now.checked_add(CLOSING_US).ok_or("closing overflow")?;
    let generation = pact.generation;
    pact.phase = PactPhase::Closing { closes_at_us };

    let mut multiplier_num: u32 = if is_burst { 4 } else { 1 };
    let mut multiplier_den: u32 = 1;
    let awakening = &ctx.request.actors[actor_index].awakening;
    let is_area = awakening.has_effect(4);
    if is_area {
        multiplier_num = multiplier_num.checked_mul(3).ok_or("A4 mult overflow")?;
        multiplier_den = multiplier_den.checked_mul(2).ok_or("A4 mult overflow")?;
    }

    let mut bud_boom = pact.application.bud_boom.clone();
    let tables = ntesim_data::skill_levels::frozen::tables();
    let request = ctx.request;
    let ability_id = if is_burst {
        "GA_Kuhara_UltraSkill"
    } else {
        "GA_Kuhara_Melee"
    };
    let metadata = crate::simulation::metadata::resolve_requested_action_packet(
        &request.content_id,
        tables,
        "character:1055",
        ability_id,
        BOOM,
        None,
    )?;
    let boom_meta = std::sync::Arc::make_mut(&mut bud_boom.metadata);
    *boom_meta = metadata;
    bud_boom.ratio.numerator = bud_boom
        .ratio
        .numerator
        .checked_mul(multiplier_num as u64)
        .ok_or("BudBoom ratio numerator overflow")?;
    bud_boom.ratio.denominator = bud_boom
        .ratio
        .denominator
        .checked_mul(multiplier_den as u64)
        .ok_or("BudBoom ratio denominator overflow")?;
    if is_burst && awakening.has_effect(3) {
        let packet = boom_meta.packet_mut();
        packet.unbal_value = Some(ExactFraction::new(4, 1)?);
        packet.unbal_value_provenance = packet.semantic_provenance.clone();
    }

    let mut app = pact.application.clone();
    app.command_index = command_index;
    let accumulated_hp = pact.accumulated_hp_loss;
    let companion_hp = pact.companion_hp_loss.take().unwrap_or_default();

    if is_burst {
        let state = &mut *ctx.state;
        let trace = &mut *ctx.trace;
        state.max_proc_depth_reached = state.max_proc_depth_reached.max(1);
        let actor = &mut state.actors[actor_index];
        let before = crate::simulation::energy::EnergySnapshot::capture(actor);
        let charge_basis = ExactFraction::new(40, 1)?;
        actor.grant_energy(40)?;
        trace.push(crate::simulation::GameEventReceipt {
            time_us: state.current_time_us,
            phase: "ProcCallback".into(),
            event_kind: "jiuyuan_bud_boom_energy".into(),
            active_actor: state.active_actor_index,
            hit_index: None,
            from_actor: Some(actor_index),
            to_actor: Some(actor_index),
            energy_change: Some(before.receipt(
                actor,
                crate::simulation::GameEnergySource::JiuyuanBudBoom,
                actor_index,
                actor_index,
                Some(charge_basis),
            )?),
            energy_fanout: None,
            data: None,
        });
        before.notify_gain(ctx, actor_index)?;

        if ctx.request.actors[actor_index].awakening.has_effect(2) && accumulated_hp > 0 {
            let base_heal = pact_heal(accumulated_hp)?;
            let start = ctx.state.healing_receipts.len();
            for recipient in 0..ctx.state.actors.len() {
                if ctx.state.actors[recipient].hp > 0 {
                    ctx.settle_healing(actor_index, recipient, base_heal)?;
                }
            }
            let end = ctx.state.healing_receipts.len();
            if !companion_hp.is_empty() && start != end {
                let bases = companion_hp
                    .into_iter()
                    .map(pact_heal)
                    .collect::<Result<_, _>>()?;
                ctx.state.companion_heals.push((start..end, bases));
            }
        }
    }

    let delivery_us = now.checked_add(100_000).ok_or("BudBoom delay overflow")?;
    let target_cap = if is_area { SETTLEMENT_TARGET_CAP } else { 1 };
    let recipients = std::iter::once(target_index)
        .chain(
            ctx.state
                .targets
                .iter()
                .enumerate()
                .filter_map(|(index, target)| {
                    (index != target_index && target.hp_current > 0).then_some(index)
                }),
        )
        .take(target_cap)
        .collect::<Vec<_>>();
    for recipient in recipients {
        schedule_packet(ctx, &app, &bud_boom, recipient, delivery_us)?;
    }
    schedule_close(ctx, actor_index, target_index, generation, closes_at_us)
}

fn schedule_close(
    ctx: &mut CallbackContext<'_>,
    actor_index: usize,
    target_index: usize,
    generation: u64,
    closes_at_us: u64,
) -> Result<(), String> {
    ctx.enqueue_content(
        closes_at_us,
        CausalPriority::ProcCallback,
        crate::callbacks::ContentEvent::JiuyuanPactClose {
            actor_index,
            target_index,
            generation,
        },
    )
}

pub(crate) fn close(
    ctx: &mut CallbackContext<'_>,
    actor_index: usize,
    target_index: usize,
    generation: u64,
) -> Result<(), String> {
    let pacts = &mut ctx.state.actors[actor_index].character.jiuyuan_mut()?.pacts;
    if let Some(pact) = pacts.get(&target_index)
        && pact.generation == generation
        && matches!(pact.phase, PactPhase::Closing { .. })
    {
        pacts.remove(&target_index);
        ctx.state.buffs.remove_owned_target_buff(
            STATUS,
            "character:1055",
            actor_index,
            target_index,
        );
    }
    Ok(())
}

pub(crate) fn force_grow(
    ctx: &mut CallbackContext<'_>,
    actor_index: usize,
    targets: &[usize],
) -> Result<(), String> {
    let now = ctx.state.current_time_us;
    let deadline = now.checked_add(BUD_US).ok_or("force grow overflow")?;
    let next_tick = now
        .checked_add(PERIOD_US)
        .ok_or("force grow tick overflow")?;
    let pacts = &mut ctx.state.actors[actor_index].character.jiuyuan_mut()?.pacts;
    let mut converted = Vec::new();
    for (&target_index, pact) in pacts.iter_mut() {
        if pact.phase == PactPhase::Seed
            && targets.contains(&target_index)
            && ctx.state.targets[target_index].hp_current > 0
        {
            pact.phase = PactPhase::Bud {
                final_tick_delay_us: 0,
            };
            pact.deadline_us = deadline;
            converted.push((target_index, pact.planted_us));
        }
    }
    if !converted.is_empty() {
        ctx.queue.retain(|event| {
            !matches!(
                event.data,
                GameEventData::Content(crate::callbacks::ContentEvent::JiuyuanPactTick {
                    actor_index: owner, target_index, planted_us,
                }) if owner == actor_index && converted.contains(&(target_index, planted_us))
            )
        });
    }
    for (target_index, planted_us) in converted {
        schedule_tick(ctx, actor_index, target_index, planted_us, next_tick)?;
    }
    Ok(())
}

pub(crate) fn on_ultra4_hit(
    ctx: &mut CallbackContext<'_>,
    actor_index: usize,
    target_index: usize,
    command_index: usize,
) -> Result<(), String> {
    consume_bud(ctx, actor_index, target_index, command_index, true)
}

pub(crate) fn on_branch_power_hit(
    ctx: &mut CallbackContext<'_>,
    actor_index: usize,
    target_index: usize,
    command_index: usize,
) -> Result<(), String> {
    let now = ctx.state.current_time_us;
    let actor = &mut ctx.state.actors[actor_index];
    let pacts = &mut actor.character.jiuyuan_mut()?.pacts;
    if let Some(pact) = pacts.get_mut(&target_index) {
        match pact.phase {
            PactPhase::Bud { .. } => {
                consume_bud(ctx, actor_index, target_index, command_index, false)?;
            }
            PactPhase::Seed => pact.advance_seed(now)?,
            PactPhase::Closing { .. } => {}
        }
    }
    Ok(())
}

fn pact_heal(loss: u64) -> Result<ExactFraction, String> {
    ExactFraction::new(loss.into(), 1)?.mul(ExactFraction::new(5, 100)?)
}

pub(crate) fn observe_damage(
    actor: &mut crate::simulation::state::ActorRuntime,
    target: usize,
    effect: &str,
    applied_hp: u64,
    companion_damage: &[u64],
) {
    if matches!(effect, SEED | PISTIL_FOLLOWUP)
        && let crate::characters::RuntimeState::Jiuyuan(jiuyuan) = &mut actor.character
        && let Some(pact) = jiuyuan.pacts.get_mut(&target)
    {
        pact.accumulated_hp_loss = pact.accumulated_hp_loss.saturating_add(applied_hp);
        if let Some(losses) = &mut pact.companion_hp_loss {
            losses.resize(companion_damage.len(), 0);
            for (loss, damage) in losses.iter_mut().zip(companion_damage) {
                *loss = loss.saturating_add(*damage);
            }
        }
    }
}

fn emit(
    ctx: &mut CallbackContext<'_>,
    application: &Application,
    packet: &Packet,
) -> Result<(), String> {
    schedule_packet(
        ctx,
        application,
        packet,
        application.target_index,
        ctx.state.current_time_us,
    )
}

fn schedule_packet(
    ctx: &mut CallbackContext<'_>,
    application: &Application,
    packet: &Packet,
    target_index: usize,
    time_us: u64,
) -> Result<(), String> {
    crate::runtime_api::increment_sequence(ctx.sequence)?;
    ctx.queue.push(ScheduledGameEvent {
        time_us,
        priority: CausalPriority::HitDelivery,
        seq: *ctx.sequence,
        data: GameEventData::HitDelivery {
            command_index: application.command_index,
            actor_index: application.actor_index,
            target_index,
            ability_id: packet.metadata.action.ability_id.clone(),
            damage_effect_id: packet.metadata.packet.damage_effect_id.clone(),
            atk_rate: packet.ratio,
            scaling_stat: packet.scaling,
            metadata: packet.metadata.clone(),
        },
    });
    Ok(())
}

pub(crate) fn is_packet(effect: &str) -> bool {
    effect == BOOM || is_automatic_packet(effect)
}

/// Ticks and natural expiry retain the planting command, even when N5 planted the Seed.
pub(crate) fn is_automatic_packet(effect: &str) -> bool {
    matches!(effect, SEED | END | PISTIL_FOLLOWUP)
}

fn cancel_pacts(ctx: &mut CallbackContext<'_>, owner: usize, target: Option<usize>) {
    use crate::callbacks::ContentEvent::*;
    ctx.queue.retain_raw(|_, event| {
        let GameEventData::Content(content) = &event.data else {
            return true;
        };
        let (source, recipient) = match content {
            JiuyuanPactApply(application) => (application.actor_index, application.target_index),
            JiuyuanPactTick {
                actor_index,
                target_index,
                ..
            }
            | JiuyuanPactClose {
                actor_index,
                target_index,
                ..
            } => (*actor_index, *target_index),
            _ => return true,
        };
        source != owner || target.is_some_and(|target| target != recipient)
    });
}

pub(crate) fn on_target_defeated(ctx: &mut CallbackContext<'_>, target: usize) {
    for owner in 0..ctx.state.actors.len() {
        if let crate::characters::RuntimeState::Jiuyuan(jiuyuan) =
            &mut ctx.state.actors[owner].character
        {
            // A lethal planting hit has already applied its pre-hit status,
            // even though its PactApply callback has not run yet.
            jiuyuan.pacts.remove(&target);
            ctx.state
                .buffs
                .remove_owned_target_buff(STATUS, "character:1055", owner, target);
            cancel_pacts(ctx, owner, Some(target));
        }
    }
}

pub(crate) fn on_defeat(ctx: &mut CallbackContext<'_>, owner: usize) -> Result<(), String> {
    if ctx.request.actors[owner].character_id == "character:1055" {
        ctx.state.actors[owner]
            .character
            .jiuyuan_mut()?
            .pacts
            .clear();
        ctx.state
            .buffs
            .remove_owned_buff(STATUS, "character:1055", owner);
        cancel_pacts(ctx, owner, None);
    }
    Ok(())
}
