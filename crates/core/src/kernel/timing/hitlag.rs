//! Checked actor-clock projection. Overlaps use the strongest slowdown, so
//! insertion order never changes time. Fractional PPM is retained across segments.
use super::*;

#[derive(Clone, Debug, PartialEq, Eq, Deserialize, Serialize)]
pub struct HitlagWindow {
    pub actor_index: usize,
    pub start_real_us: u64,
    pub duration_real_us: u64,
    /// 0 = full freeze, 1_000_000 = normal. Speedup is not hitlag.
    pub dilated_rate_ppm: u32,
}
impl HitlagWindow {
    pub(super) fn end(&self) -> Result<u64, TimingError> {
        if u64::from(self.dilated_rate_ppm) > PPM_SCALE {
            return Err(TimingError::InvalidRate(self.dilated_rate_ppm));
        }
        self.start_real_us
            .checked_add(self.duration_real_us)
            .ok_or(TimingError::DeadlineOverflow)
    }
}

#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize)]
pub struct HitlagTracker {
    windows: Vec<HitlagWindow>,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    curve_windows: Vec<HitlagCurveWindow>,
}
impl HitlagTracker {
    pub fn windows(&self) -> &[HitlagWindow] {
        &self.windows
    }

    pub fn curve_windows(&self) -> &[HitlagCurveWindow] {
        &self.curve_windows
    }

    pub fn retain_after(&mut self, cutoff_us: u64) {
        self.windows
            .retain(|window| window.end().is_ok_and(|end| end > cutoff_us));
        self.curve_windows
            .retain(|window| window.end().is_ok_and(|end| end > cutoff_us));
    }

    pub fn retain_windows(&mut self, keep: impl FnMut(&HitlagWindow) -> bool) {
        self.windows.retain(keep);
    }

    pub fn add_curve_window(&mut self, window: HitlagCurveWindow) -> Result<(), TimingError> {
        window.validate()?;
        self.curve_windows.push(window);
        Ok(())
    }

    pub fn add_window(&mut self, window: HitlagWindow) -> Result<(), TimingError> {
        window.end()?;
        self.windows.push(window);
        Ok(())
    }
    /// Compose a global action freeze with local montage slowdown. Adjacent
    /// segments coalesce so intervening packets do not grow a timer-only series.
    pub fn add_freeze(
        &mut self,
        actor_index: usize,
        start_real_us: u64,
        duration_real_us: u64,
    ) -> Result<(), TimingError> {
        if duration_real_us == 0 {
            return Ok(());
        }
        start_real_us
            .checked_add(duration_real_us)
            .ok_or(TimingError::DeadlineOverflow)?;
        if let Some(previous) = self.windows.last_mut()
            && previous.actor_index == actor_index
            && previous.dilated_rate_ppm == 0
            && previous.end()? == start_real_us
        {
            previous.duration_real_us = previous
                .duration_real_us
                .checked_add(duration_real_us)
                .ok_or(TimingError::DeadlineOverflow)?;
            return Ok(());
        }
        self.add_window(HitlagWindow {
            actor_index,
            start_real_us,
            duration_real_us,
            dilated_rate_ppm: 0,
        })
    }
    pub fn elapsed_actor_time_us(
        &self,
        actor_index: usize,
        start_real_us: u64,
        end_real_us: u64,
    ) -> Result<u64, TimingError> {
        if start_real_us > end_real_us {
            return Err(TimingError::TimeReversal);
        }
        let mut has_active_curve = false;
        for curve in &self.curve_windows {
            let end = curve.end()?;
            if curve.actor_index == actor_index
                && curve.start_real_us < end_real_us
                && end > start_real_us
            {
                has_active_curve = true;
            }
        }
        if has_active_curve {
            return super::hitlag_curve::elapsed(
                &self.windows,
                &self.curve_windows,
                actor_index,
                start_real_us,
                end_real_us,
            );
        }
        let mut active = None;
        for w in &self.windows {
            let end = w.end()?;
            if w.actor_index == actor_index && w.start_real_us < end_real_us && end > start_real_us
            {
                let item = (
                    w.start_real_us.max(start_real_us),
                    end.min(end_real_us),
                    w.dilated_rate_ppm,
                );
                active.get_or_insert_with(ActiveWindows::default).push(item);
            }
        }
        let active = active.as_ref().map_or(&[][..], ActiveWindows::as_slice);
        match active.len() {
            0 => return Ok(end_real_us - start_real_us),
            1 => {
                let (ws, we, rate) = active[0];
                let dilated = we - ws;
                let normal = (end_real_us - start_real_us) - dilated;
                let weighted = u128::from(normal) * u128::from(PPM_SCALE)
                    + u128::from(dilated) * u128::from(rate);
                return Ok((weighted / u128::from(PPM_SCALE)) as u64);
            }
            _ => {}
        }
        Ok(elapsed_piecewise(start_real_us, end_real_us, active))
    }
    /// Earliest representable real deadline reaching the integer actor offset.
    /// Exact analytical piecewise inversion matching observation truncation semantics.
    pub fn resolve_real_deadline(
        &self,
        actor_index: usize,
        start_real_us: u64,
        target_offset_us: u64,
    ) -> Result<u64, TimingError> {
        if target_offset_us == 0 {
            return Ok(start_real_us);
        }
        let mut has_active_curve = false;
        for curve in &self.curve_windows {
            let end = curve.end()?;
            if curve.actor_index == actor_index
                && curve.start_real_us < u64::MAX
                && end > start_real_us
            {
                has_active_curve = true;
            }
        }
        if has_active_curve {
            return super::hitlag_curve::resolve(
                &self.windows,
                &self.curve_windows,
                actor_index,
                start_real_us,
                target_offset_us,
            );
        }
        let mut active = None;
        for w in &self.windows {
            let end = w.end()?;
            if w.actor_index == actor_index
                && w.start_real_us < u64::MAX
                && end > start_real_us
                && w.duration_real_us > 0
            {
                let item = (w.start_real_us.max(start_real_us), end, w.dilated_rate_ppm);
                active.get_or_insert_with(ActiveWindows::default).push(item);
            }
        }
        let active = active.as_ref().map_or(&[][..], ActiveWindows::as_slice);
        if active.is_empty() {
            return start_real_us
                .checked_add(target_offset_us)
                .ok_or(TimingError::DeadlineOverflow);
        }
        if let &[(start, end, rate)] = active {
            // A single pause needs no sorted boundary list. Keep the fractional
            // progress until the final ceiling, including the zero-rate case.
            let before = start - start_real_us;
            if target_offset_us <= before {
                return Ok(start_real_us + target_offset_us);
            }
            let need = u128::from(target_offset_us - before) * u128::from(PPM_SCALE);
            let progress = u128::from(end - start) * u128::from(rate);
            if need <= progress {
                return Ok(start + need.div_ceil(u128::from(rate)) as u64);
            }
            return end
                .checked_add((need - progress).div_ceil(u128::from(PPM_SCALE)) as u64)
                .ok_or(TimingError::DeadlineOverflow);
        }
        resolve_piecewise(start_real_us, target_offset_us, active)
    }
}

/// Keep the usual small overlap set on the stack for both clock projections.
#[derive(Default)]
struct ActiveWindows {
    inline: [(u64, u64, u32); 32],
    len: usize,
    spill: Vec<(u64, u64, u32)>,
}

impl ActiveWindows {
    fn push(&mut self, window: (u64, u64, u32)) {
        if self.len < self.inline.len() {
            self.inline[self.len] = window;
            self.len += 1;
        } else {
            if self.spill.is_empty() {
                self.spill.extend_from_slice(&self.inline);
            }
            self.spill.push(window);
        }
    }

    fn as_slice(&self) -> &[(u64, u64, u32)] {
        if self.spill.is_empty() {
            &self.inline[..self.len]
        } else {
            &self.spill
        }
    }
}

fn collect_sorted_boundaries(
    start_real_us: u64,
    end_limit: Option<u64>,
    active: &[(u64, u64, u32)],
    stack: &mut [u64; 66],
    heap: &mut Vec<u64>,
) -> usize {
    if active.len() <= 32 {
        let mut len = 0usize;
        stack[len] = start_real_us;
        len += 1;
        if let Some(end_real_us) = end_limit {
            stack[len] = end_real_us;
            len += 1;
        }
        for &(ws, we, _) in active {
            stack[len] = ws;
            stack[len + 1] = we;
            len += 2;
        }
        let slice = &mut stack[..len];
        slice.sort_unstable();
        let mut write = 0usize;
        for read in 0..len {
            if write == 0 || slice[read] != slice[write - 1] {
                slice[write] = slice[read];
                write += 1;
            }
        }
        write
    } else {
        heap.clear();
        heap.reserve(2 + active.len() * 2);
        heap.push(start_real_us);
        if let Some(end_real_us) = end_limit {
            heap.push(end_real_us);
        }
        for &(ws, we, _) in active {
            heap.push(ws);
            heap.push(we);
        }
        heap.sort_unstable();
        heap.dedup();
        heap.len()
    }
}

fn elapsed_piecewise(start_real_us: u64, end_real_us: u64, active: &[(u64, u64, u32)]) -> u64 {
    let mut stack = [0u64; 66];
    let mut heap = Vec::new();
    let len = collect_sorted_boundaries(
        start_real_us,
        Some(end_real_us),
        active,
        &mut stack,
        &mut heap,
    );
    let boundaries = if heap.is_empty() {
        &stack[..len]
    } else {
        &heap[..]
    };
    let mut weighted = 0u128;
    for pair in boundaries.windows(2) {
        let rate = active
            .iter()
            .filter(|&&(ws, we, _)| ws <= pair[0] && pair[0] < we)
            .map(|&(_, _, r)| u64::from(r))
            .min()
            .unwrap_or(PPM_SCALE);
        weighted += u128::from(pair[1] - pair[0]) * u128::from(rate);
    }
    // All rates <= PPM_SCALE, so elapsed cannot exceed the supplied u64 span.
    (weighted / u128::from(PPM_SCALE)) as u64
}

fn resolve_piecewise(
    start_real_us: u64,
    target_offset_us: u64,
    active: &[(u64, u64, u32)],
) -> Result<u64, TimingError> {
    let mut stack = [0u64; 66];
    let mut heap = Vec::new();
    let len = collect_sorted_boundaries(start_real_us, None, active, &mut stack, &mut heap);
    let boundaries = if heap.is_empty() {
        &stack[..len]
    } else {
        &heap[..]
    };
    let target_weighted = u128::from(target_offset_us) * u128::from(PPM_SCALE);
    let mut weighted = 0u128;
    for pair in boundaries.windows(2) {
        let seg_start = pair[0];
        let seg_end = pair[1];
        let rate = active
            .iter()
            .filter(|&&(ws, we, _)| ws <= seg_start && seg_start < we)
            .map(|&(_, _, r)| u64::from(r))
            .min()
            .unwrap_or(PPM_SCALE);
        let seg_weighted = u128::from(seg_end - seg_start) * u128::from(rate);
        if weighted + seg_weighted >= target_weighted {
            // rate == 0 gives seg_weighted == 0 and cannot reach target_weighted > weighted.
            let need = target_weighted - weighted;
            let delta = need.div_ceil(u128::from(rate));
            return Ok(seg_start + delta as u64);
        }
        weighted += seg_weighted;
    }
    let max_end = *boundaries.last().unwrap_or(&start_real_us);
    let need = target_weighted - weighted;
    let delta = need.div_ceil(u128::from(PPM_SCALE));
    if delta > u128::from(u64::MAX - max_end) {
        return Err(TimingError::DeadlineOverflow);
    }
    Ok(max_end + delta as u64)
}
