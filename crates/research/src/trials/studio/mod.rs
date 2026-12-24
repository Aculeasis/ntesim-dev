//! Rust-owned streaming Studio observations shared by native and WASM consumers.
use ntesim_content::simulation::analysis::{
    FIRST_BUCKET_US, MAX_DAMAGE_BINS, damage_bin_count, merge_damage_bins,
};
use ntesim_content::simulation::{GameScenarioReport, GameScenarioRequest};
use ntesim_contracts::{ENGINE_SOURCE_SHA256, ENGINE_VERSION, Quality};
use std::collections::{BTreeMap, HashSet};

mod columns;
mod model;
mod observe;
mod snapshot;
mod statistics;
use columns::{Columns, Row};
use model::*;
pub use model::{
    Aggregate, AggregateMetrics, CritObservation, Observation, ReactionAggregate, Sample, Values,
};
pub use observe::{ObservedTrial, execute_trials, observe, observe_batch};
use statistics::{CompensatedSum, Statistics, summarize};

pub struct Collector {
    crit_overcap: Vec<CritObservation>,
    request: GameScenarioRequest,
    combat_setup_sha256: String,
    requested: u64,
    rows: Vec<Row>,
    columns: Columns,
    seen: HashSet<u64>,
    bucket_us: u64,
    quality: Quality,
}

impl Collector {
    pub fn new(request: GameScenarioRequest, requested: u64) -> Result<Self, String> {
        let horizon = request.relative_duration_us as f64 / 1e6;
        if requested == 0 || horizon <= 0. {
            return Err("trials and duration must be positive".into());
        }
        Ok(Self {
            combat_setup_sha256: request.aggregation_setup_sha256()?,
            columns: Columns::new(request.actors.len()),
            crit_overcap: if request.relaxed_crit {
                vec![Default::default(); request.actors.len()]
            } else {
                Vec::new()
            },
            request,
            requested,
            rows: Vec::new(),
            seen: HashSet::new(),
            bucket_us: FIRST_BUCKET_US,
            quality: Quality::Incomplete,
        })
    }

    pub fn completed(&self) -> usize {
        self.rows.len()
    }

    fn accepts_seed(&self, seed: u64) -> bool {
        seed >= self.request.seed
            && (seed - self.request.seed) < self.requested
            && !self.seen.contains(&seed)
    }

    pub fn add(&mut self, report: &GameScenarioReport) -> Result<(), String> {
        if self.rows.len() as u64 >= self.requested
            || report.content_id != self.request.content_id
            || report.relative_duration_us != self.request.relative_duration_us
            || report.absolute_limit_us != self.request.absolute_limit_us
            || report.clock_contract != self.request.clock_contract
            || report.timer_policy != self.request.timer_policy
            || !self.accepts_seed(report.seed)
            || report.engine_version != ENGINE_VERSION
            || report.engine_source_sha256 != ENGINE_SOURCE_SHA256
            || report.combat_setup_sha256 != self.combat_setup_sha256
        {
            return Err("Report identity differs from the declared combat setup or engine".into());
        }
        let is_sample = report.seed == self.request.seed;
        let row = observe::observe(&self.request, report, is_sample)?;
        self.add_observation(row)
    }

    pub fn add_observation(&mut self, row: Observation) -> Result<(), String> {
        self.add_chunk([row])
    }

    pub fn add_observations(&mut self, rows: Vec<Observation>) -> Result<(), String> {
        self.add_chunk(rows)
    }

    fn add_chunk(
        &mut self,
        chunk: impl AsRef<[Observation]> + IntoIterator<Item = Observation>,
    ) -> Result<(), String> {
        let rows = chunk.as_ref();
        let Some(first) = rows.first() else {
            return Ok(());
        };
        let remaining = self.requested.saturating_sub(self.rows.len() as u64);
        if rows.len() as u64 > remaining {
            return Err("observation seed mismatch or limit reached".into());
        }
        let expected_quality = if self.rows.is_empty() {
            first.quality.clone()
        } else {
            self.quality.clone()
        };
        let mut chunk_seeds = HashSet::new();
        let mut target_us = self.bucket_us;
        let mut crit_overcap = self.crit_overcap.clone();
        for row in rows {
            let seed = row.sample.seed;
            if !self.accepts_seed(seed) || (rows.len() > 1 && !chunk_seeds.insert(seed)) {
                return Err("observation seed mismatch or limit reached".into());
            }
            if row.quality != expected_quality {
                return Err("trial quality differs from the first execution".into());
            }
            self.validate_observation(row)?;
            if row.crit_overcap.len() != crit_overcap.len() {
                return Err("CRIT statistics slot count mismatch".into());
            }
            for ((total, slot), actor) in crit_overcap
                .iter_mut()
                .zip(&row.crit_overcap)
                .zip(&row.actors)
            {
                let hits = actor["hits"];
                let stats = &slot.stats;
                if hits.fract() != 0.
                    || hits > ntesim_contracts::MAX_SAFE_INTEGER as f64
                    || stats.eligible_hits > hits as u64
                    || slot.actor_damage as f64 != actor["damage"]
                    || stats.over_damage > slot.actor_damage
                    || (stats.over_hits == hits as u64 && stats.over_damage != slot.actor_damage)
                    || !stats.is_consistent()
                {
                    return Err("Invalid CRIT statistics".into());
                }
                total.actor_damage = total
                    .actor_damage
                    .checked_add(slot.actor_damage)
                    .ok_or("actor damage overflow")?;
                total.stats.merge(stats)?;
            }
            target_us = target_us.max(row.bucket_us);
        }

        // The entire chunk is validated. Only now may we re-bin the prefix
        // or append metrics that will be visible to subsequent snapshots.
        if target_us > self.bucket_us {
            for previous in &mut self.rows {
                previous.bins.coarsen(self.bucket_us, target_us);
            }
        }
        for mut row in chunk {
            Self::coarsen(&mut row.bins, row.bucket_us, target_us);
            self.seen.insert(row.sample.seed);
            self.rows.push(self.columns.append(self.rows.len(), row));
        }
        self.crit_overcap = crit_overcap;
        self.bucket_us = target_us;
        self.quality = expected_quality;
        Ok(())
    }

    fn coarsen(bins: &mut Vec<u128>, mut width: u64, target_us: u64) {
        while width < target_us {
            merge_damage_bins(bins).expect("validated bin sum fits u128");
            width *= 2;
        }
    }

    fn validate_observation(&self, row: &Observation) -> Result<(), String> {
        let mut wait_us = 0u64;
        for (i, warning) in row.rotation_warnings.iter().enumerate() {
            if warning.affected_trials != 1
                || warning.actors.is_empty()
                || row.rotation_warnings[..i]
                    .iter()
                    .any(|other| other.category == warning.category)
            {
                return Err("Invalid rotation warning group.".into());
            }
            for (j, actor) in warning.actors.iter().enumerate() {
                if actor.actor_index >= self.request.actors.len()
                    || actor.affected_trials != 1
                    || warning.actors[..j]
                        .iter()
                        .any(|other| other.actor_index == actor.actor_index)
                    || actor.lines.is_empty()
                    || actor.lines.len() > 5
                    || actor.lines.contains(&0)
                    || actor.skipped > ntesim_contracts::MAX_SAFE_INTEGER
                {
                    return Err("Invalid actor rotation warning.".into());
                }
                wait_us = wait_us
                    .checked_add(actor.wait_us)
                    .ok_or("Rotation wait overflow.")?;
            }
        }
        if wait_us > row.sample.absolute_elapsed_us {
            return Err("Rotation waits exceed elapsed time.".into());
        }
        let total = row
            .bins
            .iter()
            .try_fold(0_u128, |sum, value| sum.checked_add(*value))
            .ok_or("rounded observation total overflow")?;
        if !row.crit_overcap.is_empty()
            && row
                .crit_overcap
                .iter()
                .try_fold(0_u128, |sum, slot| sum.checked_add(slot.actor_damage))
                != Some(total)
        {
            return Err("Actor damage differs from damage bins".into());
        }
        let field_totals =
            row.field_times
                .iter()
                .try_fold((0_u64, 0_u64), |(relative, absolute), pair| {
                    let (r, a) = (pair.relative?, pair.absolute?);
                    (r <= a).then_some((relative.checked_add(r)?, absolute.checked_add(a)?))
                });
        if row.bucket_us < FIRST_BUCKET_US
            || !row.bucket_us.is_multiple_of(FIRST_BUCKET_US)
            || !(row.bucket_us / FIRST_BUCKET_US).is_power_of_two()
            || row.sample.absolute_elapsed_us.div_ceil(row.bucket_us) > MAX_DAMAGE_BINS
            || row.bins.len() != damage_bin_count(row.sample.absolute_elapsed_us, row.bucket_us)
            || row.sample.relative_elapsed_us > row.sample.absolute_elapsed_us
            || row.sample.absolute_elapsed_us > self.request.absolute_limit_us
            || !row.sample.damage.is_finite()
            || row.sample.damage < 0.
            || row.sample.dps.relative.is_some_and(|rate| {
                !rate.is_finite()
                    || row.sample.relative_elapsed_us == 0
                    || rate != row.sample.damage / row.sample.relative_seconds()
            })
            || row.sample.dps.absolute.is_some_and(|rate| {
                !rate.is_finite()
                    || row.sample.absolute_elapsed_us == 0
                    || rate != row.sample.damage / row.sample.absolute_seconds()
            })
            || (row.sample.relative_elapsed_us == 0
                && (row.sample.dps.relative.is_some()
                    || row.sample.eps.relative.is_some()
                    || row.sample.granted_eps.relative.is_some()
                    || row.sample.hps.relative.is_some()
                    || row.sample.shp.relative.is_some()))
            || (row.sample.absolute_elapsed_us == 0
                && (row.sample.dps.absolute.is_some()
                    || row.sample.eps.absolute.is_some()
                    || row.sample.granted_eps.absolute.is_some()
                    || row.sample.hps.absolute.is_some()
                    || row.sample.shp.absolute.is_some()))
            || [
                row.sample.eps.relative,
                row.sample.eps.absolute,
                row.sample.granted_eps.relative,
                row.sample.granted_eps.absolute,
                row.sample.hps.relative,
                row.sample.hps.absolute,
                row.sample.shp.relative,
                row.sample.shp.absolute,
            ]
            .iter()
            .any(|v| v.is_some_and(|rate| !rate.is_finite() || rate < 0.))
            || row.sample.damage != total as f64
            || row.field_times.len() != self.request.actors.len()
            || field_totals
                != Some((
                    row.sample.relative_elapsed_us,
                    row.sample.absolute_elapsed_us,
                ))
        {
            return Err("invalid compact clock observation or absolute bucket grid".into());
        }
        let nonneg_finite = |value: f64| value.is_finite() && value >= 0.;
        if row.actors.len() != self.request.actors.len()
            || row.actions.len() != self.request.actors.len()
            || row.action_damage.len() != self.request.actors.len()
            || row.targets.len() != self.request.targets.len()
        {
            return Err("observation actor, action, or target count mismatch".into());
        }
        for (actor, action_damage) in row.actors.iter().zip(&row.action_damage) {
            for key in ACTOR_METRICS {
                if !actor.get(key).copied().is_some_and(nonneg_finite) {
                    return Err("observation actor metrics are incomplete or invalid".into());
                }
            }
            let damage = actor["damage"];
            if actor["mental_damage"] > damage {
                return Err("observation Mental damage exceeds actor damage".into());
            }
            let grouped_damage: f64 = action_damage.values().sum();
            if action_damage.values().any(|&value| !nonneg_finite(value))
                || (grouped_damage - damage).abs() > damage * 1e-12
            {
                return Err(
                    "observation action damage does not reconcile with actor damage".into(),
                );
            }
        }
        if row
            .actions
            .iter()
            .flat_map(|map| map.values().copied())
            .any(|v| !nonneg_finite(v))
        {
            return Err("observation action metrics contain invalid values".into());
        }
        for key in SUPPORT_METRICS {
            if !row.support.get(key).copied().is_some_and(nonneg_finite) {
                return Err("observation support metrics are incomplete or invalid".into());
            }
        }
        if row.targets.iter().copied().any(|v| !nonneg_finite(v))
            || row.sources.iter().any(|(&(actor, _, _), &(dmg, hits))| {
                actor >= self.request.actors.len() || !nonneg_finite(dmg) || !nonneg_finite(hits)
            })
            || row.energy.iter().any(|(&(actor, _, _), &(en, eff, ov))| {
                actor >= self.request.actors.len()
                    || !nonneg_finite(en)
                    || !nonneg_finite(eff)
                    || !nonneg_finite(ov)
            })
        {
            return Err("observation target, source, or energy metrics are invalid".into());
        }
        Ok(())
    }

    pub fn samples(&self) -> Vec<Sample> {
        self.samples_from(0).cloned().collect()
    }

    pub fn samples_from(&self, offset: usize) -> impl Iterator<Item = &Sample> {
        self.rows[offset..].iter().map(|row| &row.sample)
    }
}

pub fn available_reactions(request: &GameScenarioRequest) -> Vec<String> {
    use ntesim_data::constants::character::Element;
    use std::collections::BTreeSet;

    let elements: BTreeSet<Element> = request
        .actors
        .iter()
        .filter_map(|actor| {
            if actor.character_id == "character:1051" || actor.character_id == "character:1046" {
                return Some(Element::Cosmos);
            }
            ntesim_data::character::definition(&actor.character_id)
                .map(|def| def.element)
                .ok()
                .or_else(|| {
                    ntesim_content::registry::get_character_descriptor_by_id(&actor.character_id)
                        .ok()
                        .and_then(|desc| match desc.element.to_uppercase().as_str() {
                            "CHAOS" => Some(Element::Chaos),
                            "COSMOS" => Some(Element::Cosmos),
                            "INCANTATION" => Some(Element::Incantation),
                            "LAKSHANA" => Some(Element::Lakshana),
                            "NATURE" => Some(Element::Nature),
                            "PSYCHE" => Some(Element::Psyche),
                            _ => None,
                        })
                })
        })
        .collect();

    let mut available = Vec::new();
    if elements.contains(&Element::Cosmos) && elements.contains(&Element::Nature) {
        available.push("Blossom".to_string());
    }
    if elements.contains(&Element::Nature) && elements.contains(&Element::Incantation) {
        available.push("Hexed".to_string());
    }
    if elements.contains(&Element::Incantation) && elements.contains(&Element::Chaos) {
        available.push("Scorch".to_string());
    }
    if elements.contains(&Element::Chaos) && elements.contains(&Element::Psyche) {
        available.push("Nova".to_string());
    }
    if elements.contains(&Element::Psyche) && elements.contains(&Element::Lakshana) {
        available.push("Stain".to_string());
    }
    if elements.contains(&Element::Lakshana) && elements.contains(&Element::Cosmos) {
        available.push("Remora".to_string());
    }
    if elements.contains(&Element::Lakshana)
        && elements.contains(&Element::Cosmos)
        && elements.contains(&Element::Nature)
    {
        available.push("Charge".to_string());
    }
    if elements.contains(&Element::Incantation)
        && elements.contains(&Element::Chaos)
        && elements.contains(&Element::Psyche)
    {
        available.push("Discord".to_string());
    }
    available
}

#[cfg(test)]
mod tests;
