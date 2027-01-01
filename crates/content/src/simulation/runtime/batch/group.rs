//! Compact trials within a chunk can share the live scheduler while control flow,
//! and contact predicates are identical. Variable resources and modifiers
//! are tracked per seed until a combat decision requires a separate schedule.
//! No trace or mutable state survives the group.
use super::{DamageTotals, GameScenarioRequest, SettledHit};
use crate::simulation::{
    ExactFraction, hit_history::DamageRoll, reactions::ReactionRuntime, state::GameSimulatorState,
};

pub(super) struct Lane {
    pub(super) column: usize,
    pub(super) seed: u64,
    pub(super) healing: [f64; 3],
    pub(super) events: usize,
    pub(super) overcap_damage: std::collections::BTreeMap<usize, (u128, u128)>,
    divergent: bool,
    nova_choices: u64,
}

pub(in crate::simulation) struct TrialGroup {
    // One contiguous row per hit since the last event boundary. A child
    // packet can read its parent before receipts are reduced to totals.
    event_damage: Vec<u64>,
    first_hit: usize,
    actor_streams: Vec<Vec<crate::rng::Stream>>,
    scorch_streams: Vec<Vec<crate::rng::Stream>>,
    lanes: Vec<Lane>,
    max_events: u64,
}

impl TrialGroup {
    pub(in crate::simulation::runtime) fn start(
        request: &GameScenarioRequest,
        state: &mut GameSimulatorState,
        companions: &[u64],
        max_events: u64,
    ) -> Result<Option<Box<Self>>, String> {
        if companions.is_empty()
            || !state
                .actors
                .iter()
                .zip(&request.actors)
                .all(|(actor, config)| {
                    actor.character.shares_hit_control(
                        config,
                        request.targets.len(),
                        request.actors.len() == 1,
                    ) && config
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
        state.reactions.temperance =
            crate::characters::adler::temperance::Group::start(request, companions)?;
        if !crate::characters::chiz::grouped::start(state, companions) {
            return Ok(None);
        }
        Ok(Some(Box::new(Self {
            max_events,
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
                    events: 0,
                    overcap_damage: Default::default(),
                    divergent: false,
                    nova_choices: 0,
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
            DamageRoll::Variants {
                damage,
                draw,
                overcap,
            } => {
                use crate::simulation::hit_history::VariantDraw;
                if damage.len() != width {
                    return None;
                }
                for (i, pair) in damage.into_iter().enumerate() {
                    let critical = match draw {
                        VariantDraw::Fixed(crit) => crit,
                        VariantDraw::Actor(rate) => {
                            self.actor_streams
                                .get_mut(hit.actor_index)?
                                .get_mut(i)?
                                .uniform_value(rate.denominator)
                                .ok()?
                                < rate.numerator
                        }
                        VariantDraw::Scorch => {
                            self.scorch_streams
                                .get_mut(hit.actor_index)?
                                .get_mut(i)?
                                .uniform_value(2)
                                .ok()?
                                == 0
                        }
                    };
                    let amount = pair[usize::from(critical)];
                    if (amount == 0) != (hit.rounded_damage == 0) {
                        return None;
                    }
                    if overcap && amount != hit.rounded_damage {
                        let delta = self.lanes[i]
                            .overcap_damage
                            .entry(hit.actor_index)
                            .or_default();
                        delta.0 += u128::from(hit.rounded_damage);
                        delta.1 += u128::from(amount);
                    }
                    self.event_damage.push(amount);
                }
            }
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

    // Keep the last 64 Nova comparisons as a retry key. Even when an older
    // disagreement shifts out, it must still exclude the lane from this run.
    pub(in crate::simulation) fn record_nova_choice(&mut self, index: usize, differs: bool) {
        let lane = &mut self.lanes[index];
        lane.divergent |= differs;
        lane.nova_choices = (lane.nova_choices << 1) | u64::from(differs);
    }

    pub(in crate::simulation) fn last_damage(&self) -> &[u64] {
        &self.event_damage[self.event_damage.len() - self.lanes.len()..]
    }

    pub(in crate::simulation) fn damage(&self, index: usize) -> &[u64] {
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

    pub(super) fn finish(
        self,
        damage: &DamageTotals,
        state: &GameSimulatorState,
        events: usize,
        retry: &mut Vec<Vec<u64>>,
    ) -> Vec<Lane> {
        if !damage.safe_for_group(state) {
            return Vec::new();
        }
        let mut buckets = std::collections::BTreeMap::<(Vec<u64>, u64, u64), Vec<u64>>::new();
        let mut arc_split = false;
        let mut lanes = self.lanes;
        lanes.retain_mut(|lane| {
            let index = lane.column - 1;
            if !crate::characters::chiz::grouped::matches(state, index) {
                return false;
            }
            lane.events = events;
            let mut break_split = 0;
            if let Some(group) = &state.reactions.temperance {
                if let Some(count) = group.finish(index, state.mode_clock.relative_us(), events) {
                    if count as u64 > self.max_events {
                        return false;
                    }
                    lane.events = count;
                } else {
                    break_split = group.break_choices(index);
                    lane.divergent = true;
                }
            }
            let mut prefix = Vec::new();
            let mut matches = true;
            for (slot, actor) in state.actors.iter().enumerate() {
                let Ok(same) =
                    actor
                        .equipment
                        .matches_group_selections(lane.seed, slot, &mut prefix)
                else {
                    // A speculative draw error leaves this seed for ordinary execution.
                    return false;
                };
                matches &= same;
            }
            arc_split |= !matches;
            if !matches || lane.divergent {
                buckets
                    .entry((prefix, lane.nova_choices, break_split))
                    .or_default()
                    .push(lane.seed);
                return false;
            }
            true
        });
        // A shared Arc prefix alone says nothing about Nova ownership.
        // Recheck each distinct set of choices against its own live primary.
        for ((_, nova, break_split), seeds) in buckets {
            if seeds.len() > 1 && (!lanes.is_empty() || arc_split || nova != 0 || break_split != 0)
            {
                retry.push(seeds);
            }
        }
        lanes
    }
}
