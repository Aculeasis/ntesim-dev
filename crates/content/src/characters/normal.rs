//! Read-only ordinary-chain selection, shared with the owner's cast path.
use super::RuntimeState;
pub(crate) const RESET_GAP_US: u64 = 2_000_000;

/// A queued deadline may be in the future. The exact two-second gap continues;
/// only a strictly longer idle resets the owner's stored ordinary stage.
pub(crate) fn after_gap(stage: usize, started: Option<u64>, now: u64) -> usize {
    if started.is_some_and(|started| now.saturating_sub(started) > RESET_GAP_US) {
        0
    } else {
        stage
    }
}

/// These owners continue only at the exact native queued-input boundary.
pub(crate) fn at_boundary(stage: usize, started: Option<u64>, now: u64) -> usize {
    if continues_at(started, now) { stage } else { 0 }
}

pub(crate) fn queued_stage(
    stage: usize,
    recovery: Option<u64>,
    gate: Option<u64>,
    now: u64,
) -> usize {
    if recovery
        .is_some_and(|end| now == end || (now < end && gate.is_some_and(|start| start <= now)))
    {
        stage
    } else {
        0
    }
}

/// A guard can read the queued section without selecting another Normal.
/// Only wake it for a boundary that actually changes the visible stage.
pub(crate) fn queued_recheck(
    stage: usize,
    recovery: Option<u64>,
    window: std::ops::Range<u64>,
    now: u64,
) -> Option<u64> {
    let end = recovery?;
    let at = |time| {
        queued_stage(
            stage,
            recovery,
            (time < window.end).then_some(window.start),
            time,
        )
    };
    let current = at(now);
    [window.start, window.end, end]
        .into_iter()
        .filter(|&time| time > now && time <= end && at(time) != current)
        .min()
}

pub(crate) fn continues_at(started: Option<u64>, now: u64) -> bool {
    started == Some(now)
}

/// Read the outgoing montage before the incoming cast cancels it.
/// Explicit low-level packet requests keep their ordinary chain selection.
pub(super) fn source_stage(ctx: &crate::runtime_api::CastContext<'_>) -> Option<usize> {
    if ctx.request.uses_source_timing() {
        ctx.actor.character.ordinary_stage(ctx.time_us)
    } else {
        None
    }
}

impl RuntimeState {
    pub(crate) fn next_normal(&self, now: u64, world_us: u64) -> Result<u64, String> {
        let stage = match self {
            Self::Lacrimosa(state) => state.next_normal_stage(now, world_us),
            _ => self
                .ordinary_stage(now)
                .ok_or("No native ordinary chain for this actor.")?,
        };
        Ok(stage as u64 + 1)
    }
}
