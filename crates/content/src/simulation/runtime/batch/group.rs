//! Adjacent compact trials can share the live scheduler while control flow,
//! resources and contact predicates are identical. Only crit draws, damage
//! and remaining target HP may vary. Every lane starts from the same request.
//! No trace or mutable state survives the group.
use super::{CompletedSourceTrial, DamageTotals, GameScenarioRequest, SettledHit, SourceIds};
use crate::simulation::{
    ExactFraction, hit_history::DamageRoll, reactions::ReactionRuntime, state::GameSimulatorState,
};

struct Lane {
    seed: u64,
    rng: Option<crate::rng::Rng>,
    reactions: ReactionRuntime,
    totals: DamageTotals,
}

pub(in crate::simulation) struct TrialGroup {
    // One contiguous row per hit since the last event boundary. A child
    // packet can read its parent before receipts are reduced to totals.
    event_damage: Vec<u64>,
    first_hit: usize,
    streams: Vec<String>,
    damage_limits: Vec<u128>,
    lanes: Vec<Lane>,
}

impl TrialGroup {
    pub(in crate::simulation::runtime) fn start(
        request: &GameScenarioRequest,
        state: &GameSimulatorState,
        count: u64,
    ) -> Result<Option<Box<Self>>, String> {
        if count <= 1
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
        // HP only decreases. Above half HP no target dies, no settlement
        // clips damage, and all admitted low-HP conditions stay false.
        let Some(damage_limits) = request
            .targets
            .iter()
            .map(|t| t.hp_current.checked_sub(t.hp_max / 2 + 1).map(u128::from))
            .collect::<Option<Vec<_>>>()
        else {
            return Ok(None);
        };
        let mut lanes = Vec::with_capacity((count - 1) as usize);
        for offset in 1..count {
            let seed = request.seed.checked_add(offset).ok_or("seed overflow")?;
            lanes.push(Lane {
                seed,
                rng: request
                    .stochastic_crit
                    .as_ref()
                    .map(|p| crate::rng::Rng::new(seed, p.actor_sequences.clone()))
                    .transpose()?,
                reactions: ReactionRuntime::new(seed),
                totals: DamageTotals::new(request),
            });
        }
        Ok(Some(Box::new(Self {
            event_damage: Vec::with_capacity(lanes.len()),
            first_hit: 0,
            streams: request
                .actors
                .iter()
                .map(|a| a.character_id.clone())
                .collect(),
            damage_limits,
            lanes,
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
        // The primary already resolved one parent amount. Typically only
        // the other crit outcome needs a second exact multiplication.
        let mut alternate = None;
        for (index, lane) in self.lanes.iter_mut().enumerate() {
            let amount = match &roll {
                DamageRoll::Fixed => hit.rounded_damage,
                DamageRoll::Actor { rate, damage } => {
                    let stream = &self.streams[hit.actor_index];
                    let draw = lane
                        .rng
                        .as_mut()?
                        .uniform_value(stream, rate.denominator)
                        .ok()?;
                    damage[usize::from(draw < rate.numerator)]
                }
                DamageRoll::Scorch { damage } => {
                    let (crit, _) = lane.reactions.sample_scorch(hit.actor_index, false).ok()?;
                    damage[usize::from(crit)]
                }
                DamageRoll::ScaledParent {
                    factor,
                    parent_damage,
                } => {
                    let parent = hit.parent_hit_index?.checked_sub(self.first_hit)?;
                    let amount = *self.event_damage.get(parent * width + index)?;
                    if amount == *parent_damage {
                        hit.rounded_damage
                    } else if let Some((previous, scaled)) = alternate
                        && previous == amount
                    {
                        scaled
                    } else {
                        let scaled = ExactFraction::try_new(u128::from(amount), 1)
                            .ok()?
                            .try_mul(*factor)
                            .ok()?
                            .try_round_u64()
                            .ok()?;
                        alternate = Some((amount, scaled));
                        scaled
                    }
                }
                DamageRoll::Pending(amounts) => *amounts.get(index)?,
            };
            if (amount == 0) != (hit.rounded_damage == 0) {
                return None;
            }
            self.event_damage.push(amount);
        }
        Some(())
    }

    pub(in crate::simulation) fn last_damage(&self) -> &[u64] {
        &self.event_damage[self.event_damage.len() - self.lanes.len()..]
    }

    pub(super) fn record(
        &mut self,
        hit: &SettledHit,
        index: usize,
        source: usize,
    ) -> Result<(), String> {
        let start = (index - self.first_hit) * self.lanes.len();
        for (i, lane) in self.lanes.iter_mut().enumerate() {
            lane.totals
                .record(hit, source, self.event_damage[start + i])?;
        }
        Ok(())
    }

    pub(super) fn finish_event(&mut self, hits: usize) {
        self.event_damage.clear();
        self.first_hit = hits;
    }

    pub(super) fn finish(
        self,
        common: &CompletedSourceTrial,
        sources: &SourceIds,
        first: &DamageTotals,
        out: &mut Vec<CompletedSourceTrial>,
    ) -> Result<(), String> {
        // Check the whole group before releasing any rows. If even one
        // lane could cross a threshold, run the other seeds individually.
        if std::iter::once(first)
            .chain(self.lanes.iter().map(|lane| &lane.totals))
            .any(|totals| {
                totals
                    .by_target
                    .iter()
                    .zip(&self.damage_limits)
                    .any(|(damage, limit)| damage > limit)
            })
        {
            return Ok(());
        }
        out.reserve(self.lanes.len() + 1);
        for lane in self.lanes {
            let mut row = common.clone();
            row.seed = lane.seed;
            out.push(lane.totals.finish(sources, row)?);
        }
        Ok(())
    }
}
