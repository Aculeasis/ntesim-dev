//! Clock-indexed semantic deadlines. Frozen domains do not participate in the
//! absolute scheduler until a real lifecycle transition resumes their clock.
use super::events::{GameEventData, ScheduledGameEvent};
use ntesim_core::kernel::timing::{ClockDomain, ClockProgression, RuntimeModeClock};
use std::cell::Cell;
use std::collections::{BTreeMap, BinaryHeap};

#[derive(Clone, Debug, PartialEq, Eq)]
struct TimedEvent {
    event: ScheduledGameEvent,
    payload_pause_offset: u64,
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

#[derive(Clone, Debug, Default)]
struct DomainQueue {
    elapsed_us: u64,
    running: bool,
    events: BinaryHeap<TimedEvent>,
}

impl DomainQueue {
    fn advance(&mut self, delta: u64, change: Option<(ClockDomain, ClockProgression)>) -> bool {
        if self.events.is_empty() {
            return false;
        }
        // Elapsed time belongs to the old policy, even at a pause boundary.
        if self.running {
            self.elapsed_us += delta;
        }
        if let Some((domain, policy)) = change {
            self.running = policy.progresses(domain);
        }
        true
    }
}

#[derive(Clone, Copy, Debug)]
pub(crate) struct EventHead {
    pub(crate) time_us: u64,
    pub(crate) kind: HeadKind,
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
        Self { time_us, kind }
    }
}

fn projected_time(now_us: u64, elapsed_us: u64, deadline: u64) -> u64 {
    now_us.saturating_add(deadline.saturating_sub(elapsed_us))
}

#[derive(Clone, Debug)]
pub(crate) struct EventQueue {
    now_us: u64,
    domains: BTreeMap<ClockDomain, DomainQueue>,
    policy: ClockProgression,
    next_head: Cell<Option<Option<(ClockDomain, EventHead)>>>,
    detached_domains: BTreeMap<u64, ClockDomain>,
    active_stop_actions: std::collections::BTreeSet<ntesim_core::kernel::timing::PauseOwner>,
    mode_contexts: BTreeMap<(usize, u64), ntesim_core::kernel::timing::PauseOwner>,
    bud_stop_exception: bool,
    replay_context: Option<ntesim_core::kernel::timing::PauseOwner>,
    event_replay_context: Option<ntesim_core::kernel::timing::PauseOwner>,
}

impl Default for EventQueue {
    fn default() -> Self {
        Self {
            now_us: 0,
            domains: BTreeMap::new(),
            policy: ClockProgression::default(),
            next_head: Cell::new(None),
            detached_domains: BTreeMap::new(),
            active_stop_actions: Default::default(),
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
        // Future running heads keep their absolute times under the same policy.
        // When time catches up, recheck ties with other domains.
        if changed
            || (delta != 0
                && self
                    .next_head
                    .get()
                    .flatten()
                    .is_some_and(|(_, head)| head.time_us <= now_us))
        {
            self.next_head.set(None);
        }
        self.domains
            .retain(|&domain, queue| queue.advance(delta, changed.then_some((domain, policy))));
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
    pub(crate) fn begin_replay(
        &mut self,
        context: ntesim_core::kernel::timing::PauseOwner,
    ) -> Result<(), String> {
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
    pub(crate) fn event_replay(&self) -> Option<ntesim_core::kernel::timing::PauseOwner> {
        self.event_replay_context
    }
    pub(crate) fn has_replay(&self, context: ntesim_core::kernel::timing::PauseOwner) -> bool {
        self.domains
            .get(&ClockDomain::ReplayAction { context })
            .is_some_and(|queue| !queue.events.is_empty())
    }
    pub(crate) fn cancel_action(
        &mut self,
        context: ntesim_core::kernel::timing::PauseOwner,
    ) -> usize {
        self.next_head.set(None);
        let mut cancelled = 0;
        self.domains.retain(|domain, queue| {
            if matches!(domain, ClockDomain::Action { context: owner, .. } | ClockDomain::ReplayAction { context: owner } if *owner == context) {
                cancelled += queue.events.iter().filter(|event| matches!(event.event.data, GameEventData::HitDelivery { .. })).count();
                false
            } else { true }
        });
        cancelled
    }
    fn mode_clock_key(event: &GameEventData) -> Option<(usize, u64)> {
        match event {
            GameEventData::Content(event) => event.mode_clock_key(),
            _ => None,
        }
    }
    fn domain(&self, event: &GameEventData) -> ClockDomain {
        if matches!(event, GameEventData::ReactionPistil(_)) {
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
            if matches!(event.data, GameEventData::ReactionPistil(_)) {
                self.detached_domains.remove(&event.seq);
            }
            self.push(event);
        }
    }
    pub(crate) fn bind_mode(
        &mut self,
        generation: u64,
        context: ntesim_core::kernel::timing::PauseOwner,
    ) {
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
            domain = ClockDomain::Action {
                context,
                advance_during_active_stop: self.active_stop_actions.contains(&context),
            };
        }
        let queue = self.domains.entry(domain).or_insert_with(|| DomainQueue {
            running: self.policy.progresses(domain),
            elapsed_us: self.now_us,
            ..Default::default()
        });
        event.time_us = queue
            .elapsed_us
            .checked_add(event.time_us.saturating_sub(self.now_us))
            .expect("semantic deadline is bounded by its absolute input");
        queue.events.push(TimedEvent {
            event,
            payload_pause_offset: self.now_us - queue.elapsed_us,
        });
    }
    pub(crate) fn allow_active_stop(&mut self, context: ntesim_core::kernel::timing::PauseOwner) {
        if !self.active_stop_actions.insert(context) {
            return;
        }
        let old = ClockDomain::Action {
            context,
            advance_during_active_stop: false,
        };
        if let Some(queue) = self.domains.remove(&old) {
            self.next_head.set(None);
            for event in queue.events {
                self.push_on(
                    old,
                    Self::project_owned(self.now_us, queue.elapsed_us, event),
                );
            }
        }
    }
    fn projected(&self, queue: &DomainQueue, timed: &TimedEvent) -> ScheduledGameEvent {
        Self::project_owned(self.now_us, queue.elapsed_us, timed.clone())
    }

    fn project_owned(now_us: u64, elapsed_us: u64, mut timed: TimedEvent) -> ScheduledGameEvent {
        let paused = now_us - elapsed_us - timed.payload_pause_offset;
        super::timer_policy::project_payload(&mut timed.event.data, paused);
        timed.event.time_us = projected_time(now_us, elapsed_us, timed.event.time_us);
        timed.event
    }

    fn next_head(&self) -> Option<(ClockDomain, EventHead)> {
        if let Some(cached) = self.next_head.get() {
            return cached;
        }
        let next = self
            .domains
            .iter()
            .filter_map(|(&domain, queue)| {
                let event = &queue.events.peek()?.event;
                (queue.running || event.time_us <= queue.elapsed_us).then(|| {
                    (
                        domain,
                        projected_time(self.now_us, queue.elapsed_us, event.time_us),
                        event,
                    )
                })
            })
            .min_by_key(|(_, time, event)| (*time, event.priority, event.seq))
            .map(|(domain, time, event)| (domain, EventHead::new(time, event)));
        self.next_head.set(Some(next));
        next
    }
    pub(crate) fn peek(&self) -> Option<EventHead> {
        self.next_head().map(|(_, head)| head)
    }
    pub(crate) fn pop(&mut self) -> Option<ScheduledGameEvent> {
        let (domain, _) = self.next_head()?;
        self.next_head.set(None);
        self.event_replay_context = match domain {
            ClockDomain::ReplayAction { context } => Some(context),
            _ => None,
        };
        let queue = self.domains.get_mut(&domain)?;
        Some(Self::project_owned(
            self.now_us,
            queue.elapsed_us,
            queue.events.pop()?,
        ))
    }
    pub(crate) fn len(&self) -> usize {
        self.domains.values().map(|queue| queue.events.len()).sum()
    }
    #[cfg(test)]
    pub(crate) fn is_empty(&self) -> bool {
        self.len() == 0
    }
    pub(crate) fn hit_delivery_count(&self) -> usize {
        self.iter()
            .filter(|e| matches!(e.data, GameEventData::HitDelivery { .. }))
            .count()
    }

    pub(crate) fn iter(&self) -> impl Iterator<Item = ScheduledGameEvent> + '_ {
        self.domains.values().flat_map(move |queue| {
            queue
                .events
                .iter()
                .map(move |event| self.projected(queue, event))
        })
    }
    pub(crate) fn raw_iter(&self) -> impl Iterator<Item = (u64, &ScheduledGameEvent)> + '_ {
        let now_us = self.now_us;
        self.domains.values().flat_map(move |queue| {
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
            .values()
            .any(|queue| queue.events.iter().any(|timed| timed.event.seq == seq))
    }
    pub(crate) fn remove_seq(&mut self, seq: u64) {
        self.next_head.set(None);
        for queue in self.domains.values_mut() {
            queue.events.retain(|timed| timed.event.seq != seq);
        }
    }
    pub(crate) fn mutate_by_seq(
        &mut self,
        seq: u64,
        f: impl FnOnce(&mut ScheduledGameEvent) -> Result<(), String>,
    ) -> Result<bool, String> {
        let now_us = self.now_us;
        let mut f = Some(f);
        for queue in self.domains.values_mut() {
            if !queue.events.iter().any(|timed| timed.event.seq == seq) {
                continue;
            }
            let elapsed_us = queue.elapsed_us;
            let mut vec = std::mem::take(&mut queue.events).into_vec();
            let mut res = Ok(());
            for timed in &mut vec {
                if timed.event.seq == seq {
                    let paused = now_us - elapsed_us - timed.payload_pause_offset;
                    super::timer_policy::project_payload(&mut timed.event.data, paused);
                    timed.event.time_us = projected_time(now_us, elapsed_us, timed.event.time_us);
                    if let Some(func) = f.take() {
                        res = func(&mut timed.event);
                    }
                    timed.event.time_us = elapsed_us
                        .checked_add(timed.event.time_us.saturating_sub(now_us))
                        .expect("semantic deadline is bounded by its absolute input");
                    timed.payload_pause_offset = now_us - elapsed_us;
                    break;
                }
            }
            queue.events = BinaryHeap::from(vec);
            self.next_head.set(None);
            res?;
            return Ok(true);
        }
        Ok(false)
    }
    pub(crate) fn mutate_by_seq_and_clone(
        &mut self,
        seq: u64,
        f: impl FnOnce(&mut ScheduledGameEvent) -> Result<(), String>,
        clone_needed: bool,
    ) -> Result<Option<ScheduledGameEvent>, String> {
        let now_us = self.now_us;
        for queue in self.domains.values_mut() {
            if !queue.events.iter().any(|timed| timed.event.seq == seq) {
                continue;
            }
            let elapsed_us = queue.elapsed_us;
            let mut vec = std::mem::take(&mut queue.events).into_vec();
            let mut cloned = None;
            let mut res = Ok(());
            let mut f = Some(f);
            for timed in &mut vec {
                if timed.event.seq == seq {
                    let paused = now_us - elapsed_us - timed.payload_pause_offset;
                    super::timer_policy::project_payload(&mut timed.event.data, paused);
                    timed.event.time_us = projected_time(now_us, elapsed_us, timed.event.time_us);
                    if let Some(func) = f.take() {
                        res = func(&mut timed.event);
                    }
                    if clone_needed && res.is_ok() {
                        cloned = Some(timed.event.clone());
                    }
                    timed.event.time_us = elapsed_us
                        .checked_add(timed.event.time_us.saturating_sub(now_us))
                        .expect("semantic deadline is bounded by its absolute input");
                    timed.payload_pause_offset = now_us - elapsed_us;
                    break;
                }
            }
            queue.events = BinaryHeap::from(vec);
            self.next_head.set(None);
            res?;
            return Ok(cloned);
        }
        Err("target sequence missing from queue".into())
    }
    pub(crate) fn update_events_in_place(
        &mut self,
        mut matches: impl FnMut(&ScheduledGameEvent) -> bool,
        mut updater: impl FnMut(u64, &mut ScheduledGameEvent) -> Result<Option<u64>, String>,
    ) -> Result<(), String> {
        let now_us = self.now_us;
        let mut any_changed = false;
        for queue in self.domains.values_mut() {
            if !queue.events.iter().any(|timed| matches(&timed.event)) {
                continue;
            }
            let elapsed_us = queue.elapsed_us;
            let mut vec = std::mem::take(&mut queue.events).into_vec();
            let mut res = Ok(());
            for timed in &mut vec {
                if !matches(&timed.event) {
                    continue;
                }
                let paused = now_us - elapsed_us - timed.payload_pause_offset;
                super::timer_policy::project_payload(&mut timed.event.data, paused);
                let projected = projected_time(now_us, elapsed_us, timed.event.time_us);
                timed.event.time_us = projected;
                timed.payload_pause_offset = now_us - elapsed_us;
                match updater(projected, &mut timed.event) {
                    Ok(Some(new_abs)) => timed.event.time_us = new_abs,
                    Ok(None) => {}
                    Err(err) => {
                        res = Err(err);
                        timed.event.time_us = elapsed_us
                            .checked_add(timed.event.time_us.saturating_sub(now_us))
                            .expect("semantic deadline is bounded by its absolute input");
                        break;
                    }
                }
                timed.event.time_us = elapsed_us
                    .checked_add(timed.event.time_us.saturating_sub(now_us))
                    .expect("semantic deadline is bounded by its absolute input");
                any_changed = true;
            }
            queue.events = BinaryHeap::from(vec);
            res?;
        }
        if any_changed {
            self.next_head.set(None);
        }
        Ok(())
    }
    pub(crate) fn retain_raw(&mut self, mut keep: impl FnMut(u64, &ScheduledGameEvent) -> bool) {
        self.next_head.set(None);
        let now = self.now_us;
        for queue in self.domains.values_mut() {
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
        for (domain, queue) in std::mem::take(&mut self.domains) {
            for event in queue.events {
                self.detached_domains.insert(event.event.seq, domain);
                events.push(Self::project_owned(self.now_us, queue.elapsed_us, event));
            }
        }
        events.into_iter()
    }
    pub(crate) fn replace(&mut self, events: Vec<ScheduledGameEvent>) {
        self.next_head.set(None);
        self.domains.clear();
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
        for queue in self.domains.values_mut() {
            let elapsed = queue.elapsed_us;
            queue.events.retain(|timed| {
                if now == elapsed && timed.event.time_us >= now {
                    keep(&timed.event)
                } else {
                    keep(&Self::project_owned(now, elapsed, timed.clone()))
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
    use ntesim_core::kernel::timing::{PauseOwner, RuntimeModeClock};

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
        queue.allow_active_stop(hotori_ctx);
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
        // Adler's Action-clock event remains frozen on its Action domain and is not popped during Hotori's stop;
        // Hotori's mode deadline advances during active stop.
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
