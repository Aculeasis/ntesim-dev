//! Compact trials within a chunk can share the live scheduler while control flow,
//! resources and contact predicates are identical. Only crit draws, damage,
//! target HP and excess healing may vary. Every lane starts from the same request.
//! No trace or mutable state survives the group.
use super::{DamageTotals, GameScenarioRequest, SettledHit};
use crate::simulation::{
    ExactFraction, hit_history::DamageRoll, reactions::ReactionRuntime, state::GameSimulatorState,
};

pub(super) struct Lane {
    pub(super) column: usize,
    pub(super) seed: u64,
    pub(super) healing: [f64; 3],
    divergent: bool,
}

pub(in crate::simulation) struct TrialGroup {
    // One contiguous row per hit since the last event boundary. A child
    // packet can read its parent before receipts are reduced to totals.
    event_damage: Vec<u64>,
    first_hit: usize,
    actor_streams: Vec<Vec<crate::rng::Stream>>,
    scorch_streams: Vec<Vec<crate::rng::Stream>>,
    lanes: Vec<Lane>,
}

impl TrialGroup {
    pub(in crate::simulation::runtime) fn start(
        request: &GameScenarioRequest,
        state: &GameSimulatorState,
        companions: &[u64],
    ) -> Result<Option<Box<Self>>, String> {
        if companions.is_empty()
            || !state
                .actors
                .iter()
                .zip(&request.actors)
                .all(|(actor, config)| {
                    actor
                        .character
                        .shares_hit_control(config, request.targets.len())
                        && config
                            .gear_procs
                            .iter()
                            .all(crate::gear::GearProcConfig::shares_hit_control)
                })
        {
            return Ok(None);
        }
        if request.targets.iter().any(|t| t.hp_current <= t.hp_max / 2) {
            return Ok(None);
        }
        let mut actor_streams = Vec::with_capacity(request.actors.len());
        let mut scorch_streams = Vec::with_capacity(request.actors.len());
        let streams = |selector: Option<u64>| -> Result<Vec<_>, String> {
            let Some(selector) = selector else {
                return Ok(Vec::new());
            };
            companions
                .iter()
                .map(|&seed| crate::rng::Stream::new(seed, selector))
                .collect()
        };
        for (slot, actor) in request.actors.iter().enumerate() {
            let selector = request
                .stochastic_crit
                .as_ref()
                .and_then(|policy| policy.actor_sequences.get(&actor.character_id))
                .copied();
            actor_streams.push(streams(selector)?);
            scorch_streams.push(streams(ReactionRuntime::scorch_selector(slot))?);
        }
        Ok(Some(Box::new(Self {
            event_damage: Vec::with_capacity(companions.len()),
            first_hit: 0,
            actor_streams,
            scorch_streams,
            lanes: companions
                .iter()
                .enumerate()
                .map(|(index, &seed)| Lane {
                    column: index + 1,
                    seed,
                    healing: [0.; 3],
                    divergent: false,
                })
                .collect(),
        })))
    }

    /// The primary resolves combat normally. Advance each additional stream
    /// here, before any observer can consume the applied damage. A failed
    /// speculative calculation only invalidates the additional lanes.
    pub(in crate::simulation) fn settle(
        &mut self,
        hit: &SettledHit,
        roll: DamageRoll,
    ) -> Option<()> {
        if hit.rounded_damage != hit.applied_hp_loss {
            return None;
        }
        let width = self.lanes.len();
        match roll {
            DamageRoll::Fixed => self
                .event_damage
                .resize(self.event_damage.len() + width, hit.rounded_damage),
            DamageRoll::Actor { rate, damage } => {
                let streams = self.actor_streams.get_mut(hit.actor_index)?;
                if streams.len() != width {
                    return None;
                }
                for stream in streams {
                    let draw = stream.uniform_value(rate.denominator).ok()?;
                    self.event_damage
                        .push(damage[usize::from(draw < rate.numerator)]);
                }
            }
            DamageRoll::Scorch { damage } => {
                let streams = self.scorch_streams.get_mut(hit.actor_index)?;
                if streams.len() != width {
                    return None;
                }
                for stream in streams {
                    self.event_damage
                        .push(damage[usize::from(stream.uniform_value(2).ok()? == 0)]);
                }
            }
            DamageRoll::ScaledParent {
                factor,
                parent_damage,
            } => {
                // Typically only the other crit outcome needs a second exact multiplication.
                let parent = hit.parent_hit_index?.checked_sub(self.first_hit)?;
                let mut alternate = None;
                for index in 0..width {
                    let amount = *self.event_damage.get(parent * width + index)?;
                    let scaled = if amount == parent_damage {
                        hit.rounded_damage
                    } else if let Some((previous, scaled)) = alternate
                        && previous == amount
                    {
                        scaled
                    } else {
                        let scaled = ExactFraction::try_new(u128::from(amount), 1)
                            .ok()?
                            .try_mul(factor)
                            .ok()?
                            .try_round_u64()
                            .ok()?;
                        alternate = Some((amount, scaled));
                        scaled
                    };
                    if (scaled == 0) != (hit.rounded_damage == 0) {
                        return None;
                    }
                    self.event_damage.push(scaled);
                }
            }
            DamageRoll::Pending(amounts) => {
                if amounts.len() != width {
                    return None;
                }
                for amount in amounts {
                    let rounded = amount.try_round_u64().ok()?;
                    if (rounded == 0) != (hit.rounded_damage == 0) {
                        return None;
                    }
                    self.event_damage.push(rounded);
                }
            }
        }
        Some(())
    }

    // Keep column indices stable until finish. Unmatched seeds can then
    // share a separate execution with their own control flow.
    pub(in crate::simulation) fn mark_divergent(&mut self, index: usize) {
        self.lanes[index].divergent = true;
    }

    pub(in crate::simulation) fn last_damage(&self) -> &[u64] {
        &self.event_damage[self.event_damage.len() - self.lanes.len()..]
    }

    pub(super) fn damage(&self, index: usize) -> &[u64] {
        let start = (index - self.first_hit) * self.lanes.len();
        &self.event_damage[start..start + self.lanes.len()]
    }

    pub(super) fn finish_event(&mut self, hits: usize) {
        self.event_damage.clear();
        self.first_hit = hits;
    }

    /// A different overheal is observable, but does not change combat.
    /// Only share the event when every recipient ends at the same HP.
    pub(super) fn record_heal(
        &mut self,
        heal: &crate::simulation::GameHealingReceipt,
        bases: Option<&[ExactFraction]>,
    ) -> Option<()> {
        for (index, lane) in self.lanes.iter_mut().enumerate() {
            let gross = if let Some(bases) = bases {
                let gross = ntesim_core::combat::exact::exact_healing(
                    *bases.get(index)?,
                    heal.outgoing_bonus,
                    heal.incoming_bonus,
                )
                .ok()?
                .try_round_u64()
                .ok()?;
                // Positive excess proves the primary filled the recipient.
                // With zero excess we cannot infer its missing HP.
                if gross < heal.applied || (heal.excess == 0 && gross != heal.gross) {
                    return None;
                }
                gross
            } else {
                heal.gross
            };
            lane.healing[0] += gross as f64;
            lane.healing[1] += heal.applied as f64;
            lane.healing[2] += (gross - heal.applied) as f64;
        }
        Some(())
    }

    pub(super) fn finish(self, damage: &DamageTotals, state: &GameSimulatorState) -> Vec<Lane> {
        if !damage.safe_for_group(state) {
            return Vec::new();
        }
        let mut lanes = self.lanes;
        lanes.retain(|lane| {
            !lane.divergent
                && state
                    .actors
                    .iter()
                    .enumerate()
                    .all(|(slot, actor)| actor.equipment.matches_group_selections(lane.seed, slot))
        });
        lanes
    }
}
