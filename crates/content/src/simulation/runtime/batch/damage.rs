use super::*;

// A source may be shared by multiple actors. Include the actor here so a
// group needs one dense row per observed combination. All rows emitted
// by the group can share the same source names.
pub(super) type SourceIds = BTreeMap<(usize, Arc<str>, Arc<str>, &'static str), usize>;

/// Each target, source and time bin stores consecutive damage amounts for
/// the primary and its companions. Counts and bucket boundaries are shared.
/// If speculation stops, only column zero receives the remaining hits.
pub(super) struct DamageTotals {
    width: usize,
    by_target: Vec<u128>,
    by_source: Vec<u128>,
    hits: Vec<u64>,
    bucket_us: u64,
    bins: Vec<u128>,
}

impl DamageTotals {
    pub(super) fn new(targets: usize) -> Self {
        Self {
            width: 1,
            by_target: vec![0; targets],
            by_source: Vec::new(),
            hits: Vec::new(),
            bucket_us: FIRST_BUCKET_US,
            bins: Vec::new(),
        }
    }

    fn fit_bins(&mut self, time_us: u64) -> Result<(), String> {
        let target = damage_bucket_us(time_us)?;
        while self.bucket_us < target {
            crate::simulation::analysis::merge_damage_columns(&mut self.bins, self.width)?;
            self.bucket_us *= 2;
        }
        Ok(())
    }

    fn resize_bins(&mut self, rows: usize) {
        let needed = rows * self.width;
        // The last bucket can contain a hit exactly on the boundary. After
        // that, bins merge in place, so doubling past this size wastes space.
        let limit = (crate::simulation::analysis::MAX_DAMAGE_BINS as usize + 1) * self.width;
        if needed > self.bins.capacity() && self.bins.capacity() > limit / 2 {
            self.bins.reserve_exact(limit - self.bins.len());
        }
        self.bins.resize(needed, 0);
    }

    pub(super) fn record(
        &mut self,
        hit: &SettledHit,
        source: usize,
        companions: &[u64],
    ) -> Result<(), String> {
        if self.width == 1 && !companions.is_empty() {
            debug_assert!(self.hits.is_empty());
            self.width += companions.len();
            self.by_target.resize(self.by_target.len() * self.width, 0);
        }
        if source >= self.hits.len() {
            self.hits.resize(source + 1, 0);
            self.by_source.resize((source + 1) * self.width, 0);
        }
        self.hits[source] = self.hits[source]
            .checked_add(1)
            .ok_or("hit count overflow")?;
        self.fit_bins(hit.time_us)?;
        let bin = (hit.time_us / self.bucket_us) as usize;
        let width = self.width;
        if bin * width >= self.bins.len() {
            self.resize_bins(bin + 1);
        }
        let targets = self
            .by_target
            .chunks_exact_mut(width)
            .nth(hit.target_index)
            .ok_or("invalid damage target")?;
        let sources = &mut self.by_source[source * width..(source + 1) * width];
        let bins = &mut self.bins[bin * width..(bin + 1) * width];
        for (i, amount) in std::iter::once(hit.rounded_damage)
            .chain(companions.iter().copied())
            .enumerate()
        {
            let amount = u128::from(amount);
            add_damage(&mut targets[i], amount)?;
            add_damage(&mut sources[i], amount)?;
            add_damage(&mut bins[i], amount)?;
        }
        Ok(())
    }

    pub(super) fn safe_for_group(
        &self,
        state: &crate::simulation::state::GameSimulatorState,
    ) -> bool {
        // Deducting all damage from the lowest cap, including Fadia's temporary
        // MaxHP reductions, bounds HP from below at every hit.
        self.by_target
            .chunks_exact(self.width)
            .zip(&state.targets)
            .all(|(damage, target)| {
                damage
                    .iter()
                    .all(|&amount| amount < u128::from(target.group_damage_limit))
            })
    }

    pub(super) fn close(&mut self, elapsed_us: u64) -> Result<(), String> {
        self.fit_bins(elapsed_us)?;
        let count = crate::simulation::analysis::damage_bin_count(elapsed_us, self.bucket_us);
        self.resize_bins(count);
        Ok(())
    }

    /// Once the primary is complete, split groups only need the matching
    /// columns. Compact in seed order so the next group can reuse the space.
    pub(super) fn keep_companions(&mut self, lanes: &mut [group::Lane]) {
        if self.hits.is_empty() || lanes.len() + 1 == self.width {
            return;
        }
        for values in [&mut self.by_source, &mut self.by_target, &mut self.bins] {
            let rows = values.len() / self.width;
            for row in 0..rows {
                for (column, lane) in lanes.iter().enumerate() {
                    values[row * lanes.len() + column] = values[row * self.width + lane.column];
                }
            }
            values.truncate(rows * lanes.len());
            values.shrink_to_fit();
        }
        self.width = lanes.len();
        for (column, lane) in lanes.iter_mut().enumerate() {
            lane.column = column;
        }
    }

    pub(super) fn finish(
        &self,
        column: usize,
        source_ids: &SourceIds,
        mut trial: CompletedSourceTrial,
    ) -> Result<CompletedSourceTrial, String> {
        // A group without hits never needed to widen its all-zero ledger.
        let column = if self.hits.is_empty() { 0 } else { column };
        let mut by_actor = vec![(0_u128, 0_u64); trial.actions.len()];
        let mut action_damage = vec![BTreeMap::new(); by_actor.len()];
        let mut damage_by_source = BTreeMap::<_, (u128, u64)>::new();
        for ((actor, ability, effect, category), &source) in source_ids {
            let damage = self.by_source[source * self.width + column];
            let hits = self.hits[source];
            let actor_total = by_actor.get_mut(*actor).ok_or("invalid damage actor")?;
            add_damage(&mut actor_total.0, damage)?;
            actor_total.1 = actor_total
                .1
                .checked_add(hits)
                .ok_or("hit count overflow")?;
            add_damage(action_damage[*actor].entry(*category).or_default(), damage)?;
            let total = damage_by_source
                .entry((*actor, ability.clone(), effect.clone()))
                .or_default();
            add_damage(&mut total.0, damage)?;
            total.1 = total.1.checked_add(hits).ok_or("hit count overflow")?;
        }
        let total_damage = by_actor
            .iter()
            .try_fold(0_u128, |sum, actor| sum.checked_add(actor.0))
            .ok_or("damage total overflow")?;
        let bins: Vec<_> = self
            .bins
            .chunks_exact(self.width)
            .map(|row| row[column])
            .collect();
        if bins
            .iter()
            .try_fold(0_u128, |total, &value| total.checked_add(value))
            != Some(total_damage)
        {
            return Err("damage bins and hit count differ from settlement ledger".into());
        }
        trial.total_damage = total_damage;
        trial.damage_by_actor = by_actor;
        trial.damage_by_source = damage_by_source;
        trial.damage_by_target = self
            .by_target
            .chunks_exact(self.width)
            .map(|row| row[column])
            .collect();
        trial.bucket_us = self.bucket_us;
        trial.bins = bins;
        trial.action_damage = action_damage;
        Ok(trial)
    }
}
