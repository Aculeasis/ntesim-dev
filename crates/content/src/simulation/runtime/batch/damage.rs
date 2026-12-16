use super::*;
pub(super) type SourceIds = BTreeMap<(String, String, &'static str), usize>;

pub(super) struct DamageTotals {
    by_actor: Vec<(u128, u64)>,
    pub(super) by_target: Vec<u128>,
    by_source: Vec<Vec<(u128, u64)>>,
    bucket_us: u64,
    bins: Vec<u128>,
}

impl DamageTotals {
    pub(super) fn new(request: &GameScenarioRequest) -> Self {
        let actors = request.actors.len();
        Self {
            by_actor: vec![(0, 0); actors],
            by_target: vec![0; request.targets.len()],
            by_source: vec![Vec::new(); actors],
            bucket_us: FIRST_BUCKET_US,
            bins: Vec::new(),
        }
    }

    fn fit_bins(&mut self, time_us: u64) -> Result<(), String> {
        let target = damage_bucket_us(time_us)?;
        while self.bucket_us < target {
            merge_damage_bins(&mut self.bins)?;
            self.bucket_us *= 2;
        }
        Ok(())
    }

    pub(super) fn record(
        &mut self,
        hit: &SettledHit,
        source: usize,
        rounded: u64,
    ) -> Result<(), String> {
        let amount = u128::from(rounded);
        count_hit(
            self.by_actor
                .get_mut(hit.actor_index)
                .ok_or("invalid damage actor")?,
            amount,
        )?;
        add_damage(
            self.by_target
                .get_mut(hit.target_index)
                .ok_or("invalid damage target")?,
            amount,
        )?;

        let actor_sources = &mut self.by_source[hit.actor_index];
        if source >= actor_sources.len() {
            actor_sources.resize(source + 1, (0, 0));
        }
        count_hit(&mut actor_sources[source], amount)?;
        self.fit_bins(hit.time_us)?;
        let bin = (hit.time_us / self.bucket_us) as usize;
        if bin >= self.bins.len() {
            self.bins.resize(bin + 1, 0);
        }
        add_damage(&mut self.bins[bin], amount)?;
        Ok(())
    }

    pub(super) fn finish(
        mut self,
        source_ids: &SourceIds,
        mut trial: CompletedSourceTrial,
    ) -> Result<CompletedSourceTrial, String> {
        let absolute_elapsed_us = trial.absolute_elapsed_us;
        self.fit_bins(absolute_elapsed_us)?;
        let count = (absolute_elapsed_us.div_ceil(self.bucket_us) as usize).max(1);
        if self.bins.len() > count {
            let last = self.bins.pop().expect("elapsed boundary bin");
            add_damage(&mut self.bins[count - 1], last)?;
        }
        self.bins.resize(count, 0);
        let total_damage = self
            .by_actor
            .iter()
            .try_fold(0_u128, |sum, actor| sum.checked_add(actor.0))
            .ok_or("damage total overflow")?;
        if self
            .bins
            .iter()
            .try_fold(0_u128, |total, &value| total.checked_add(value))
            != Some(total_damage)
        {
            return Err("damage bins and hit count differ from settlement ledger".into());
        }
        let mut damage_by_source = BTreeMap::<_, (u128, u64)>::new();
        let mut action_damage = vec![BTreeMap::new(); self.by_source.len()];
        for ((ability, effect, category), &source) in source_ids {
            for (actor, sources) in self.by_source.iter().enumerate() {
                let Some(&(damage, hits)) = sources.get(source) else {
                    continue;
                };
                if hits == 0 {
                    continue;
                }
                add_damage(action_damage[actor].entry(*category).or_default(), damage)?;
                let total = damage_by_source
                    .entry((actor, ability.clone(), effect.clone()))
                    .or_default();
                add_damage(&mut total.0, damage)?;
                total.1 = total.1.checked_add(hits).ok_or("hit count overflow")?;
            }
        }
        trial.total_damage = total_damage;
        trial.damage_by_actor = self.by_actor;
        trial.damage_by_source = damage_by_source;
        trial.damage_by_target = self.by_target;
        trial.bucket_us = self.bucket_us;
        trial.bins = self.bins;
        trial.action_damage = action_damage;
        Ok(trial)
    }
}
