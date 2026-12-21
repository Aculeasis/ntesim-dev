use super::*;

// Both maps are ordered. Most trials visit the same sources, so walk the
// matching prefix once and look up only the remaining, possibly sparse keys.
fn fill_columns<'a, K: Ord, V, C>(
    columns: &mut BTreeMap<&'a K, C>,
    row: &'a BTreeMap<K, V>,
    mut empty: impl FnMut() -> C,
    mut write: impl FnMut(&mut C, &V),
) {
    let mut entries = row.iter().peekable();
    for (&key, column) in columns.iter_mut() {
        let Some((_, value)) = entries.next_if(|&(candidate, _)| candidate == key) else {
            break;
        };
        write(column, value);
    }
    for (key, value) in entries {
        write(columns.entry(key).or_insert_with(&mut empty), value);
    }
}

impl Collector {
    fn rotation_warnings(
        &self,
    ) -> Result<Vec<ntesim_content::simulation::RotationWarning>, String> {
        let mut groups = BTreeMap::new();
        for warning in self.rows.iter().flat_map(|row| &row.rotation_warnings) {
            let group = match groups.entry(warning.category) {
                std::collections::btree_map::Entry::Vacant(slot) => {
                    slot.insert(warning.clone());
                    continue;
                }
                std::collections::btree_map::Entry::Occupied(slot) => slot.into_mut(),
            };
            group.affected_trials += 1;
            for actor in &warning.actors {
                let Some(total) = group
                    .actors
                    .iter_mut()
                    .find(|other| other.actor_index == actor.actor_index)
                else {
                    group.actors.push(actor.clone());
                    continue;
                };
                total.affected_trials += 1;
                total.wait_us = total
                    .wait_us
                    .checked_add(actor.wait_us)
                    .ok_or("Rotation wait overflow.")?;
                total.skipped = total
                    .skipped
                    .checked_add(actor.skipped)
                    .ok_or("Rotation skip overflow.")?;
                for &line in &actor.lines {
                    total.record_line(line);
                }
                total.more_lines |= actor.more_lines;
            }
        }
        Ok(groups.into_values().collect())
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
        damage: impl Fn(usize, &Observation) -> f64,
    ) -> ntesim_contracts::TimeBasisPair<Statistics> {
        let mut rates = |seconds: fn(&Sample) -> f64| {
            buf.clear();
            buf.extend(
                self.rows
                    .iter()
                    .enumerate()
                    .map(|(i, row)| damage(i, row) / seconds(&row.sample)),
            );
            summarize(buf)
        };
        ntesim_contracts::TimeBasisPair {
            relative: has_rel.then(|| rates(Sample::relative_seconds)),
            absolute: has_abs.then(|| rates(Sample::absolute_seconds)),
        }
    }

    fn sample_statistics(
        &self,
        buf: &mut Vec<f64>,
        metric: impl Fn(&Sample) -> ntesim_contracts::TimeBasisPair<f64>,
    ) -> ntesim_contracts::TimeBasisPair<Statistics> {
        let mut stats = |basis: fn(ntesim_contracts::TimeBasisPair<f64>) -> Option<f64>| {
            buf.clear();
            for row in &self.rows {
                buf.push(basis(metric(&row.sample))?);
            }
            Some(summarize(buf))
        };
        ntesim_contracts::TimeBasisPair {
            relative: stats(|pair| pair.relative),
            absolute: stats(|pair| pair.absolute),
        }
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
                    dps: self.rate_stats_into(
                        buf,
                        has_rel,
                        has_abs,
                        |_, row| row.actors[i]["damage"],
                    ),
                    field: ntesim_contracts::TimeBasisPair {
                        relative: Some(self.stats_into(buf, |row| {
                            row.field_times[i].relative.unwrap() as f64 / 1e6
                        })),
                        absolute: Some(self.stats_into(buf, |row| {
                            row.field_times[i].absolute.unwrap() as f64 / 1e6
                        })),
                    },
                    metrics: ACTOR_METRICS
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
            fill_columns(
                &mut source_cols,
                &row.sources,
                || (vec![0.; n], vec![0.; n]),
                |entry, &(dmg, hits)| {
                    entry.0[row_idx] = dmg;
                    entry.1[row_idx] = hits;
                },
            );
            fill_columns(
                &mut energy_cols,
                &row.energy,
                || (vec![0.; n], vec![0.; n], vec![0.; n]),
                |entry, &(en, eff, ov)| {
                    entry.0[row_idx] = en;
                    entry.1[row_idx] = eff;
                    entry.2[row_idx] = ov;
                },
            );
        }

        let mut sources: Vec<_> = source_cols
            .into_iter()
            .map(|(key, (mut dmg_vals, mut hits_vals))| {
                let dps = self.rate_stats_into(buf, has_rel, has_abs, |i, _| dmg_vals[i]);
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
        let end_us = self
            .rows
            .iter()
            .map(|row| row.sample.absolute_elapsed_us)
            .max()
            .unwrap_or_default();
        // An instantaneous completion has no positive-width rate interval.
        let count = end_us.div_ceil(self.bucket_us) as usize;
        let mut cumulative = vec![0_u128; n];
        (0..count)
            .map(|i| {
                let start = i as u64 * self.bucket_us;
                let width_us = self.bucket_us.min(end_us - start);
                let time = (start + width_us) as f64 / 1e6;
                let width = width_us as f64 / 1e6;
                buf.clear();
                for (row, total) in self.rows.iter().zip(&mut cumulative) {
                    let mut amount = row.bins.get(i).copied().unwrap_or(0);
                    // Only the last displayed interval includes its right edge.
                    if i + 1 == count {
                        amount += row.bins.get(count).copied().unwrap_or(0);
                    }
                    *total += amount;
                    buf.push(amount as f64 / width);
                }
                let dps = summarize(buf);
                buf.clear();
                buf.extend(cumulative.iter().map(|&total| total as f64));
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
        let dps = self.sample_statistics(&mut buf, |sample| sample.dps);
        let has_rel = dps.relative.is_some();
        let has_abs = dps.absolute.is_some();

        let actors = self.actor_statistics(&mut buf, has_rel, has_abs);
        let (sources, energy_sources) = self.source_statistics(&mut buf, has_rel, has_abs);
        let timeline = self.timeline_statistics(&mut buf);
        let metrics = AggregateMetrics {
            dps,
            eps: self.sample_statistics(&mut buf, |sample| sample.eps),
            granted_eps: self.sample_statistics(&mut buf, |sample| sample.granted_eps),
            hps: self.sample_statistics(&mut buf, |sample| sample.hps),
            shp: self.sample_statistics(&mut buf, |sample| sample.shp),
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
            rotation_warnings: self.rotation_warnings()?,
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
                    dps: self.rate_stats_into(&mut buf, has_rel, has_abs, |_, row| row.targets[i]),
                })
                .collect(),
            timeline,
            bucket_seconds: self.bucket_us as f64 / 1e6,
            quality: self.quality.clone(),
            game_dps_computed: has_rel,
            reactions,
        })
    }
}
