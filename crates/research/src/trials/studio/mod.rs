//! Rust-owned streaming Studio observations shared by native and WASM consumers.
use ntesim_content::simulation::{GameScenarioReport, GameScenarioRequest};
use ntesim_contracts::{ENGINE_SOURCE_SHA256, ENGINE_VERSION, Quality};
use std::collections::{BTreeMap, HashSet};

mod model;
mod observe;
mod statistics;
use model::*;
pub use model::{Aggregate, AggregateMetrics, Observation, ReactionAggregate, Sample};
pub use observe::{ObservedTrial, execute_trial, observe, observe_batch};
use statistics::{CompensatedSum, Statistics, summarize};

pub struct Collector {
    request: GameScenarioRequest,
    combat_setup_sha256: String,
    requested: u64,
    rows: Vec<Observation>,
    seen: HashSet<u64>,
    bucket_seconds: f64,
    bins_count: usize,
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
            request,
            requested,
            rows: Vec::new(),
            seen: HashSet::new(),
            bucket_seconds: 1.,
            bins_count: 0,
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
        self.add_observations(vec![row])
    }

    pub fn add_observations(&mut self, rows: Vec<Observation>) -> Result<(), String> {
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
        let mut chunk_seeds = HashSet::with_capacity(rows.len());
        let mut target_us = (self.bucket_seconds * 1e6) as u64;
        for row in &rows {
            let seed = row.sample.seed;
            if !self.accepts_seed(seed) || !chunk_seeds.insert(seed) {
                return Err("observation seed mismatch or limit reached".into());
            }
            if row.quality != expected_quality {
                return Err("trial quality differs from the first execution".into());
            }
            self.validate_observation(row)?;
            target_us = target_us.max(row.bucket_us);
        }
        let current_us = (self.bucket_seconds * 1e6) as u64;
        if target_us > current_us {
            for previous in &mut self.rows {
                Self::coarsen_observation(previous, target_us);
            }
            self.bins_count = (self.bins_count as u64).div_ceil(target_us / current_us) as usize;
        }
        for mut row in rows {
            Self::coarsen_observation(&mut row, target_us);
            self.bins_count = self.bins_count.max(row.bins.len());
            self.seen.insert(row.sample.seed);
            self.rows.push(row);
        }
        self.bucket_seconds = target_us as f64 / 1e6;
        self.quality = expected_quality;
        Ok(())
    }

    fn coarsen_observation(row: &mut Observation, target_us: u64) {
        while row.bucket_us < target_us {
            let count = row.bins.len().div_ceil(2);
            for i in 0..count {
                row.bins[i] = row.bins[2 * i] + row.bins.get(2 * i + 1).copied().unwrap_or(0);
            }
            row.bins.truncate(count);
            row.bucket_us *= 2;
        }
    }

    fn validate_observation(&self, row: &Observation) -> Result<(), String> {
        let total = row
            .bins
            .iter()
            .try_fold(0_u128, |sum, value| sum.checked_add(*value))
            .ok_or("rounded observation total overflow")?;
        let field_totals =
            row.field_times
                .iter()
                .try_fold((0_u64, 0_u64), |(relative, absolute), pair| {
                    let (r, a) = (pair.relative?, pair.absolute?);
                    (r <= a).then_some((relative.checked_add(r)?, absolute.checked_add(a)?))
                });
        if row.bucket_us < 1_000_000
            || !row.bucket_us.is_multiple_of(1_000_000)
            || !(row.bucket_us / 1_000_000).is_power_of_two()
            || row.bins.len() > 240
            || row.bins.len() as u64
                != row
                    .sample
                    .absolute_elapsed_us
                    .div_ceil(row.bucket_us)
                    .max(1)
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
            for key in ["damage", "hits", "energy", "granted", "effective"] {
                if !actor.get(key).copied().is_some_and(nonneg_finite) {
                    return Err("observation actor metrics are incomplete or invalid".into());
                }
            }
            let damage = actor["damage"];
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
        for key in [
            "gross_healing",
            "healing",
            "excess_healing",
            "shield_absorbed",
        ] {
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

    fn stats_into(&self, buf: &mut Vec<f64>, get: impl Fn(&Observation) -> f64) -> Statistics {
        buf.clear();
        buf.extend(self.rows.iter().map(get));
        summarize(buf)
    }

    fn rate_stats_into(
        &self,
        buf: &mut Vec<f64>,
        has_rel: bool,
        has_abs: bool,
        damage: impl Fn(&Observation) -> f64,
    ) -> ntesim_contracts::TimeBasisPair<Statistics> {
        let relative = has_rel
            .then(|| self.stats_into(buf, |row| damage(row) / row.sample.relative_seconds()));
        let absolute = has_abs
            .then(|| self.stats_into(buf, |row| damage(row) / row.sample.absolute_seconds()));
        ntesim_contracts::TimeBasisPair { relative, absolute }
    }

    fn rate_stats_from_slice(
        &self,
        buf: &mut Vec<f64>,
        has_rel: bool,
        has_abs: bool,
        values: &[f64],
    ) -> ntesim_contracts::TimeBasisPair<Statistics> {
        let relative = has_rel.then(|| {
            buf.clear();
            buf.extend(
                values
                    .iter()
                    .zip(&self.rows)
                    .map(|(v, row)| v / row.sample.relative_seconds()),
            );
            summarize(buf)
        });
        let absolute = has_abs.then(|| {
            buf.clear();
            buf.extend(
                values
                    .iter()
                    .zip(&self.rows)
                    .map(|(v, row)| v / row.sample.absolute_seconds()),
            );
            summarize(buf)
        });
        ntesim_contracts::TimeBasisPair { relative, absolute }
    }

    pub fn snapshot(&self, elapsed_ms: f64) -> Result<Aggregate, String> {
        if self.rows.is_empty() || !elapsed_ms.is_finite() || elapsed_ms < 0. {
            return Err("snapshot requires completed observations and finite elapsed time".into());
        }
        let n = self.rows.len();
        let mut buf = Vec::with_capacity(n);
        let has_rel = self
            .rows
            .iter()
            .all(|row| row.sample.dps.relative.is_some());
        let has_abs = self
            .rows
            .iter()
            .all(|row| row.sample.dps.absolute.is_some());

        let actors =
            self.request
                .actors
                .iter()
                .enumerate()
                .map(|(i, actor)| {
                    let mut action_cols: BTreeMap<&str, Vec<f64>> = BTreeMap::new();
                    let mut action_damage: BTreeMap<&str, CompensatedSum> = BTreeMap::new();
                    for (row_idx, row) in self.rows.iter().enumerate() {
                        for (k, &v) in &row.actions[i] {
                            action_cols.entry(k.as_str()).or_insert_with(|| vec![0.; n])[row_idx] =
                                v;
                        }
                        for (kind, &amount) in &row.action_damage[i] {
                            action_damage.entry(kind.as_str()).or_default().add(amount);
                        }
                    }
                    Actor {
                        slot: actor.slot,
                        character_id: actor.character_id.clone(),
                        dps: self.rate_stats_into(&mut buf, has_rel, has_abs, |row| {
                            row.actors[i]["damage"]
                        }),
                        field: ntesim_contracts::TimeBasisPair {
                            relative: Some(self.stats_into(&mut buf, |row| {
                                row.field_times[i].relative.unwrap() as f64 / 1e6
                            })),
                            absolute: Some(self.stats_into(&mut buf, |row| {
                                row.field_times[i].absolute.unwrap() as f64 / 1e6
                            })),
                        },
                        metrics: ["damage", "hits", "energy", "granted", "effective"]
                            .into_iter()
                            .map(|key| {
                                (
                                    key.into(),
                                    self.stats_into(&mut buf, |row| row.actors[i][key]),
                                )
                            })
                            .collect(),
                        actions: action_cols
                            .into_iter()
                            .map(|(key, mut vals)| (key.to_string(), summarize(&mut vals)))
                            .collect(),
                        action_damage: action_damage
                            .into_iter()
                            .map(|(kind, sum)| (kind.to_owned(), sum.total() / n as f64))
                            .collect(),
                    }
                })
                .collect();

        let mut source_cols: BTreeMap<&(usize, String, String), (Vec<f64>, Vec<f64>)> =
            BTreeMap::new();
        let mut energy_cols: BTreeMap<
            &(usize, ntesim_content::simulation::GameEnergySource, String),
            (Vec<f64>, Vec<f64>, Vec<f64>),
        > = BTreeMap::new();
        for (row_idx, row) in self.rows.iter().enumerate() {
            for (k, &(dmg, hits)) in &row.sources {
                let entry = source_cols
                    .entry(k)
                    .or_insert_with(|| (vec![0.; n], vec![0.; n]));
                entry.0[row_idx] = dmg;
                entry.1[row_idx] = hits;
            }
            for (k, &(en, eff, ov)) in &row.energy {
                let entry = energy_cols
                    .entry(k)
                    .or_insert_with(|| (vec![0.; n], vec![0.; n], vec![0.; n]));
                entry.0[row_idx] = en;
                entry.1[row_idx] = eff;
                entry.2[row_idx] = ov;
            }
        }

        let mut sources: Vec<_> = source_cols
            .into_iter()
            .map(|(key, (mut dmg_vals, mut hits_vals))| {
                let dps = self.rate_stats_from_slice(&mut buf, has_rel, has_abs, &dmg_vals);
                Source {
                    actor_index: key.0,
                    ability_id: key.1.clone(),
                    effect_id: key.2.clone(),
                    damage: summarize(&mut dmg_vals),
                    dps,
                    hits: summarize(&mut hits_vals),
                }
            })
            .collect();
        sources.sort_by(|a, b| b.damage.mean.total_cmp(&a.damage.mean));

        let energy_sources = energy_cols
            .into_iter()
            .map(|(key, (mut en_vals, mut eff_vals, mut ov_vals))| Energy {
                actor_index: key.0,
                source: key.1,
                kind: key.2.clone(),
                energy: summarize(&mut en_vals),
                effective: summarize(&mut eff_vals),
                overflow: summarize(&mut ov_vals),
            })
            .collect();

        let max_duration = self
            .rows
            .iter()
            .map(|row| row.sample.absolute_seconds())
            .fold(0.0, f64::max);
        let effective_horizon = max_duration;
        let mut cumulative = vec![0_u128; n];
        let timeline = (0..self.bins_count)
            .map(|i| {
                let time = effective_horizon.min((i + 1) as f64 * self.bucket_seconds);
                let width = (time - i as f64 * self.bucket_seconds).max(1e-6);
                let dps = self.stats_into(&mut buf, |row| {
                    row.bins.get(i).copied().unwrap_or(0) as f64 / width
                });
                buf.clear();
                for (row, total) in self.rows.iter().zip(&mut cumulative) {
                    *total += row.bins.get(i).copied().unwrap_or(0);
                    buf.push(*total as f64);
                }
                Timeline {
                    time,
                    dps,
                    cumulative: summarize(&mut buf),
                }
            })
            .collect();

        let dps = ntesim_contracts::TimeBasisPair {
            relative: has_rel
                .then(|| self.stats_into(&mut buf, |row| row.sample.dps.relative.unwrap())),
            absolute: has_abs
                .then(|| self.stats_into(&mut buf, |row| row.sample.dps.absolute.unwrap())),
        };
        let eps = ntesim_contracts::TimeBasisPair {
            relative: self
                .rows
                .iter()
                .all(|row| row.sample.eps.relative.is_some())
                .then(|| self.stats_into(&mut buf, |row| row.sample.eps.relative.unwrap())),
            absolute: self
                .rows
                .iter()
                .all(|row| row.sample.eps.absolute.is_some())
                .then(|| self.stats_into(&mut buf, |row| row.sample.eps.absolute.unwrap())),
        };
        let granted_eps = ntesim_contracts::TimeBasisPair {
            relative: self
                .rows
                .iter()
                .all(|row| row.sample.granted_eps.relative.is_some())
                .then(|| self.stats_into(&mut buf, |row| row.sample.granted_eps.relative.unwrap())),
            absolute: self
                .rows
                .iter()
                .all(|row| row.sample.granted_eps.absolute.is_some())
                .then(|| self.stats_into(&mut buf, |row| row.sample.granted_eps.absolute.unwrap())),
        };
        let hps = ntesim_contracts::TimeBasisPair {
            relative: self
                .rows
                .iter()
                .all(|row| row.sample.hps.relative.is_some())
                .then(|| self.stats_into(&mut buf, |row| row.sample.hps.relative.unwrap())),
            absolute: self
                .rows
                .iter()
                .all(|row| row.sample.hps.absolute.is_some())
                .then(|| self.stats_into(&mut buf, |row| row.sample.hps.absolute.unwrap())),
        };
        let shp = ntesim_contracts::TimeBasisPair {
            relative: self
                .rows
                .iter()
                .all(|row| row.sample.shp.relative.is_some())
                .then(|| self.stats_into(&mut buf, |row| row.sample.shp.relative.unwrap())),
            absolute: self
                .rows
                .iter()
                .all(|row| row.sample.shp.absolute.is_some())
                .then(|| self.stats_into(&mut buf, |row| row.sample.shp.absolute.unwrap())),
        };
        let metrics = AggregateMetrics {
            dps,
            eps,
            granted_eps,
            hps,
            shp,
            damage: self.stats_into(&mut buf, |row| row.sample.damage),
            duration: self.stats_into(&mut buf, |row| row.sample.relative_seconds()),
            absolute_duration: self.stats_into(&mut buf, |row| row.sample.absolute_seconds()),
            hits: self.stats_into(&mut buf, |row| row.sample.hits),
            events: self.stats_into(&mut buf, |row| row.sample.events),
            gross_healing: self.stats_into(&mut buf, |row| row.support["gross_healing"]),
            healing: self.stats_into(&mut buf, |row| row.support["healing"]),
            excess_healing: self.stats_into(&mut buf, |row| row.support["excess_healing"]),
            shield_absorbed: self.stats_into(&mut buf, |row| row.support["shield_absorbed"]),
        };
        let available = available_reactions(&self.request);
        let mut reactions: Vec<_> = available
            .into_iter()
            .map(|name| {
                let stats = self.stats_into(&mut buf, |row| {
                    row.reactions.get(&name).copied().unwrap_or(0) as f64
                });
                ReactionAggregate { name, stats }
            })
            .collect();
        reactions.sort_by(|a, b| {
            b.stats
                .mean
                .total_cmp(&a.stats.mean)
                .then_with(|| a.name.cmp(&b.name))
        });
        Ok(Aggregate {
            completed: n,
            requested: self.requested,
            elapsed_ms,
            trials_per_second: (elapsed_ms > 0.).then(|| n as f64 / (elapsed_ms / 1000.)),
            metrics,
            actors,
            sources,
            energy_sources,
            targets: self
                .request
                .targets
                .iter()
                .enumerate()
                .map(|(i, target)| Target {
                    target_index: target.target_index,
                    damage: self.stats_into(&mut buf, |row| row.targets[i]),
                    dps: self.rate_stats_into(&mut buf, has_rel, has_abs, |row| row.targets[i]),
                })
                .collect(),
            timeline,
            bucket_seconds: self.bucket_seconds,
            quality: self.quality.clone(),
            game_dps_computed: has_rel,
            reactions,
        })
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
