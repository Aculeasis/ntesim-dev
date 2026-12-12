use super::*;

fn add_stacked_modifier(
    total: Ratio,
    per_stack: Ratio,
    stacks: u32,
) -> Result<Ratio, DispatchError> {
    let added = u128::from(per_stack.numerator) * u128::from(stacks);
    let per_stack_d = u128::from(per_stack.denominator);
    let (n, d) = if total.numerator == 0 {
        (added, per_stack_d)
    } else {
        let left = u128::from(total.numerator) * per_stack_d;
        let right = added
            .checked_mul(u128::from(total.denominator))
            .ok_or(DispatchError::ArithmeticOverflow)?;
        (
            left.checked_add(right)
                .ok_or(DispatchError::ArithmeticOverflow)?,
            u128::from(total.denominator) * per_stack_d,
        )
    };
    #[cfg(feature = "performance-diagnostics")]
    crate::performance::modifier_gcd(n, d);
    let (n, d) = crate::formula::reduce_pair(n, d);
    Ok(Ratio {
        numerator: u64::try_from(n).map_err(|_| DispatchError::ArithmeticOverflow)?,
        denominator: u64::try_from(d).map_err(|_| DispatchError::ArithmeticOverflow)?,
    })
}

impl BuffManager {
    /// Reuse an aggregate when all party actors are alive. The caller falls back
    /// to the ordinary query for other liveness sets or when a deadline is due.
    pub fn cached_party_actor_modifiers(
        &self,
        actor_index: usize,
        active_actor: usize,
        now_us: u64,
        living_actor_count: usize,
    ) -> Result<Option<CachedActorModifiers<'_>>, DispatchError> {
        static LIVING_PARTY: LazyLock<[std::collections::BTreeSet<usize>; 5]> =
            LazyLock::new(|| std::array::from_fn(|count| (0..count).collect()));

        if !self.has_actor_modifiers()
            || actor_index >= 4
            || living_actor_count > 4
            || self.has_due_expiry(now_us)
        {
            return Ok(None);
        }
        let Ok(mut slots) = self.party_modifiers.0.try_lock() else {
            return Ok(None);
        };
        let snapshot = &mut slots.get_or_insert_with(Box::default)[actor_index];
        let context = (living_actor_count, actor_index == active_actor);
        if snapshot.context != Some(context) {
            let values = self.get_stat_modifiers_for_actor_with_living_sources_borrowed(
                actor_index,
                active_actor,
                now_us,
                &LIVING_PARTY[living_actor_count],
            )?;
            snapshot.used = values.len();
            for (index, (stat, ratio)) in values.into_iter().enumerate() {
                if let Some((name, value)) = snapshot.stats.get_mut(index) {
                    if name != stat {
                        name.clear();
                        name.push_str(stat);
                    }
                    *value = ratio;
                } else {
                    snapshot.stats.push((stat.into(), ratio));
                }
            }
            snapshot.context = Some(context);
        }
        Ok(Some(CachedActorModifiers { slots, actor_index }))
    }

    pub fn get_stat_modifiers_for_actor(
        &self,
        actor_index: usize,
        active_actor: usize,
        now_us: u64,
    ) -> Result<BTreeMap<String, Ratio>, DispatchError> {
        self.aggregate_modifiers(now_us, None, |buff| match &buff.recipient {
            BuffRecipient::SelfActor => buff.owner_actor == actor_index,
            BuffRecipient::ActiveActor => actor_index == active_actor,
            BuffRecipient::TeamAll => true,
            BuffRecipient::SpecificActor(index) => *index == actor_index,
            BuffRecipient::SpecificTarget(_) => false,
        })
    }

    /// Query actor modifiers while applying explicit owner-life semantics.
    /// Buff owners absent from `living_sources` are inactive only for
    /// `WhileAlive`; snapshot modifiers keep their captured values.
    pub fn get_stat_modifiers_for_actor_with_living_sources(
        &self,
        actor_index: usize,
        active_actor: usize,
        now_us: u64,
        living_sources: &std::collections::BTreeSet<usize>,
    ) -> Result<BTreeMap<String, Ratio>, DispatchError> {
        self.aggregate_modifiers(now_us, Some(living_sources), |buff| match &buff.recipient {
            BuffRecipient::SelfActor => buff.owner_actor == actor_index,
            BuffRecipient::ActiveActor => actor_index == active_actor,
            BuffRecipient::TeamAll => true,
            BuffRecipient::SpecificActor(index) => *index == actor_index,
            BuffRecipient::SpecificTarget(_) => false,
        })
    }

    pub fn get_stat_modifiers_for_actor_with_living_sources_borrowed<'a>(
        &'a self,
        actor_index: usize,
        active_actor: usize,
        now_us: u64,
        living_sources: &std::collections::BTreeSet<usize>,
    ) -> Result<Vec<(&'a str, Ratio)>, DispatchError> {
        self.aggregate_modifiers_borrowed(now_us, Some(living_sources), |buff| {
            match &buff.recipient {
                BuffRecipient::SelfActor => buff.owner_actor == actor_index,
                BuffRecipient::ActiveActor => actor_index == active_actor,
                BuffRecipient::TeamAll => true,
                BuffRecipient::SpecificActor(index) => *index == actor_index,
                BuffRecipient::SpecificTarget(_) => false,
            }
        })
    }

    pub fn get_stat_modifiers_for_target(
        &self,
        target_id: &str,
        now_us: u64,
    ) -> Result<BTreeMap<String, Ratio>, DispatchError> {
        self.aggregate_modifiers(now_us, None, |buff| {
            buff.recipient.matches_target_str(target_id)
        })
    }

    pub fn get_stat_modifier_for_target_index(
        &self,
        target_index: usize,
        now_us: u64,
        stat: &str,
    ) -> Result<Ratio, DispatchError> {
        if !self.may_have_target_index(target_index) {
            return Ok(Ratio::zero());
        }
        let mut entry = Ratio::zero();
        for buff in &self.active_buffs {
            let stacks = buff.effective_stacks_at(now_us);
            if stacks == 0 || !buff.recipient.matches_target_index(target_index) {
                continue;
            }
            if let Some(ratio) = buff.stat_modifiers.get(stat) {
                entry = add_stacked_modifier(entry, *ratio, stacks)?;
            }
        }
        Ok(entry)
    }

    /// Sum active stacks carrying an exact caller-defined tag on one target.
    /// The manager treats tags as opaque labels; domain policy belongs to the
    /// caller. Expired instances are excluded at the supplied simulation time.
    pub fn active_tagged_stacks_for_target(
        &self,
        target_id: &str,
        tag: &str,
        now_us: u64,
    ) -> Result<u32, DispatchError> {
        let mut total = 0u32;
        for buff in &self.active_buffs {
            let stacks = buff.effective_stacks_at(now_us);
            if stacks > 0
                && buff.semantic_tags.contains(tag)
                && buff.recipient.matches_target_str(target_id)
            {
                total = total
                    .checked_add(stacks)
                    .ok_or(DispatchError::ArithmeticOverflow)?;
            }
        }
        Ok(total)
    }

    pub fn active_tagged_stacks_for_target_index(
        &self,
        target_index: usize,
        tag: &str,
        now_us: u64,
    ) -> Result<u32, DispatchError> {
        if !self.may_have_target_index(target_index) {
            return Ok(0);
        }
        let mut total = 0u32;
        for buff in &self.active_buffs {
            let stacks = buff.effective_stacks_at(now_us);
            if stacks > 0
                && buff.semantic_tags.contains(tag)
                && buff.recipient.matches_target_index(target_index)
            {
                total = total
                    .checked_add(stacks)
                    .ok_or(DispatchError::ArithmeticOverflow)?;
            }
        }
        Ok(total)
    }

    pub fn aggregate_modifiers_borrowed<'a>(
        &'a self,
        now_us: u64,
        living_sources: Option<&std::collections::BTreeSet<usize>>,
        applies: impl Fn(&ActiveBuffInstance) -> bool,
    ) -> Result<Vec<(&'a str, Ratio)>, DispatchError> {
        let mut result: Vec<(&'a str, Ratio)> = Vec::new();
        for buff in &self.active_buffs {
            let stacks = buff.effective_stacks_at(now_us);
            if stacks == 0 {
                continue;
            }

            if applies(buff) {
                let source_is_active = match (buff.source_lifetime, living_sources) {
                    (BuffSourceLifetime::WhileAlive, Some(living)) => {
                        living.contains(&buff.owner_actor)
                    }
                    (BuffSourceLifetime::WhileAlive, None) => {
                        return Err(DispatchError::MissingSourceLivenessContext);
                    }
                    (BuffSourceLifetime::Snapshot, _) => true,
                };
                if !source_is_active {
                    continue;
                }
                for (stat, ratio) in &buff.stat_modifiers {
                    if let Some((_, total)) = result.iter_mut().find(|(name, _)| *name == stat) {
                        *total = add_stacked_modifier(*total, *ratio, stacks)?;
                    } else {
                        result.push((stat, add_stacked_modifier(Ratio::zero(), *ratio, stacks)?));
                    }
                }
            }
        }
        Ok(result)
    }

    fn aggregate_modifiers(
        &self,
        now_us: u64,
        living_sources: Option<&std::collections::BTreeSet<usize>>,
        applies: impl Fn(&ActiveBuffInstance) -> bool,
    ) -> Result<BTreeMap<String, Ratio>, DispatchError> {
        let borrowed = self.aggregate_modifiers_borrowed(now_us, living_sources, applies)?;
        let mut result = BTreeMap::new();
        for (stat, ratio) in borrowed {
            result.insert(stat.to_string(), ratio);
        }
        Ok(result)
    }
}
