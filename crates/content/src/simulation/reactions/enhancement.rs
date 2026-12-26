//! Blackbird and Nitsa share the Nova damage ledger rules and fixed damage GE.
use crate::characters::RuntimeState;
use crate::runtime_api::NovaEndEffect;
use crate::simulation::{
    ExactFraction, GameActorConfig, GameScenarioRequest,
    metadata::ActionPacketMetadata,
    state::{ActorRuntime, GameSimulatorState},
};

pub(crate) const PACKET: &str = "GE_Reaction_4_new_1042_Damage";
pub(crate) type Ledger = std::collections::BTreeMap<(usize, u64), Accumulator>;

#[derive(Clone, Debug)]
pub(crate) struct Accumulator {
    until_world_us: u64,
    triggering_support: Option<usize>,
    applied_hp: u128,
    companion_hp: Vec<u128>,
    cap: ExactFraction,
    ratio: ExactFraction,
    ability: &'static str,
    reapply: bool,
}

fn ledger(actor: &mut ActorRuntime) -> Option<&mut Ledger> {
    match &mut actor.character {
        RuntimeState::Blackbird(state) => Some(&mut state.nova),
        RuntimeState::Nitsa(state) => Some(&mut state.reactions.nova),
        _ => None,
    }
}

pub(crate) fn validate(
    request: &GameScenarioRequest,
    state: &GameSimulatorState,
) -> Result<bool, String> {
    let mut enabled = false;
    for (owner, actor) in request.actors.iter().enumerate() {
        enabled |= policy(actor, &state.actors[owner])?.is_some();
    }
    Ok(enabled)
}

struct Policy {
    ability: &'static str,
    ratio: ExactFraction,
    cap_multiple: u128,
}

// DT_ReactionExtendDataTable rows 1042 and 1078. Only the larger capped
// contribution applies, so neither the ratio nor the cap alone picks a winner.
fn policy(config: &GameActorConfig, actor: &ActorRuntime) -> Result<Option<Policy>, String> {
    if actor.hp == 0 {
        return Ok(None);
    }
    Ok(match &actor.character {
        RuntimeState::Nitsa(state) if state.breakthrough >= 2 => Some(Policy {
            ability: crate::characters::nitsa::reactions::PASSIVE,
            ratio: ExactFraction::new(3, 25)?,
            cap_multiple: 800,
        }),
        RuntimeState::Blackbird(_)
            if ntesim_data::skill_levels::breakthrough(
                &config.character_id,
                config.character_level,
                config.character_max_level,
            )? >= 2 =>
        {
            Some(Policy {
                ability: "GA_BlackBird_Passive_1",
                ratio: ExactFraction::new(1, 5)?,
                cap_multiple: 1000,
            })
        }
        _ => None,
    })
}

pub(crate) fn create(
    request: &GameScenarioRequest,
    state: &mut GameSimulatorState,
    target: usize,
    generation: u64,
    triggering_support: Option<usize>,
    until_us: u64,
    reapply: bool,
) -> Result<(), String> {
    let until_world_us = state
        .mode_clock
        .relative_us()
        .checked_add(until_us.saturating_sub(state.current_time_us))
        .ok_or("Nova world deadline overflow")?;
    for (owner, config) in request.actors.iter().enumerate() {
        let actor = &mut state.actors[owner];
        let Some(policy) = policy(config, actor)? else {
            continue;
        };
        ledger(actor).ok_or("missing Nova owner ledger")?.insert(
            (target, generation),
            Accumulator {
                until_world_us,
                triggering_support,
                applied_hp: 0,
                companion_hp: Vec::new(),
                cap: ExactFraction::new(
                    u128::from(config.static_stats.base_atk) * policy.cap_multiple,
                    1,
                )?,
                ratio: policy.ratio,
                ability: policy.ability,
                reapply,
            },
        );
    }
    Ok(())
}

pub(crate) fn observe(
    state: &mut GameSimulatorState,
    target: usize,
    original_support: Option<usize>,
    metadata: &ActionPacketMetadata,
    applied_hp: u64,
    companion_damage: &[u64],
) -> Result<(), String> {
    if applied_hp == 0
        || matches!(
            metadata.packet.damage_effect_id.as_str(),
            "ntesim.reaction.nova"
                | "Buff_Reaction_4_new"
                | "GE_Player_Eri044_Spread_Damage"
                | PACKET
        )
        || metadata
            .packet
            .semantic_tags
            .contains("State.Damage.SpecialSettlement")
    {
        return Ok(());
    }
    let now = state.mode_clock.relative_us();
    for actor in &mut state.actors {
        if actor.hp == 0 {
            continue;
        }
        let Some(entries) = ledger(actor) else {
            continue;
        };
        for ((recipient, _), entry) in entries {
            if *recipient == target
                && now < entry.until_world_us
                && original_support.is_none_or(|id| entry.triggering_support != Some(id))
            {
                // Another action or a playback can share the original Support
                // command. Keep those hits and preserve each lane's applied HP.
                if !companion_damage.is_empty() {
                    entry.companion_hp.resize(companion_damage.len(), 0);
                    for (total, &amount) in entry.companion_hp.iter_mut().zip(companion_damage) {
                        *total = total
                            .checked_add(u128::from(amount))
                            .ok_or("Nova HP accumulator overflow")?;
                    }
                }
                entry.applied_hp = entry
                    .applied_hp
                    .checked_add(u128::from(applied_hp))
                    .ok_or("Nova HP accumulator overflow")?;
            }
        }
    }
    Ok(())
}

pub(crate) fn end(
    request: &GameScenarioRequest,
    state: &mut GameSimulatorState,
    owner: usize,
    target: usize,
    generation: u64,
    status_ended: bool,
) -> Result<Option<NovaEndEffect>, String> {
    let actor = &mut state.actors[owner];
    let Some(entry) = ledger(actor).and_then(|entries| entries.remove(&(target, generation)))
    else {
        return Ok(None);
    };
    if !status_ended || policy(&request.actors[owner], actor)?.is_none() {
        return Ok(None);
    }
    let pending = |hp| -> Result<ExactFraction, String> {
        let amount = ExactFraction::new(hp, 1)?.mul(entry.ratio)?;
        Ok(if super::fraction_greater(&amount, &entry.cap)? {
            entry.cap
        } else {
            amount
        })
    };
    Ok(Some(NovaEndEffect {
        owner_actor_index: owner,
        pending_damage: pending(entry.applied_hp)?,
        companion_damage: entry
            .companion_hp
            .into_iter()
            .map(pending)
            .collect::<Result<_, _>>()?,
        damage_effect_id: PACKET,
        ability_id: entry.ability,
        reapply: entry.reapply,
    }))
}

pub(super) fn strongest(
    effects: Vec<NovaEndEffect>,
    mut group: Option<&mut crate::simulation::runtime::TrialGroup>,
) -> Result<Option<NovaEndEffect>, String> {
    let mut effects = effects.into_iter();
    let Some(mut best) = effects.next() else {
        return Ok(None);
    };
    for mut candidate in effects {
        // Compare before rounding. Even equal rounded hits can have different
        // owners, changing the level and Cycle Intensity of the child Nova.
        let wins = |damage: ExactFraction, other: ExactFraction| -> Result<bool, String> {
            Ok(super::fraction_greater(&damage, &other)?
                || (damage == other && candidate.ability_id < best.ability_id))
        };
        let replace = wins(candidate.pending_damage, best.pending_damage)?;
        if let Some(group) = group.as_deref_mut() {
            for (index, (&damage, &other)) in candidate
                .companion_damage
                .iter()
                .zip(&best.companion_damage)
                .enumerate()
            {
                if wins(damage, other)? != replace {
                    group.mark_divergent(index);
                }
            }
        }
        if replace {
            std::mem::swap(&mut best, &mut candidate);
        }
    }
    Ok(Some(best))
}
