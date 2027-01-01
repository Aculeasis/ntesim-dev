//! Companion Temperance streams share the primary scheduler only while all
//! Break transitions and gauge-loss callbacks agree. Deadlines use World time.
use super::{DURATION_US, GameScenarioRequest, OUTCOMES, RNG_SELECTOR, SOURCE};
use crate::simulation::ExactFraction;

#[derive(Clone, Debug)]
pub(crate) struct Group {
    lanes: Vec<Lane>,
    targets: Vec<Option<Target>>,
    attack_expiries: Vec<u64>,
    gauge_step: u64,
}

#[derive(Clone, Debug)]
struct Lane {
    stream: crate::rng::Stream,
    attack_expiries: Vec<u64>,
    first_split: u64,
}

#[derive(Clone, Debug)]
struct Target {
    resistance_until: u64,
    break_until: u64,
    resistance: Vec<u64>,
    bars: Vec<Bar>,
}

#[derive(Clone, Debug, Default)]
struct Bar {
    break_until: u64,
    // None follows the primary. A shared depletion therefore also shares
    // recovery, even if the remaining gauges differed on the previous hit.
    gauge: Option<ExactFraction>,
}

impl Group {
    pub(crate) fn start(
        request: &GameScenarioRequest,
        companions: &[u64],
    ) -> Result<Option<Box<Self>>, String> {
        // Keep attack changes observational and exclude kits that can count
        // the independently refreshed debuffs (Linko and Sakiri R6).
        if !request
            .actors
            .iter()
            .any(|actor| actor.character_id == SOURCE)
            || !request.incoming_damage_events.is_empty()
            || !request.dummy_combat_events.is_empty()
            || !request.hp_cost_events.is_empty()
            || !request
                .actors
                .iter()
                .all(|actor| match actor.character_id.as_str() {
                    SOURCE | "character:1036" | "character:1023" | "character:1054"
                    | "character:1004" => true,
                    "character:1003" => !actor.awakening.has_resonance_6(),
                    _ => false,
                })
        {
            return Ok(None);
        }
        let mut lanes = Vec::with_capacity(companions.len());
        for &seed in companions {
            lanes.push(Lane {
                stream: crate::rng::Stream::new(seed, RNG_SELECTOR)?,
                attack_expiries: Vec::new(),
                first_split: 0,
            });
        }
        Ok(Some(Box::new(Self {
            lanes,
            targets: vec![None; request.targets.len()],
            attack_expiries: Vec::new(),
            gauge_step: 0,
        })))
    }

    pub(crate) fn draw(&mut self, target: usize, now_us: u64, outcome: u64) {
        // The primary buff application has already checked this deadline.
        let until = now_us + DURATION_US;
        let target = self.targets[target].get_or_insert_with(|| Target {
            resistance_until: 0,
            break_until: 0,
            resistance: vec![0; self.lanes.len()],
            bars: vec![Bar::default(); self.lanes.len()],
        });
        match outcome {
            0 => self.attack_expiries.push(until),
            1 => target.resistance_until = until,
            2 => target.break_until = until,
            _ => unreachable!("checked Temperance draw"),
        }
        for (index, lane) in self.lanes.iter_mut().enumerate() {
            if lane.first_split != 0 {
                continue;
            }
            match lane.stream.uniform_value(OUTCOMES.len() as u64) {
                Ok(0) => lane.attack_expiries.push(until),
                Ok(1) => target.resistance[index] = until,
                Ok(2) => target.bars[index].break_until = until,
                _ => lane.first_split = u64::MAX,
            }
        }
    }

    pub(crate) fn resistance(&self, target: usize, now_us: u64) -> Option<(bool, &[u64])> {
        let target = self.targets.get(target)?.as_ref()?;
        let active = target.resistance_until > now_us;
        target
            .resistance
            .iter()
            .any(|&until| (until > now_us) != active)
            .then_some((active, &target.resistance))
    }

    /// Keep a private gauge only while it differs. A changed reduction
    /// predicate affects Dustbin, and a changed depletion starts a distinct
    /// Broken generation. Either must replay on its own scheduler.
    pub(crate) fn update_gauges(
        &mut self,
        target: usize,
        now_us: u64,
        before: ExactFraction,
        after: ExactFraction,
        mut change: impl FnMut(ExactFraction, bool) -> Option<ExactFraction>,
    ) {
        let Some(target) = &mut self.targets[target] else {
            return;
        };
        self.gauge_step += 1;
        let active = target.break_until > now_us;
        for (lane, bar) in self.lanes.iter_mut().zip(&mut target.bars) {
            let differs = (bar.break_until > now_us) != active;
            if lane.first_split != 0 || (!differs && bar.gauge.is_none()) {
                continue;
            }
            let previous = bar.gauge.unwrap_or(before);
            if let Some(next) = change(previous, differs)
                && (previous != next) == (before != after)
                && next.is_zero() == after.is_zero()
            {
                bar.gauge = (next != after).then_some(next);
            } else {
                lane.first_split = self.gauge_step;
            }
        }
    }

    // A queued expiry can expose an input window which has no wake-up
    // of its own. Check inclusive World deadlines, including the primary.
    pub(crate) fn can_wake(&self, from: u64, through: u64) -> bool {
        let overlaps = |deadlines: &[u64]| {
            deadlines
                .get(deadlines.partition_point(|&time| time < from))
                .is_some_and(|&time| time <= through)
        };
        overlaps(&self.attack_expiries)
            || self
                .lanes
                .iter()
                .any(|lane| overlaps(&lane.attack_expiries))
    }

    pub(crate) fn break_choices(&self, index: usize) -> u64 {
        self.lanes[index].first_split
    }

    pub(crate) fn finish(&self, index: usize, now_us: u64, events: usize) -> Option<usize> {
        let lane = &self.lanes[index];
        if lane.first_split != 0 {
            return None;
        }
        // Each attack draw schedules one observation-only expiry, even for
        // refreshes. Only deadlines reached before combat stops are processed.
        let settled = |times: &[u64]| times.partition_point(|&until| until <= now_us);
        events
            .checked_sub(settled(&self.attack_expiries))?
            .checked_add(settled(&lane.attack_expiries))
    }
}
