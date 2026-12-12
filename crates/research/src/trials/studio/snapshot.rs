use super::*;

impl Collector {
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

    fn actor_statistics(&self, buf: &mut Vec<f64>, has_rel: bool, has_abs: bool) -> Vec<Actor> {
        let n = self.rows.len();
        self.request
            .actors
            .iter()
            .enumerate()
            .map(|(i, actor)| {
                let mut action_cols: BTreeMap<&str, Vec<f64>> = BTreeMap::new();
                let mut action_damage: BTreeMap<&str, CompensatedSum> = BTreeMap::new();
                for (row_idx, row) in self.rows.iter().enumerate() {
                    for (k, &v) in &row.actions[i] {
                        action_cols.entry(k.as_str()).or_insert_with(|| vec![0.; n])[row_idx] = v;
                    }
                    for (kind, &amount) in &row.action_damage[i] {
                        action_damage.entry(kind.as_str()).or_default().add(amount);
                    }
                }
                Actor {
                    slot: actor.slot,
                    character_id: actor.character_id.clone(),
                    dps: self.rate_stats_into(buf, has_rel, has_abs, |row| row.actors[i]["damage"]),
                    field: ntesim_contracts::TimeBasisPair {
                        relative: Some(self.stats_into(buf, |row| {
                            row.field_times[i].relative.unwrap() as f64 / 1e6
                        })),
                        absolute: Some(self.stats_into(buf, |row| {
                            row.field_times[i].absolute.unwrap() as f64 / 1e6
                        })),
                    },
                    metrics: ["damage", "hits", "energy", "granted", "effective"]
                        .into_iter()
                        .map(|key| (key.into(), self.stats_into(buf, |row| row.actors[i][key])))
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
            .collect()
    }

    fn source_statistics(
        &self,
        buf: &mut Vec<f64>,
        has_rel: bool,
        has_abs: bool,
    ) -> (Vec<Source>, Vec<Energy>) {
        let n = self.rows.len();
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
                let dps = self.rate_stats_from_slice(buf, has_rel, has_abs, &dmg_vals);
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

        (sources, energy_sources)
    }

    fn timeline_statistics(&self, buf: &mut Vec<f64>) -> Vec<Timeline> {
        let n = self.rows.len();
        let max_duration = self
            .rows
            .iter()
            .map(|row| row.sample.absolute_seconds())
            .fold(0.0, f64::max);
        let effective_horizon = max_duration;
        let mut cumulative = vec![0_u128; n];
        (0..self.bins_count)
            .map(|i| {
                let time = effective_horizon.min((i + 1) as f64 * self.bucket_seconds);
                let width = (time - i as f64 * self.bucket_seconds).max(1e-6);
                let dps = self.stats_into(buf, |row| {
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
                    cumulative: summarize(buf),
                }
            })
            .collect()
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

        let actors = self.actor_statistics(&mut buf, has_rel, has_abs);
        let (sources, energy_sources) = self.source_statistics(&mut buf, has_rel, has_abs);
        let timeline = self.timeline_statistics(&mut buf);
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
