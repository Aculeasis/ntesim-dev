//! Clock-indexed semantic deadlines. Frozen domains do not participate in the
//! absolute scheduler until a real lifecycle transition resumes their clock.
use super::events::{GameEventData, ScheduledGameEvent};
use ntesim_core::kernel::timing::{ClockDomain, ClockProgression, PauseOwner, RuntimeModeClock};
use std::cell::Cell;
use std::collections::{BTreeMap, BinaryHeap};

#[derive(Clone, Debug, PartialEq, Eq)]
struct TimedEvent {
    event: ScheduledGameEvent,
    payload_pause_offset: u64,
}
impl TimedEvent {
    /// Expose the projected deadline to the editor, then restore the domain
    /// clock even if the editor failed after partially updating the event.
    fn edit<T>(
        &mut self,
        now_us: u64,
        elapsed_us: u64,
        edit: impl FnOnce(&mut ScheduledGameEvent) -> Result<T, String>,
    ) -> Result<T, String> {
        let offset = now_us - elapsed_us;
        super::timer_policy::project_payload(
            &mut self.event.data,
            offset - self.payload_pause_offset,
        );
        self.payload_pause_offset = offset;
        self.event.time_us = projected_time(now_us, elapsed_us, self.event.time_us);
        let result = edit(&mut self.event);
        self.event.time_us = elapsed_us
            .checked_add(self.event.time_us.saturating_sub(now_us))
            .expect("semantic deadline is bounded by its absolute input");
        result
    }
}

impl Ord for TimedEvent {
    fn cmp(&self, other: &Self) -> std::cmp::Ordering {
        self.event.cmp(&other.event)
    }
}
impl PartialOrd for TimedEvent {
    fn partial_cmp(&self, other: &Self) -> Option<std::cmp::Ordering> {
        Some(self.cmp(other))
    }
}

#[derive(Clone, Debug)]
struct DomainQueue {
    domain: ClockDomain,
    elapsed_us: u64,
    running: bool,
    events: BinaryHeap<Box<TimedEvent>>,
}

impl DomainQueue {
    fn advance(&mut self, delta: u64, change: Option<ClockProgression>) -> bool {
        if self.events.is_empty() {
            return false;
        }
        // Elapsed time belongs to the old policy, even at a pause boundary.
        if self.running {
            self.elapsed_us += delta;
        }
        if let Some(policy) = change {
            self.running = policy.progresses(self.domain);
        }
        true
    }
}

#[derive(Clone, Copy, Debug)]
pub(crate) struct EventHead {
    pub(crate) time_us: u64,
    pub(crate) kind: HeadKind,
    pub(crate) priority: crate::execution::CausalPriority,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum HeadKind {
    Admission,
    EnergyWait { index: usize },
    ResumeEnergyWait,
    Other,
}

impl EventHead {
    fn new(time_us: u64, event: &ScheduledGameEvent) -> Self {
        let kind = match event.data {
            GameEventData::ActionAdmission { .. }
            | GameEventData::SwitchActor { .. }
            | GameEventData::LiveBranch { .. } => HeadKind::Admission,
            GameEventData::LiveEnergyWait { wait_index } => {
                HeadKind::EnergyWait { index: wait_index }
            }
            GameEventData::ResumeLiveEnergyWait => HeadKind::ResumeEnergyWait,
            _ => HeadKind::Other,
        };
        Self {
            time_us,
            kind,
            priority: event.priority,
        }
    }
}

fn projected_time(now_us: u64, elapsed_us: u64, deadline: u64) -> u64 {
    now_us.saturating_add(deadline.saturating_sub(elapsed_us))
}

/// Command indices identify the authored input. Its one possible playback
/// shares that provenance but starts a fresh cast for owner effects.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub(crate) struct CastId {
    pub(crate) command_index: usize,
    pub(crate) playback: bool,
}

// The heaps move pointers while restoring priority. Reuse a bounded number
// of their allocations across deliveries, never the previous event's payload.
#[derive(Debug, Default)]
struct EventStorage {
    #[allow(clippy::vec_box)] // Free list for the boxed heap entries.
    spare: Vec<Box<TimedEvent>>,
}

impl Clone for EventStorage {
    fn clone(&self) -> Self {
        // Forecasts need the queued events only.
        Self::default()
    }
}

impl EventStorage {
    const SPARE_LIMIT: usize = 16;

    fn store(&mut self, event: TimedEvent) -> Box<TimedEvent> {
        if let Some(mut slot) = self.spare.pop() {
            *slot = event;
            slot
        } else {
            Box::new(event)
        }
    }

    fn take(&mut self, mut slot: Box<TimedEvent>) -> TimedEvent {
        if self.spare.len() >= Self::SPARE_LIMIT {
            return *slot;
        }
        let event = TimedEvent {
            event: ScheduledGameEvent {
                data: std::mem::replace(&mut slot.event.data, GameEventData::ResumeLiveEnergyWait),
                ..slot.event
            },
            payload_pause_offset: slot.payload_pause_offset,
        };
        self.spare.push(slot);
        event
    }
}

#[derive(Clone, Debug)]
pub(crate) struct EventQueue {
    now_us: u64,
    // Only the active clock domains participate in each head scan. Keep
    // them contiguous and sorted for deterministic iteration and draining.
    domains: Vec<DomainQueue>,
    spare_events: Vec<BinaryHeap<Box<TimedEvent>>>,
    storage: EventStorage,
    policy: ClockProgression,
    next_head: Cell<Option<Option<(usize, EventHead)>>>,
    detached_domains: BTreeMap<u64, ClockDomain>,
    action_domains: BTreeMap<PauseOwner, ClockDomain>,
    mode_contexts: BTreeMap<(usize, u64), PauseOwner>,
    bud_stop_exception: bool,
    replay_context: Option<PauseOwner>,
    event_replay_context: Option<PauseOwner>,
}

impl Default for EventQueue {
    fn default() -> Self {
        Self {
            now_us: 0,
            domains: Vec::new(),
            spare_events: Vec::new(),
            storage: EventStorage::default(),
            policy: ClockProgression::default(),
            next_head: Cell::new(None),
            detached_domains: BTreeMap::new(),
            action_domains: Default::default(),
            mode_contexts: Default::default(),
            bud_stop_exception: false,
            replay_context: None,
            event_replay_context: None,
        }
    }
}

impl EventQueue {
    pub(crate) fn new() -> Self {
        Self::default()
    }
    pub(crate) fn sync(&mut self, clock: &RuntimeModeClock) -> Result<(), String> {
        let now_us = clock.absolute_us();
        let delta = now_us
            .checked_sub(self.now_us)
            .ok_or("queue clock reversal")?;
        let policy = clock.progression_policy();
        let changed = policy != self.policy;
        self.detached_domains.clear();
        if delta == 0 && !changed {
            // Empty domains have no visible head and can be pruned when
            // time or policy next changes.
            return Ok(());
        }
        let previous_len = self.domains.len();
        self.domains.retain_mut(|queue| {
            if queue.advance(delta, changed.then_some(policy)) {
                return true;
            }
            // Several action clocks can finish on the same tick. Recycle a
            // bounded set of small heaps, never a large scripted queue.
            if (1..=16).contains(&queue.events.capacity()) && self.spare_events.len() < 4 {
                self.spare_events.push(std::mem::take(&mut queue.events));
            }
            false
        });
        // Future running heads keep their absolute times under the same policy.
        // Pruning can shift the cached slot. When time catches up, recheck ties.
        if changed
            || self.domains.len() != previous_len
            || (delta != 0
                && self
                    .next_head
                    .get()
                    .flatten()
                    .is_some_and(|(_, head)| head.time_us <= now_us))
        {
            self.next_head.set(None);
        }
        self.now_us = now_us;
        self.policy = policy;
        Ok(())
    }
    pub(crate) fn push(&mut self, event: ScheduledGameEvent) {
        let domain = self.detached_domains.remove(&event.seq).unwrap_or_else(|| {
            let domain = self.domain(&event.data);
            if matches!(domain, ClockDomain::Action { .. })
                && let Some(context) = self.replay_context.or(self.event_replay_context)
            {
                ClockDomain::ReplayAction { context }
            } else if event.time_us == self.now_us
                && super::timer_policy::immediate_callback(&event.data)
            {
                ClockDomain::Absolute
            } else {
                domain
            }
        });
        self.push_on(domain, event);
    }
    pub(crate) fn cast_id(&self, owner: usize, command_index: usize) -> CastId {
        let playback = self
            .replay_context
            .or(self.event_replay_context)
            .is_some_and(|context| {
                context.owner == owner && context.generation == command_index as u64
            });
        CastId {
            command_index,
            playback,
        }
    }
    pub(crate) fn begin_replay(&mut self, context: PauseOwner) -> Result<(), String> {
        if self.replay_context.replace(context).is_some() {
            return Err("recursive replay timer context".into());
        }
        Ok(())
    }
    pub(crate) fn end_replay(&mut self) {
        self.replay_context = None;
    }
    pub(crate) fn end_event(&mut self) {
        self.event_replay_context = None;
    }
    pub(crate) fn event_replay(&self) -> Option<PauseOwner> {
        self.event_replay_context
    }
    pub(crate) fn has_replay(&self, context: PauseOwner) -> bool {
        self.domains.iter().any(|queue| {
            queue.domain == ClockDomain::ReplayAction { context } && !queue.events.is_empty()
        })
    }
    pub(crate) fn cancel_action(&mut self, context: PauseOwner) -> usize {
        self.next_head.set(None);
        let mut cancelled = 0;
        self.domains.retain(|queue| {
            let owner = match queue.domain {
                ClockDomain::Action { context, .. }
                | ClockDomain::ContinuingAction { context }
                | ClockDomain::ReplayAction { context } => context,
                _ => return true,
            };
            if owner != context {
                return true;
            }
            cancelled += queue
                .events
                .iter()
                .filter(|event| matches!(event.event.data, GameEventData::HitDelivery { .. }))
                .count();
            false
        });
        cancelled
    }
    fn mode_clock_key(event: &GameEventData) -> Option<(usize, u64)> {
        match event {
            GameEventData::Content(event) => event.mode_clock_key(),
            _ => None,
        }
    }
    fn is_bud_activity(event: &GameEventData) -> bool {
        // Mirror Image starts on the parent bud's clock, before the copy fires.
        matches!(
            event,
            GameEventData::ReactionPistil(_)
                | GameEventData::ReactionPistilImpact(_)
                | GameEventData::Content(crate::callbacks::ContentEvent::IroiBudCopyCheck { .. })
        )
    }
    fn domain(&self, event: &GameEventData) -> ClockDomain {
        if Self::is_bud_activity(event) {
            return ClockDomain::AutonomousActivity {
                advance_during_active_stop: self.bud_stop_exception,
            };
        }
        if let Some(context) =
            Self::mode_clock_key(event).and_then(|mode| self.mode_contexts.get(&mode))
        {
            return ClockDomain::Action {
                context: *context,
                advance_during_active_stop: true,
            };
        }
        super::timer_policy::domain(event)
    }
    pub(crate) fn set_bud_stop_exception(&mut self, enabled: bool) {
        if self.bud_stop_exception == enabled {
            return;
        }
        self.bud_stop_exception = enabled;
        for event in self.drain() {
            if Self::is_bud_activity(&event.data) {
                self.detached_domains.remove(&event.seq);
            }
            self.push(event);
        }
    }
    pub(crate) fn bind_mode(&mut self, generation: u64, context: PauseOwner) {
        let target = (context.owner, generation);
        self.mode_contexts.insert(target, context);
        // Mode setup schedules its finite callbacks before admission commits.
        for event in self.drain() {
            if Self::mode_clock_key(&event.data) == Some(target) {
                self.detached_domains.remove(&event.seq);
                let domain = self.domain(&event.data);
                self.push_on(domain, event);
            } else {
                self.push(event);
            }
        }
    }
    pub(crate) fn push_on(&mut self, mut domain: ClockDomain, mut event: ScheduledGameEvent) {
        self.next_head.set(None);
        if let ClockDomain::Action { context, .. } = domain {
            domain = self.action_domains.get(&context).copied().unwrap_or(domain);
        }
        let index = match self
            .domains
            .binary_search_by_key(&domain, |queue| queue.domain)
        {
            Ok(index) => index,
            Err(index) => {
                self.domains.insert(
                    index,
                    DomainQueue {
                        domain,
                        running: self.policy.progresses(domain),
                        elapsed_us: self.now_us,
                        events: self.spare_events.pop().unwrap_or_default(),
                    },
                );
                index
            }
        };
        let queue = &mut self.domains[index];
        event.time_us = queue
            .elapsed_us
            .checked_add(event.time_us.saturating_sub(self.now_us))
            .expect("semantic deadline is bounded by its absolute input");
        queue.events.push(self.storage.store(TimedEvent {
            event,
            payload_pause_offset: self.now_us - queue.elapsed_us,
        }));
    }
    pub(crate) fn bind_action(&mut self, domain: ClockDomain) {
        let context = match domain {
            ClockDomain::Action {
                context,
                advance_during_active_stop: true,
            }
            | ClockDomain::ContinuingAction { context } => context,
            _ => return,
        };
        let old = self
            .action_domains
            .insert(context, domain)
            .unwrap_or(ClockDomain::Action {
                context,
                advance_during_active_stop: false,
            });
        if old == domain {
            return;
        }
        if let Some(index) = self.domains.iter().position(|queue| queue.domain == old) {
            let queue = self.domains.remove(index);
            self.next_head.set(None);
            for slot in queue.events {
                let event = self.storage.take(slot);
                self.push_on(
                    domain,
                    Self::project_owned(self.now_us, queue.elapsed_us, event),
                );
            }
        }
    }
    #[cfg(test)]
    fn projected(&self, queue: &DomainQueue, timed: &TimedEvent) -> ScheduledGameEvent {
        Self::project_owned(self.now_us, queue.elapsed_us, timed.clone())
    }

    fn project_owned(now_us: u64, elapsed_us: u64, mut timed: TimedEvent) -> ScheduledGameEvent {
        let paused = now_us - elapsed_us - timed.payload_pause_offset;
        super::timer_policy::project_payload(&mut timed.event.data, paused);
        timed.event.time_us = projected_time(now_us, elapsed_us, timed.event.time_us);
        timed.event
    }

    fn next_head(&self) -> Option<(usize, EventHead)> {
        if let Some(cached) = self.next_head.get() {
            return cached;
        }
        let next = self
            .domains
            .iter()
            .enumerate()
            .filter_map(|(index, queue)| {
                let event = &queue.events.peek()?.event;
                (queue.running || event.time_us <= queue.elapsed_us).then(|| {
                    (
                        index,
                        projected_time(self.now_us, queue.elapsed_us, event.time_us),
                        event,
                    )
                })
            })
            .min_by_key(|(_, time, event)| (*time, event.priority, event.seq))
            .map(|(index, time, event)| (index, EventHead::new(time, event)));
        self.next_head.set(Some(next));
        next
    }
    pub(crate) fn peek(&self) -> Option<EventHead> {
        self.next_head().map(|(_, head)| head)
    }
    pub(crate) fn pop(&mut self) -> Option<ScheduledGameEvent> {
        let (index, _) = self.next_head()?;
        self.next_head.set(None);
        let queue = &mut self.domains[index];
        self.event_replay_context = match queue.domain {
            ClockDomain::ReplayAction { context } => Some(context),
            _ => None,
        };
        Some(Self::project_owned(
            self.now_us,
            queue.elapsed_us,
            self.storage.take(queue.events.pop()?),
        ))
    }
    pub(crate) fn len(&self) -> usize {
        self.domains.iter().map(|queue| queue.events.len()).sum()
    }
    #[cfg(test)]
    pub(crate) fn is_empty(&self) -> bool {
        self.len() == 0
    }
    /// Transfer earned pauses before cancelling the old cast. Only the clock
    /// changes. The callback still owns its original contact and onset time.
    pub(crate) fn inherit_hit_pauses(
        &mut self,
        actor: usize,
        command: usize,
        cancelled: Option<ClockDomain>,
    ) {
        let mut pending = Vec::new();
        for queue in &mut self.domains {
            let Some(context) = queue.domain.live_action_context() else {
                continue;
            };
            if context.owner != actor {
                continue;
            }
            let replacing = Some(queue.domain) == cancelled;
            queue.events.retain(|timed| {
                if let GameEventData::Content(event) = &timed.event.data
                    && event.carries_hit_pause(replacing)
                {
                    pending.push(Self::project_owned(
                        self.now_us,
                        queue.elapsed_us,
                        timed.as_ref().clone(),
                    ));
                    return false;
                }
                true
            });
        }
        let domain = super::timer_policy::action(actor, command, false);
        for event in pending {
            self.push_on(domain, event);
        }
    }

    /// Retain the pulses of actors that the interrupted cast already issued.
    pub(crate) fn interrupt_cast(
        &mut self,
        domain: ClockDomain,
        launched: impl Fn(&str, u64) -> bool,
    ) -> usize {
        let mut cancelled_hits = 0;
        if let Some(queue) = self.domains.iter_mut().find(|queue| queue.domain == domain) {
            self.next_head.set(None);
            queue.events.retain(|timed| {
                if timed.event.time_us <= queue.elapsed_us {
                    return true;
                }
                if let GameEventData::HitDelivery {
                    damage_effect_id, ..
                } = &timed.event.data
                {
                    if launched(damage_effect_id, timed.event.time_us - queue.elapsed_us) {
                        return true;
                    }
                    cancelled_hits += 1;
                }
                !Self::cast_work(&timed.event.data)
            });
        }
        cancelled_hits
    }

    fn cast_work(data: &GameEventData) -> bool {
        matches!(
            data,
            GameEventData::HitDelivery { .. } | GameEventData::Content(_)
        )
    }

    /// Outstanding montage work on this exact cast clock, including a Skill
    /// that still owns recovery on return. Detached work cannot extend a gate.
    pub(crate) fn cast_deadline(&self, domain: ClockDomain, completion: u64) -> Option<u64> {
        let queue = self.domains.iter().find(|queue| queue.domain == domain)?;
        queue
            .events
            .iter()
            .filter_map(|timed| {
                let at = projected_time(self.now_us, queue.elapsed_us, timed.event.time_us);
                if let GameEventData::Content(marker) = &timed.event.data
                    && !marker.requires_followup_wait()
                {
                    return None;
                }
                (at <= completion && Self::cast_work(&timed.event.data)).then_some(at)
            })
            .max()
    }

    pub(crate) fn hit_delivery_count(&self) -> usize {
        self.raw_iter()
            .filter(|(_, e)| matches!(e.data, GameEventData::HitDelivery { .. }))
            .count()
    }

    #[cfg(test)]
    pub(crate) fn iter(&self) -> impl Iterator<Item = ScheduledGameEvent> + '_ {
        self.domains.iter().flat_map(move |queue| {
            queue
                .events
                .iter()
                .map(move |event| self.projected(queue, event))
        })
    }
    pub(crate) fn raw_iter(&self) -> impl Iterator<Item = (u64, &ScheduledGameEvent)> + '_ {
        let now_us = self.now_us;
        self.domains.iter().flat_map(move |queue| {
            let elapsed_us = queue.elapsed_us;
            queue.events.iter().map(move |timed| {
                (
                    projected_time(now_us, elapsed_us, timed.event.time_us),
                    &timed.event,
                )
            })
        })
    }
    pub(crate) fn contains_seq(&self, seq: u64) -> bool {
        self.domains
            .iter()
            .any(|queue| queue.events.iter().any(|timed| timed.event.seq == seq))
    }
    pub(crate) fn remove_seq(&mut self, seq: u64) {
        self.next_head.set(None);
        for queue in &mut self.domains {
            queue.events.retain(|timed| timed.event.seq != seq);
        }
    }
    fn edit_by_seq<T>(
        &mut self,
        seq: u64,
        edit: impl FnOnce(&mut ScheduledGameEvent) -> Result<T, String>,
    ) -> Result<Option<T>, String> {
        for queue in &mut self.domains {
            let Some(index) = queue
                .events
                .as_slice()
                .iter()
                .position(|timed| timed.event.seq == seq)
            else {
                continue;
            };
            self.next_head.set(None);
            if index == 0 {
                let mut head = queue.events.peek_mut().expect("located queue head");
                return head.edit(self.now_us, queue.elapsed_us, edit).map(Some);
            }
            let mut events = std::mem::take(&mut queue.events).into_vec();
            debug_assert_eq!(events[index].event.seq, seq);
            let result = events[index].edit(self.now_us, queue.elapsed_us, edit);
            queue.events = BinaryHeap::from(events);
            return result.map(Some);
        }
        Ok(None)
    }

    pub(crate) fn mutate_by_seq(
        &mut self,
        seq: u64,
        edit: impl FnOnce(&mut ScheduledGameEvent) -> Result<(), String>,
    ) -> Result<bool, String> {
        Ok(self.edit_by_seq(seq, edit)?.is_some())
    }

    pub(crate) fn mutate_by_seq_and_clone(
        &mut self,
        seq: u64,
        edit: impl FnOnce(&mut ScheduledGameEvent) -> Result<(), String>,
        clone_needed: bool,
    ) -> Result<Option<ScheduledGameEvent>, String> {
        self.edit_by_seq(seq, |event| {
            edit(event)?;
            Ok(clone_needed.then(|| event.clone()))
        })?
        .ok_or_else(|| "target sequence missing from queue".into())
    }

    pub(crate) fn update_events_in_place(
        &mut self,
        mut matches: impl FnMut(&ScheduledGameEvent) -> bool,
        mut updater: impl FnMut(u64, &mut ScheduledGameEvent) -> Result<Option<u64>, String>,
    ) -> Result<(), String> {
        for queue in &mut self.domains {
            let Some(first) = queue
                .events
                .as_slice()
                .iter()
                .position(|timed| matches(&timed.event))
            else {
                continue;
            };
            self.next_head.set(None);
            let mut events = std::mem::take(&mut queue.events).into_vec();
            let result = events[first..]
                .iter_mut()
                .enumerate()
                .try_for_each(|(i, timed)| {
                    if i != 0 && !matches(&timed.event) {
                        return Ok(());
                    }
                    timed.edit(self.now_us, queue.elapsed_us, |event| {
                        if let Some(deadline) = updater(event.time_us, event)? {
                            event.time_us = deadline;
                        }
                        Ok(())
                    })
                });
            queue.events = BinaryHeap::from(events);
            result?;
        }
        Ok(())
    }
    pub(crate) fn retain_raw(&mut self, mut keep: impl FnMut(u64, &ScheduledGameEvent) -> bool) {
        self.next_head.set(None);
        let now = self.now_us;
        for queue in &mut self.domains {
            let elapsed = queue.elapsed_us;
            queue.events.retain(|timed| {
                let time_us = projected_time(now, elapsed, timed.event.time_us);
                keep(time_us, &timed.event)
            });
        }
    }
    pub(crate) fn drain(&mut self) -> std::vec::IntoIter<ScheduledGameEvent> {
        self.next_head.set(None);
        let mut events = Vec::with_capacity(self.len());
        // Mode changes typically reinsert the same events. Keep the empty
        // heaps until sync, with a fresh clock origin for projected deadlines.
        for queue in &mut self.domains {
            for slot in queue.events.drain() {
                let event = self.storage.take(slot);
                self.detached_domains.insert(event.event.seq, queue.domain);
                events.push(Self::project_owned(self.now_us, queue.elapsed_us, event));
            }
            queue.elapsed_us = self.now_us;
        }
        events.into_iter()
    }
    pub(crate) fn replace(&mut self, events: Vec<ScheduledGameEvent>) {
        self.next_head.set(None);
        for queue in &mut self.domains {
            queue.events.clear();
            queue.elapsed_us = self.now_us;
        }
        self.extend(events);
    }
    #[cfg(test)]
    pub(crate) fn clear(&mut self) {
        self.next_head.set(None);
        self.domains.clear();
        self.detached_domains.clear();
    }
    pub(crate) fn retain(&mut self, mut keep: impl FnMut(&ScheduledGameEvent) -> bool) {
        self.next_head.set(None);
        let now = self.now_us;
        for queue in &mut self.domains {
            let elapsed = queue.elapsed_us;
            queue.events.retain(|timed| {
                if now == elapsed && timed.event.time_us >= now {
                    keep(&timed.event)
                } else {
                    keep(&Self::project_owned(now, elapsed, timed.as_ref().clone()))
                }
            });
        }
    }
    #[cfg(test)]
    pub(crate) fn into_vec(self) -> Vec<ScheduledGameEvent> {
        self.iter().collect()
    }
    #[cfg(test)]
    pub(crate) fn into_sorted_vec(self) -> Vec<ScheduledGameEvent> {
        let mut events = self.into_vec();
        events.sort();
        events
    }
}
impl Extend<ScheduledGameEvent> for EventQueue {
    fn extend<T: IntoIterator<Item = ScheduledGameEvent>>(&mut self, events: T) {
        for event in events {
            self.push(event);
        }
    }
}
impl From<Vec<ScheduledGameEvent>> for EventQueue {
    fn from(events: Vec<ScheduledGameEvent>) -> Self {
        let mut queue = Self::new();
        queue.extend(events);
        queue
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::callbacks::ContentEvent;
    use ntesim_core::execution::CausalPriority;

    #[test]
    fn reused_queue_storage_keeps_only_live_events_in_forecasts() {
        let mut queue = EventQueue::new();
        let event = |seq: u64| ScheduledGameEvent {
            time_us: 100 - seq,
            priority: CausalPriority::ProcCallback,
            seq,
            data: GameEventData::LiveEnergyWait {
                wait_index: seq as usize,
            },
        };
        for seq in 0..32 {
            queue.push_on(ClockDomain::World, event(seq));
        }
        for seq in (0..32).rev() {
            assert_eq!(queue.pop(), Some(event(seq)));
        }
        assert_eq!(queue.storage.spare.len(), EventStorage::SPARE_LIMIT);
        for seq in [32, 34, 33] {
            queue.push_on(ClockDomain::World, event(seq));
        }
        let mut forecast = queue.clone();
        assert!(forecast.storage.spare.is_empty());
        for queue in [&mut queue, &mut forecast] {
            for seq in [34, 33, 32] {
                assert_eq!(queue.pop(), Some(event(seq)));
            }
            assert_eq!(queue.pop(), None);
        }
    }

    #[test]
    fn edits_maintain_head_order_and_restore_deadlines_after_errors() {
        let mut queue = EventQueue::new();
        for seq in 1..=4 {
            queue.push_on(
                ClockDomain::World,
                ScheduledGameEvent {
                    time_us: seq * 10,
                    priority: CausalPriority::ProcCallback,
                    seq,
                    data: GameEventData::ResumeLiveEnergyWait,
                },
            );
        }
        assert_eq!(queue.peek().unwrap().time_us, 10);
        let edited = queue
            .mutate_by_seq_and_clone(
                1,
                |event| {
                    event.time_us = 50;
                    Ok(())
                },
                true,
            )
            .unwrap()
            .unwrap();
        assert_eq!(edited.time_us, 50);
        assert_eq!(queue.peek().unwrap().time_us, 20);
        assert!(
            queue
                .mutate_by_seq(3, |event| {
                    event.time_us = 5;
                    Ok(())
                })
                .unwrap()
        );
        assert_eq!(queue.peek().unwrap().time_us, 5);
        assert!(!queue.mutate_by_seq(99, |_| unreachable!()).unwrap());
        let error = queue.update_events_in_place(
            |event| event.seq == 3,
            |_, event| {
                event.time_us = 40;
                Err("invalid update".into())
            },
        );
        assert_eq!(error.unwrap_err(), "invalid update");
        assert_eq!(queue.peek().unwrap().time_us, 20);
        let order: Vec<_> = std::iter::from_fn(|| queue.pop())
            .map(|event| event.seq)
            .collect();
        assert_eq!(order, [2, 3, 4, 1]);
    }

    #[test]
    fn pruning_an_empty_domain_preserves_the_next_replay() {
        let context = PauseOwner {
            owner: 1,
            generation: 3,
        };
        let mut queue = EventQueue::new();
        for (domain, seq) in [
            (ClockDomain::World, 1),
            (ClockDomain::ReplayAction { context }, 2),
        ] {
            queue.push_on(
                domain,
                ScheduledGameEvent {
                    time_us: seq * 10,
                    priority: CausalPriority::ProcCallback,
                    seq,
                    data: GameEventData::ResumeLiveEnergyWait,
                },
            );
        }
        assert_eq!(queue.pop().unwrap().seq, 1);
        assert_eq!(queue.peek().unwrap().time_us, 20);
        let mut clock = RuntimeModeClock::default();
        clock.advance_to(10).unwrap();
        queue.sync(&clock).unwrap();
        assert_eq!(queue.pop().unwrap().time_us, 20);
        assert_eq!(queue.event_replay(), Some(context));
    }

    #[test]
    fn advancing_past_a_cached_head_rechecks_equal_time_order() {
        let mut queue = EventQueue::new();
        for (domain, time_us, seq) in [(ClockDomain::World, 5, 2), (ClockDomain::Absolute, 8, 1)] {
            queue.push_on(
                domain,
                ScheduledGameEvent {
                    time_us,
                    priority: CausalPriority::ProcCallback,
                    seq,
                    data: GameEventData::ResumeLiveEnergyWait,
                },
            );
        }
        assert_eq!(queue.peek().unwrap().time_us, 5);

        let mut clock = RuntimeModeClock::default();
        clock.advance_to(2).unwrap();
        queue.sync(&clock).unwrap();
        assert_eq!(queue.peek().unwrap().time_us, 5);

        clock.advance_to(9).unwrap();
        queue.sync(&clock).unwrap();
        assert_eq!(queue.pop().unwrap().seq, 1);
        assert_eq!(queue.pop().unwrap().seq, 2);
    }

    #[test]
    fn bind_mode_preserves_explicit_action_domains_of_other_events() {
        let mut queue = EventQueue::new();
        let adler_action = ClockDomain::Action {
            context: PauseOwner {
                owner: 1,
                generation: 0,
            },
            advance_during_active_stop: false,
        };
        queue.push_on(
            adler_action,
            ScheduledGameEvent {
                time_us: 2_000_000,
                priority: CausalPriority::ProcCallback,
                seq: 1,
                data: GameEventData::Content(ContentEvent::AdlerA1KarmaGrant { actor_index: 1 }),
            },
        );
        queue.push(ScheduledGameEvent {
            time_us: 3_000_000,
            priority: CausalPriority::ProcCallback,
            seq: 2,
            data: GameEventData::Content(ContentEvent::HotoriTimepiece(
                crate::characters::hotori::timepiece::Event::ModeDeadline {
                    owner: 0,
                    generation: 1,
                },
            )),
        });

        let hotori_ctx = PauseOwner {
            owner: 0,
            generation: 5,
        };
        queue.bind_action(ClockDomain::Action {
            context: hotori_ctx,
            advance_during_active_stop: true,
        });
        queue.bind_mode(1, hotori_ctx);

        let mut clock = RuntimeModeClock::default();
        clock
            .start_pause(
                hotori_ctx,
                ntesim_core::kernel::timing::ModePauseKind::ActiveStop,
                0,
            )
            .unwrap();
        queue.sync(&clock).unwrap();
        // A queue rebuild during an active stop must preserve the remaining
        // time of the frozen action as well as the running mode deadline.
        clock.advance_to(1_000_000).unwrap();
        queue.sync(&clock).unwrap();
        let pending = queue.drain().collect();
        queue.replace(pending);
        assert_eq!(queue.peek().unwrap().time_us, 3_000_000);
        let popped = queue.pop().unwrap();
        assert_eq!(popped.seq, 2);
        assert!(queue.peek().is_none());
        clock.end_pause(hotori_ctx, 5_000_000).unwrap();
        queue.sync(&clock).unwrap();
        let adler = queue.pop().unwrap();
        assert_eq!(adler.seq, 1);
        assert_eq!(adler.time_us, 7_000_000);
    }
}
