use super::*;

fn dense_stats(buf: &mut Vec<f64>, values: &[f64]) -> Statistics {
    buf.clear();
    buf.extend_from_slice(values);
    summarize(buf)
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

    fn stats_into(&self, buf: &mut Vec<f64>, get: impl Fn(&Row) -> f64) -> Statistics {
        buf.clear();
        buf.extend(self.rows.iter().map(get));
        summarize(buf)
    }

    fn rate_stats_into(
        &self,
        buf: &mut Vec<f64>,
        has_rel: bool,
        has_abs: bool,
        damage: impl Fn(usize, &Row) -> f64,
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
                let columns = &self.columns.actors[i];
                let rates = |buf: &mut Vec<f64>, damage: &[f64]| {
                    if damage.is_empty() {
                        return ntesim_contracts::TimeBasisPair {
                            relative: has_rel.then(|| Statistics::constant(n, 0.)),
                            absolute: has_abs.then(|| Statistics::constant(n, 0.)),
                        };
                    }
                    self.rate_stats_into(buf, has_rel, has_abs, |index, _| damage[index])
                };
                let field_stats = |buf: &mut Vec<f64>,
                                   basis: fn(
                    ntesim_contracts::TimeBasisPair<u64>,
                ) -> Option<u64>| {
                    buf.clear();
                    buf.extend(
                        columns
                            .field
                            .iter()
                            .map(|&times| basis(times).expect("validated field time") as f64 / 1e6),
                    );
                    summarize(buf)
                };
                Actor {
                    slot: actor.slot,
                    crit_overcap: self
                        .crit_overcap
                        .get(i)
                        .filter(|slot| slot.stats.over_hits > 0)
                        .map(|slot| {
                            let s = &slot.stats;
                            let over = s.over_damage as f64;
                            let damage = slot.actor_damage as f64;
                            CritOvercapSummary {
                                eligible_hits: s.eligible_hits,
                                over_hits: s.over_hits,
                                damage_share: if damage > 0. { over / damage } else { 0. },
                                min_excess: s.min_excess.to_f64(),
                                mean_excess: s.total_excess.to_f64() / s.over_hits as f64,
                                max_excess: s.max_excess.to_f64(),
                            }
                        }),
                    character_id: actor.character_id.clone(),
                    dps: rates(buf, &columns.metrics["damage"]),
                    mental_dps: rates(buf, &columns.metrics["mental_damage"]),
                    field: ntesim_contracts::TimeBasisPair {
                        relative: Some(field_stats(buf, |times| times.relative)),
                        absolute: Some(field_stats(buf, |times| times.absolute)),
                    },
                    metrics: columns
                        .metrics
                        .iter()
                        .map(|(&key, values)| {
                            let stats = if values.is_empty() {
                                Statistics::constant(n, 0.)
                            } else {
                                dense_stats(buf, values)
                            };
                            (key.into(), stats)
                        })
                        .collect(),
                    actions: columns
                        .actions
                        .iter()
                        .map(|(key, values)| {
                            values.expand(buf, n, |&count| count);
                            (key.to_string(), summarize(buf))
                        })
                        .collect(),
                    action_damage: columns
                        .action_damage
                        .iter()
                        .map(|(kind, sum)| (kind.clone(), sum.total() / n as f64))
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
        let mut damage = Vec::with_capacity(n);
        let mut sources: Vec<_> = self
            .columns
            .sources
            .iter()
            .map(|(key, values)| {
                values.expand(&mut damage, n, |v| v.0);
                let dps = self.rate_stats_into(buf, has_rel, has_abs, |i, _| damage[i]);
                values.expand(buf, n, |v| v.1);
                Source {
                    actor_index: key.0,
                    ability_id: key.1.to_string(),
                    effect_id: key.2.to_string(),
                    damage: summarize(&mut damage),
                    dps,
                    hits: summarize(buf),
                }
            })
            .collect();
        sources.sort_by(|a, b| b.damage.mean.total_cmp(&a.damage.mean));

        let energy_sources = self
            .columns
            .energy
            .iter()
            .map(|(key, values)| {
                let mut stats = |metric: fn(&(f64, f64, f64)) -> f64| {
                    values.expand(buf, n, metric);
                    summarize(buf)
                };
                Energy {
                    actor_index: key.0,
                    source: key.1,
                    kind: key.2.to_string(),
                    energy: stats(|v| v.0),
                    effective: stats(|v| v.1),
                    overflow: stats(|v| v.2),
                }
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
                    let mut amount = row.bins.amount(i);
                    // Only the last displayed interval includes its right edge.
                    if i + 1 == count {
                        amount += row.bins.amount(count);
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
            gross_healing: dense_stats(&mut buf, &self.columns.support["gross_healing"]),
            healing: dense_stats(&mut buf, &self.columns.support["healing"]),
            excess_healing: dense_stats(&mut buf, &self.columns.support["excess_healing"]),
            shield_absorbed: dense_stats(&mut buf, &self.columns.support["shield_absorbed"]),
        };
        let available = available_reactions(&self.request);
        let mut reactions: Vec<_> = available
            .into_iter()
            .map(|name| {
                self.columns
                    .reactions
                    .get(&name)
                    .unwrap_or(&Default::default())
                    .expand(&mut buf, n, |&count| f64::from(count));
                ReactionAggregate {
                    name,
                    stats: summarize(&mut buf),
                }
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
