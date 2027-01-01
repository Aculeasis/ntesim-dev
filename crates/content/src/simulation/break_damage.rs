use super::events::{GameEventData, ScheduledGameEvent};
use super::state::GameSimulatorState;
use super::{
    ExactFraction as F, GameBreakContribution, GameEventPayload, GameEventReceipt,
    GameScenarioRequest,
};
use crate::simulation::hit_history::{HitDetails, SettledHit};
use crate::simulation::timer_queue::EventQueue as BinaryHeap;
use crate::{execution::CausalPriority, formula::Ratio};

mod metadata;
mod values;

/// One switch can trigger Discord, a Support hit and a separate entry attack.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) enum BreakTrigger {
    Command(usize),
    OriginalSupport(usize),
    Discord {
        command_index: usize,
        switch_origin: Option<super::GameSwitchOrigin>,
    },
}

impl BreakTrigger {
    pub(crate) fn command_index(&self) -> usize {
        match self {
            Self::Command(id) | Self::OriginalSupport(id) => *id,
            Self::Discord { command_index, .. } => *command_index,
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct BreakPacket {
    trigger: BreakTrigger,
    pub actor_index: usize,
    pub target_index: usize,
    pub damage: F,
    variants: Option<super::hit_history::VariantDamage>,
    pub contribution: GameBreakContribution,
    pub metadata: super::metadata::SharedPacketMetadata,
}

pub(crate) fn schedule(
    request: &GameScenarioRequest,
    state: &mut GameSimulatorState,
    queue: &mut BinaryHeap,
    sequence: &mut u64,
    trigger: BreakTrigger,
    target_index: usize,
) -> Result<(), String> {
    let bar = state.targets[target_index]
        .break_state
        .as_ref()
        .ok_or("Break contribution requires a bar")?;
    let capacity = bar.original_capacity;
    let generation = bar.generation;
    let team_resistance_ignore =
        crate::runtime_api::source_stats::team_stats(request, state, state.living_target_count())?
            .resistance_reduction;
    let living_sources = state
        .actors
        .iter()
        .enumerate()
        .filter_map(|(i, a)| (a.hp > 0).then_some(i))
        .collect();
    let mut packets = Vec::new();
    let mut repeats = Vec::new();
    let mut consumed_statuses = Vec::new();
    for (actor_index, config) in request.actors.iter().enumerate() {
        if state.actors[actor_index].hp == 0 {
            continue;
        }
        let buffs = state
            .buffs
            .get_stat_modifiers_for_actor_with_living_sources(
                actor_index,
                state.active_actor_index,
                state.mode_clock.relative_us(),
                &living_sources,
            )
            .map_err(|e| format!("Break source modifiers failed: {e:?}"))?;
        let buff = |key: &str| F::from_ratio(buffs.get(key).copied().unwrap_or(Ratio::zero()));
        let intensity = F::from_ratio(config.static_stats.break_intensity)?
            .add(buff("break_intensity")?)?
            .add(crate::gear::break_intensity::bonus(
                request,
                state,
                actor_index,
            )?)?;
        let source = crate::runtime_api::DamageSourceContext {
            time_us: state.current_time_us,
            world_time_us: state.mode_clock.relative_us(),
            config,
            actor: &state.actors[actor_index],
            actor_index,
            target_index,
            buffs: &state.buffs,
        };
        let kit = crate::registry::break_modifiers(&source)?;
        let bonus = buff("break_damage_bonus")?.add(kit.damage_bonus)?;
        let ignore = crate::runtime_api::aggregate_defense_ignore(
            crate::registry::defense_ignore(&source)?,
            buff("def_ignore")?,
        )?;
        let base_break = F::new(values::base_at_level(config.character_level)?.into(), 1)?;
        let element =
            crate::registry::get_character_descriptor_by_id(&config.character_id)?.element;
        let name = element.as_str();
        let resistance_penetration = match name {
            "COSMOS" => F::from_ratio(
                crate::weapons::echoes_on_hold::cosmos_penetration(&buffs).unwrap_or(Ratio::zero()),
            )?,
            "CHAOS" => crate::sets::diabolos::chaos_resistance_ignore(config, buff)?,
            _ => F::default(),
        };
        let resistance_key = format!("ECharacterElementType::CHARACTER_ELEMENT_TYPE_{name}");
        let target = &state.targets[target_index];
        let resistance = request.targets[target_index]
            .elemental_resistances
            .get(name)
            .copied()
            .unwrap_or(target.resistance);
        let mut damage_request = ntesim_core::combat::ExactBreakDamageRequest {
            base_break,
            intensity,
            original_cap: capacity,
            attacker_level: config.character_level,
            enemy_defense: crate::runtime_api::target_defense(
                &state.buffs,
                target,
                target_index,
                state.mode_clock.relative_us(),
            )?,
            resistance: F::from_ratio(resistance)?,
            bonus,
            shred: F::new(0, 1)?,
            ignore,
            resistance_reduction: super::state::target_resistance_reduction(
                &state.buffs,
                target_index,
                &resistance_key,
            )?
            .add(team_resistance_ignore)?
            .add(resistance_penetration)?
            .add(config.static_stats.combat_modifiers.penetration(name)?)?,
            special: F::new(1, 1)?,
        };
        // A Break packet snapshots resistance when scheduled, even if a
        // further Scorch application runs before settlement at this timestamp.
        let variants = |request: &ntesim_core::combat::ExactBreakDamageRequest, amount| {
            let split = super::hit_history::ResistanceSplit::at(state, target_index)?;
            Some((|| {
                let mut other = request.clone();
                other.resistance_reduction = split.alternate(request.resistance_reduction)?;
                let alternate = ntesim_core::combat::exact_break_damage(&other)?;
                split.amounts([amount; 2], [alternate; 2])
            })())
        };
        let damage = ntesim_core::combat::exact_break_damage(&damage_request)?;
        let packet = BreakPacket {
            trigger: trigger.clone(),
            actor_index,
            target_index,
            damage,
            variants: variants(&damage_request, damage),
            contribution: GameBreakContribution {
                generation,
                character_level: config.character_level,
                base_break,
                original_capacity: capacity,
                intensity,
                bonus,
                defense_ignore: ignore,
            },
            metadata: metadata::packet(name)?.into(),
        };
        if let Some(repeat) = kit.repeat {
            let mut extra = packet.clone();
            damage_request.bonus = bonus.add(repeat.extra_bonus)?;
            extra.contribution.bonus = damage_request.bonus;
            extra.damage = ntesim_core::combat::exact_break_damage(&damage_request)?;
            extra.variants = variants(&damage_request, extra.damage);
            repeats.extend(std::iter::repeat_n(extra, repeat.count as usize));
            if let Some((id, source)) = repeat.consumed_status {
                consumed_statuses.push((actor_index, id, source));
            }
        }
        packets.push(packet);
    }
    packets.extend(repeats);
    let count = u64::try_from(packets.len()).map_err(|_| "Break packet count overflow")?;
    sequence
        .checked_add(count)
        .ok_or("Break event sequence overflow")?;
    for (owner, id, source) in consumed_statuses {
        state.buffs.remove_owned_buff(&id, source, owner);
    }
    for packet in packets {
        *sequence += 1;
        queue.push(ScheduledGameEvent {
            time_us: state.current_time_us,
            priority: CausalPriority::ReactionOrBreak,
            seq: *sequence,
            data: GameEventData::TargetBreakDamage(Box::new(packet)),
        });
    }
    Ok(())
}

pub(super) fn settle(
    ctx: &mut super::context::EventContext<'_>,
    packet: BreakPacket,
) -> Result<(), String> {
    let target = &ctx.state.targets[packet.target_index];
    if target.hp_current == 0 {
        return Ok(());
    }
    let mut vitals = ntesim_core::state::VitalState::new(
        target.hp_current,
        target.hp_max,
        ntesim_core::state::ShieldOrder::OldestFirst,
    )
    .map_err(|e| format!("Break target vitals: {e:?}"))?;
    let rounded = packet.damage.round_u64()?;
    let outcome = vitals
        .damage(rounded)
        .map_err(|e| format!("Break HP settlement: {e:?}"))?;
    ctx.state.targets[packet.target_index].hp_current = vitals.hp();
    ctx.state.hits_settled = ctx
        .state
        .hits_settled
        .checked_add(1)
        .ok_or("Break hit count overflow")?;
    ctx.state.add_rounded_damage(rounded)?;
    let (report_command_index, autonomous_event_index) = ctx
        .state
        .origins
        .identify(ctx.request, packet.trigger.command_index())?;
    let (switch_origin, original_support) = match packet.trigger {
        BreakTrigger::Discord { switch_origin, .. } => (switch_origin, None),
        BreakTrigger::OriginalSupport(id) => {
            (super::GameSwitchOrigin::support(ctx.request, id), Some(id))
        }
        BreakTrigger::Command(id) => (super::GameSwitchOrigin::support(ctx.request, id), None),
    };
    let metadata_id = ctx.state.intern_action_packet_metadata(&packet.metadata)?;
    let hit_index = ctx.hits.len();
    let zero = F::new(0, 1)?;
    ctx.hits.push(
        SettledHit {
            parent_hit_index: None,
            autonomous_event_index,
            switch_origin,
            command_index: report_command_index,
            time_us: ctx.state.current_time_us,
            actor_index: packet.actor_index,
            target_index: packet.target_index,
            metadata_id,
            rounded_damage: rounded,
            applied_hp_loss: outcome.hp_lost,
        },
        &packet.metadata,
        || {
            use super::hit_history::{DamageRoll, VariantDraw};
            Some(match packet.variants {
                Some(variants) => DamageRoll::Variants {
                    damage: variants.ok()?,
                    draw: VariantDraw::Fixed(false),
                    overcap: false,
                },
                None => DamageRoll::Fixed,
            })
        },
        || HitDetails {
            active_actor_index: ctx.state.active_actor_index,
            cast_instance: None,
            damage_base_override: None,
            control_applications: Vec::new(),
            break_contribution: Some(packet.contribution),
            scaling_stat: super::NativeScalingStat::Atk,
            scaling_rate: Ratio::zero(),
            static_general_damage_bonus: zero,
            static_element_damage_bonus: zero,
            static_mental_damage_bonus: zero,
            non_crit_damage: packet.damage,
            crit_damage: packet.damage,
            crit_rate: Ratio::zero(),
            critical: false,
            damage: packet.damage,
            crit_sample: None,
        },
    );
    crate::registry::observe_applied_hp(ctx.state, original_support, &packet.metadata, ctx.hits)?;
    ctx.trace.detail(|| GameEventReceipt {
        time_us: ctx.state.current_time_us,
        phase: "ReactionOrBreak".into(),
        event_kind: "break_damage".into(),
        active_actor: ctx.state.active_actor_index,
        hit_index: Some(hit_index),
        from_actor: Some(packet.actor_index),
        to_actor: None,
        energy_change: None,
        energy_fanout: None,
        data: Some(GameEventPayload {
            target_index: Some(packet.target_index),
            ..Default::default()
        }),
    });
    crate::gear::on_target_break_damage(
        &mut crate::runtime_api::CallbackContext {
            state: ctx.state,
            request: ctx.request,
            queue: ctx.queue,
            sequence: ctx.sequence,
            trace: ctx.trace,
        },
        packet.target_index,
    )?;
    if outcome.died {
        observe_defeat(ctx, packet.actor_index, packet.target_index)?;
    }
    Ok(())
}

fn observe_defeat(
    ctx: &mut super::context::EventContext<'_>,
    owner: usize,
    target: usize,
) -> Result<(), String> {
    crate::registry::on_party_target_defeated(
        &mut crate::runtime_api::CallbackContext {
            state: ctx.state,
            request: ctx.request,
            queue: ctx.queue,
            sequence: ctx.sequence,
            trace: ctx.trace,
        },
        owner,
        target,
    )?;
    crate::characters::team::on_target_defeated(ctx.request, ctx.state, target, ctx.trace)?;
    for (config, actor) in ctx.request.actors.iter().zip(&mut ctx.state.actors) {
        crate::registry::on_target_defeated(config, actor, ctx.state.current_time_us)?;
    }
    crate::gear::on_target_defeated(
        &mut crate::runtime_api::CallbackContext {
            state: ctx.state,
            request: ctx.request,
            queue: ctx.queue,
            sequence: ctx.sequence,
            trace: ctx.trace,
        },
        owner,
        target,
    )?;
    super::reactions::clear_target_statuses(&mut ctx.state.buffs, target);
    Ok(())
}
