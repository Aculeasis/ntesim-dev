//! Exact integration of the strongest overlapping piecewise-linear slowdown.
//! Uses stack-allocated 128-bit rational arithmetic for common schedules with an
//! automatic arbitrary-precision BigRational fallback on integer overflow.
use super::{HitlagWindow, PPM_SCALE, TimingError};
use num_bigint::BigInt;
use num_rational::BigRational;
use num_traits::{ToPrimitive, Zero};
use serde::{Deserialize, Serialize};
use std::cmp::Ordering;

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct HitlagRatePoint {
    pub offset_us: u64,
    pub rate_ppm: u32,
}
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct HitlagCurveWindow {
    pub actor_index: usize,
    pub start_real_us: u64,
    pub duration_real_us: u64,
    /// Linear interpolation; endpoint rates remain constant outside their knots.
    pub points: Vec<HitlagRatePoint>,
}
impl HitlagCurveWindow {
    pub(super) fn end(&self) -> Result<u64, TimingError> {
        self.start_real_us
            .checked_add(self.duration_real_us)
            .ok_or(TimingError::DeadlineOverflow)
    }
    pub(super) fn validate(&self) -> Result<(), TimingError> {
        self.end()?;
        if self.points.first().is_none_or(|p| p.offset_us != 0) {
            return Err(TimingError::InvalidCurve("curve must start at offset zero"));
        }
        if self
            .points
            .windows(2)
            .any(|pair| pair[0].offset_us >= pair[1].offset_us)
        {
            return Err(TimingError::InvalidCurve(
                "curve knot offsets must strictly increase",
            ));
        }
        for point in &self.points {
            if u64::from(point.rate_ppm) > PPM_SCALE {
                return Err(TimingError::InvalidRate(point.rate_ppm));
            }
        }
        Ok(())
    }
    fn line_at(&self, time: u64) -> Line {
        let local = time - self.start_real_us;
        let index = self.points.partition_point(|p| p.offset_us <= local) - 1;
        let current = &self.points[index];
        if let Some(next) = self.points.get(index + 1) {
            let slope = (q(next.rate_ppm.into()) - q(current.rate_ppm.into()))
                / q(next.offset_us - current.offset_us);
            let value = q(current.rate_ppm.into()) + &slope * q(local - current.offset_us);
            Line { value, slope }
        } else {
            Line::constant(current.rate_ppm.into())
        }
    }
}

fn q(value: u64) -> BigRational {
    BigRational::from_integer(BigInt::from(value))
}
struct Line {
    value: BigRational,
    slope: BigRational,
}
impl Line {
    fn constant(value: u64) -> Self {
        Self {
            value: q(value),
            slope: BigRational::zero(),
        }
    }
    fn at(&self, offset: &BigRational) -> BigRational {
        &self.value + &self.slope * offset
    }
}

struct Piece {
    from: BigRational,
    to: BigRational,
    rate: BigRational,
    slope: BigRational,
}
impl Piece {
    fn integral(&self, time: &BigRational) -> BigRational {
        let until = if time < &self.to { time } else { &self.to };
        if until <= &self.from {
            return BigRational::zero();
        }
        let width = until - &self.from;
        (&self.rate * &width + &self.slope * &width * &width / q(2)) / q(PPM_SCALE)
    }
}

fn minimum_pieces(lines: &[Line], length: u64, origin: u64) -> Vec<Piece> {
    let end = q(length);
    let mut cuts = vec![BigRational::zero(), end.clone()];
    // Rates can cross inside a native knot interval. Integrating a minimum of
    // endpoints alone would overestimate progress when two curves cross.
    for (index, left) in lines.iter().enumerate() {
        for right in &lines[..index] {
            let slope = &left.slope - &right.slope;
            if slope.is_zero() {
                continue;
            }
            let crossing = (&right.value - &left.value) / slope;
            if crossing > BigRational::zero() && crossing < end {
                cuts.push(crossing);
            }
        }
    }
    cuts.sort();
    cuts.dedup();
    let mut pieces = Vec::new();
    for pair in cuts.windows(2) {
        let midpoint = (&pair[0] + &pair[1]) / q(2);
        let line = lines
            .iter()
            .min_by_key(|line| line.at(&midpoint))
            .expect("normal clock rate is always present");
        pieces.push(Piece {
            from: q(origin) + &pair[0],
            to: q(origin) + &pair[1],
            rate: line.at(&pair[0]),
            slope: line.slope.clone(),
        });
    }
    pieces
}

fn plan(
    windows: &[HitlagWindow],
    curves: &[HitlagCurveWindow],
    actor: usize,
    start: u64,
    end: u64,
) -> Result<Vec<Piece>, TimingError> {
    if start > end {
        return Err(TimingError::TimeReversal);
    }
    let mut boundaries = vec![start, end];
    let mut constants = Vec::new();
    let mut active_curves = Vec::new();
    for window in windows {
        let window_end = window.end()?;
        if window.actor_index == actor && window.start_real_us < end && window_end > start {
            boundaries.extend([window.start_real_us.max(start), window_end.min(end)]);
            constants.push((window, window_end));
        }
    }
    for curve in curves {
        let curve_end = curve.end()?;
        if curve.actor_index == actor && curve.start_real_us < end && curve_end > start {
            boundaries.extend([curve.start_real_us.max(start), curve_end.min(end)]);
            for point in &curve.points {
                if point.offset_us >= curve.duration_real_us {
                    break;
                }
                let knot = curve.start_real_us + point.offset_us;
                if knot > start && knot < end {
                    boundaries.push(knot);
                }
            }
            active_curves.push((curve, curve_end));
        }
    }
    boundaries.sort_unstable();
    boundaries.dedup();
    let mut pieces = Vec::new();
    for pair in boundaries.windows(2) {
        let mut lines = vec![Line::constant(PPM_SCALE)];
        for &(window, window_end) in &constants {
            if window.start_real_us <= pair[0] && pair[0] < window_end {
                lines.push(Line::constant(window.dilated_rate_ppm.into()));
            }
        }
        for &(curve, curve_end) in &active_curves {
            if curve.start_real_us <= pair[0] && pair[0] < curve_end {
                lines.push(curve.line_at(pair[0]));
            }
        }
        pieces.extend(minimum_pieces(&lines, pair[1] - pair[0], pair[0]));
    }
    Ok(pieces)
}

pub(super) fn elapsed(
    windows: &[HitlagWindow],
    curves: &[HitlagCurveWindow],
    actor: usize,
    start: u64,
    end: u64,
) -> Result<u64, TimingError> {
    if let Some(result) = fast::elapsed(windows, curves, actor, start, end) {
        return result;
    }
    plan(windows, curves, actor, start, end)?
        .iter()
        .map(|piece| piece.integral(&piece.to))
        .sum::<BigRational>()
        .to_integer()
        .to_u64()
        .ok_or(TimingError::DeadlineOverflow)
}

pub(super) fn resolve(
    windows: &[HitlagWindow],
    curves: &[HitlagCurveWindow],
    actor: usize,
    start: u64,
    offset: u64,
) -> Result<u64, TimingError> {
    if offset == 0 {
        return Ok(start);
    }
    if let Some(result) = fast::resolve(windows, curves, actor, start, offset) {
        return result;
    }
    resolve_big(windows, curves, actor, start, offset)
}

fn resolve_big(
    windows: &[HitlagWindow],
    curves: &[HitlagCurveWindow],
    actor: usize,
    start: u64,
    offset: u64,
) -> Result<u64, TimingError> {
    let mut max_end = start;
    for w in windows {
        let end = w.end()?;
        if w.actor_index == actor && w.start_real_us < u64::MAX && end > start {
            max_end = max_end.max(end);
        }
    }
    for c in curves {
        let end = c.end()?;
        if c.actor_index == actor && c.start_real_us < u64::MAX && end > start {
            max_end = max_end.max(end);
        }
    }
    let mut remaining = q(offset);
    for piece in plan(windows, curves, actor, start, max_end)? {
        let available = piece.integral(&piece.to);
        if remaining > available {
            remaining -= available;
            continue;
        }
        if piece.slope.is_zero() {
            let need_width = &remaining * q(PPM_SCALE) / &piece.rate;
            let target = &piece.from + need_width;
            return target
                .ceil()
                .to_integer()
                .to_u64()
                .ok_or(TimingError::DeadlineOverflow);
        }
        let mut lo = piece
            .from
            .to_integer()
            .to_u64()
            .ok_or(TimingError::DeadlineOverflow)?;
        let mut hi = piece
            .to
            .ceil()
            .to_integer()
            .to_u64()
            .ok_or(TimingError::DeadlineOverflow)?;
        // This is inversion of one analytic integral, never an event/readiness poll.
        while lo < hi {
            let mid = lo + (hi - lo) / 2;
            if piece.integral(&q(mid)) >= remaining {
                hi = mid;
            } else {
                lo = mid + 1;
            }
        }
        return Ok(lo);
    }
    let tail_len = u64::MAX - max_end;
    if remaining > q(tail_len) {
        return Err(TimingError::DeadlineOverflow);
    }
    let delta = remaining
        .ceil()
        .to_integer()
        .to_u64()
        .ok_or(TimingError::DeadlineOverflow)?;
    max_end
        .checked_add(delta)
        .ok_or(TimingError::DeadlineOverflow)
}

mod fast {
    use super::{HitlagCurveWindow, HitlagWindow, Ordering, PPM_SCALE, TimingError};

    fn gcd_u128(mut a: u128, mut b: u128) -> u128 {
        if a == 0 {
            return b;
        }
        if b == 0 {
            return a;
        }
        while b != 0 {
            let r = a % b;
            a = b;
            b = r;
        }
        a
    }

    #[derive(Clone, Copy, Debug)]
    struct Rat128 {
        num: i128,
        den: i128,
    }
    impl Rat128 {
        const ZERO: Self = Self { num: 0, den: 1 };
        const fn from_u64(v: u64) -> Self {
            Self {
                num: v as i128,
                den: 1,
            }
        }
        fn new_checked(num: i128, den: i128) -> Option<Self> {
            if den == 0 {
                return None;
            }
            let (num, den) = if den < 0 {
                (num.checked_neg()?, den.checked_neg()?)
            } else {
                (num, den)
            };
            if num == 0 {
                return Some(Self::ZERO);
            }
            let g = gcd_u128(num.unsigned_abs(), den as u128);
            let g_i128 = i128::try_from(g).ok()?;
            Some(Self {
                num: num / g_i128,
                den: den / g_i128,
            })
        }
        fn checked_add(self, rhs: Self) -> Option<Self> {
            if self.num == 0 {
                return Some(rhs);
            }
            if rhs.num == 0 {
                return Some(self);
            }
            if self.den == rhs.den {
                let num = self.num.checked_add(rhs.num)?;
                return Self::new_checked(num, self.den);
            }
            let g = gcd_u128(self.den as u128, rhs.den as u128) as i128;
            let rhs_scale = rhs.den / g;
            let self_scale = self.den / g;
            let num = self
                .num
                .checked_mul(rhs_scale)?
                .checked_add(rhs.num.checked_mul(self_scale)?)?;
            if num == 0 {
                return Some(Self::ZERO);
            }
            let den = self.den.checked_mul(rhs_scale)?;
            let g2 = gcd_u128(num.unsigned_abs(), den as u128) as i128;
            Some(Self {
                num: num / g2,
                den: den / g2,
            })
        }
        fn checked_sub(self, rhs: Self) -> Option<Self> {
            self.checked_add(Self {
                num: rhs.num.checked_neg()?,
                den: rhs.den,
            })
        }
        fn checked_mul(self, rhs: Self) -> Option<Self> {
            if self.num == 0 || rhs.num == 0 {
                return Some(Self::ZERO);
            }
            let g1 = gcd_u128(self.num.unsigned_abs(), rhs.den as u128) as i128;
            let g2 = gcd_u128(rhs.num.unsigned_abs(), self.den as u128) as i128;
            let num = (self.num / g1).checked_mul(rhs.num / g2)?;
            let den = (self.den / g2).checked_mul(rhs.den / g1)?;
            Some(Self { num, den })
        }
        fn checked_div(self, rhs: Self) -> Option<Self> {
            if rhs.num == 0 {
                return None;
            }
            let (inv_num, inv_den) = if rhs.num < 0 {
                (rhs.den.checked_neg()?, rhs.num.checked_neg()?)
            } else {
                (rhs.den, rhs.num)
            };
            self.checked_mul(Self {
                num: inv_num,
                den: inv_den,
            })
        }
        fn checked_cmp(self, rhs: Self) -> Option<Ordering> {
            if self.num < 0 && rhs.num >= 0 {
                return Some(Ordering::Less);
            }
            if self.num >= 0 && rhs.num < 0 {
                return Some(Ordering::Greater);
            }
            if self.den == rhs.den {
                return Some(self.num.cmp(&rhs.num));
            }
            let g = gcd_u128(self.den as u128, rhs.den as u128) as i128;
            let lhs_scaled = self.num.checked_mul(rhs.den / g)?;
            let rhs_scaled = rhs.num.checked_mul(self.den / g)?;
            Some(lhs_scaled.cmp(&rhs_scaled))
        }
        fn floor_u64(self) -> Option<u64> {
            if self.num < 0 {
                return None;
            }
            u64::try_from((self.num as u128) / (self.den as u128)).ok()
        }
        fn ceil_u64(self) -> Option<u64> {
            if self.num < 0 {
                return None;
            }
            u64::try_from((self.num as u128).div_ceil(self.den as u128)).ok()
        }
    }

    #[derive(Clone, Copy)]
    struct Line128 {
        value: Rat128,
        slope: Rat128,
    }
    impl Line128 {
        const fn constant(value: u64) -> Self {
            Self {
                value: Rat128::from_u64(value),
                slope: Rat128::ZERO,
            }
        }
        fn at(self, offset: Rat128) -> Option<Rat128> {
            self.value.checked_add(self.slope.checked_mul(offset)?)
        }
    }

    #[derive(Clone, Copy)]
    struct Piece128 {
        from_rel: Rat128,
        to_rel: Rat128,
        rate: Rat128,
        slope: Rat128,
    }
    impl Piece128 {
        fn integral_rel(self, time_rel: Rat128) -> Option<Rat128> {
            let until = match time_rel.checked_cmp(self.to_rel)? {
                Ordering::Less => time_rel,
                _ => self.to_rel,
            };
            if until.checked_cmp(self.from_rel)? != Ordering::Greater {
                return Some(Rat128::ZERO);
            }
            let width = until.checked_sub(self.from_rel)?;
            let half_delta = self
                .slope
                .checked_mul(width)?
                .checked_div(Rat128::from_u64(2))?;
            let avg_rate = self.rate.checked_add(half_delta)?;
            avg_rate
                .checked_mul(width)?
                .checked_div(Rat128::from_u64(PPM_SCALE))
        }
    }

    fn curve_line_at(curve: &HitlagCurveWindow, time: u64) -> Option<Line128> {
        let local = time - curve.start_real_us;
        let index = curve.points.partition_point(|p| p.offset_us <= local) - 1;
        let current = &curve.points[index];
        if let Some(next) = curve.points.get(index + 1) {
            let slope = Rat128::new_checked(
                i128::from(next.rate_ppm) - i128::from(current.rate_ppm),
                i128::from(next.offset_us - current.offset_us),
            )?;
            let value = Rat128::from_u64(u64::from(current.rate_ppm))
                .checked_add(slope.checked_mul(Rat128::from_u64(local - current.offset_us))?)?;
            Some(Line128 { value, slope })
        } else {
            Some(Line128::constant(u64::from(current.rate_ppm)))
        }
    }

    fn sort_dedup_rat(slice: &mut [Rat128]) -> Option<usize> {
        let mut i = 1;
        while i < slice.len() {
            let key = slice[i];
            let mut j = i;
            while j > 0 && slice[j - 1].checked_cmp(key)? == Ordering::Greater {
                slice[j] = slice[j - 1];
                j -= 1;
            }
            slice[j] = key;
            i += 1;
        }
        let mut write = 0usize;
        for read in 0..slice.len() {
            if write == 0 || slice[read].checked_cmp(slice[write - 1])? != Ordering::Equal {
                slice[write] = slice[read];
                write += 1;
            }
        }
        Some(write)
    }

    fn for_each_crossing(
        lines: &[Line128],
        end: Rat128,
        mut emit: impl FnMut(Rat128),
    ) -> Option<()> {
        for (index, left) in lines.iter().enumerate() {
            for right in &lines[..index] {
                let slope = left.slope.checked_sub(right.slope)?;
                if slope.num == 0 {
                    continue;
                }
                let crossing = right.value.checked_sub(left.value)?.checked_div(slope)?;
                if crossing.checked_cmp(Rat128::ZERO)? == Ordering::Greater
                    && crossing.checked_cmp(end)? == Ordering::Less
                {
                    emit(crossing);
                }
            }
        }
        Some(())
    }

    enum Action {
        Continue,
        Stop,
    }

    fn stream_minimum_pieces(
        lines: &[Line128],
        length: u64,
        origin_rel: u64,
        mut visitor: impl FnMut(Piece128) -> Option<Action>,
    ) -> Option<Action> {
        let end = Rat128::from_u64(length);
        let max_cuts = 2 + lines.len() * lines.len().saturating_sub(1) / 2;
        let mut cut_stack = [Rat128::ZERO; 64];
        let mut cut_heap = Vec::new();
        let cuts_len = if max_cuts <= cut_stack.len() {
            cut_stack[0] = Rat128::ZERO;
            cut_stack[1] = end;
            let mut n = 2usize;
            for_each_crossing(lines, end, |crossing| {
                cut_stack[n] = crossing;
                n += 1;
            })?;
            sort_dedup_rat(&mut cut_stack[..n])?
        } else {
            cut_heap.reserve(max_cuts);
            cut_heap.push(Rat128::ZERO);
            cut_heap.push(end);
            for_each_crossing(lines, end, |crossing| {
                cut_heap.push(crossing);
            })?;
            sort_dedup_rat(&mut cut_heap)?
        };
        let cuts = if cut_heap.is_empty() {
            &cut_stack[..cuts_len]
        } else {
            &cut_heap[..cuts_len]
        };
        let half = Rat128::from_u64(2);
        let origin_rat = Rat128::from_u64(origin_rel);
        for pair in cuts.windows(2) {
            let midpoint = pair[0].checked_add(pair[1])?.checked_div(half)?;
            let mut best = lines[0];
            let mut best_val = best.at(midpoint)?;
            for &line in &lines[1..] {
                let val = line.at(midpoint)?;
                if val.checked_cmp(best_val)? == Ordering::Less {
                    best = line;
                    best_val = val;
                }
            }
            let piece = Piece128 {
                from_rel: origin_rat.checked_add(pair[0])?,
                to_rel: origin_rat.checked_add(pair[1])?,
                rate: best.at(pair[0])?,
                slope: best.slope,
            };
            if matches!(visitor(piece)?, Action::Stop) {
                return Some(Action::Stop);
            }
        }
        Some(Action::Continue)
    }

    fn stream_plan(
        windows: &[HitlagWindow],
        curves: &[HitlagCurveWindow],
        actor: usize,
        start: u64,
        end: u64,
        mut visitor: impl FnMut(Piece128) -> Option<Action>,
    ) -> Option<Result<(), TimingError>> {
        if start > end {
            return Some(Err(TimingError::TimeReversal));
        }
        let mut boundaries = Vec::with_capacity(2 + windows.len() * 2 + curves.len() * 8);
        boundaries.push(start);
        boundaries.push(end);
        let mut constants = Vec::new();
        let mut active_curves = Vec::new();
        for w in windows {
            let w_end = match w.end() {
                Ok(v) => v,
                Err(e) => return Some(Err(e)),
            };
            if w.actor_index == actor && w.start_real_us < end && w_end > start {
                boundaries.push(w.start_real_us.max(start));
                boundaries.push(w_end.min(end));
                constants.push((w, w_end));
            }
        }
        for curve in curves {
            let c_end = match curve.end() {
                Ok(v) => v,
                Err(e) => return Some(Err(e)),
            };
            if curve.actor_index == actor && curve.start_real_us < end && c_end > start {
                boundaries.push(curve.start_real_us.max(start));
                boundaries.push(c_end.min(end));
                for point in &curve.points {
                    if point.offset_us >= curve.duration_real_us {
                        break;
                    }
                    let knot = curve.start_real_us + point.offset_us;
                    if knot > start && knot < end {
                        boundaries.push(knot);
                    }
                }
                active_curves.push((curve, c_end));
            }
        }
        boundaries.sort_unstable();
        boundaries.dedup();
        let mut line_stack = [Line128::constant(PPM_SCALE); 16];
        let mut line_heap = Vec::new();
        for pair in boundaries.windows(2) {
            line_heap.clear();
            let mut n = 1usize;
            line_stack[0] = Line128::constant(PPM_SCALE);
            for &(w, w_end) in &constants {
                if w.start_real_us <= pair[0] && pair[0] < w_end {
                    let line = Line128::constant(u64::from(w.dilated_rate_ppm));
                    if n < line_stack.len() && line_heap.is_empty() {
                        line_stack[n] = line;
                        n += 1;
                    } else {
                        if line_heap.is_empty() {
                            line_heap.extend_from_slice(&line_stack[..n]);
                        }
                        line_heap.push(line);
                    }
                }
            }
            for &(curve, c_end) in &active_curves {
                if curve.start_real_us <= pair[0] && pair[0] < c_end {
                    let line = curve_line_at(curve, pair[0])?;
                    if n < line_stack.len() && line_heap.is_empty() {
                        line_stack[n] = line;
                        n += 1;
                    } else {
                        if line_heap.is_empty() {
                            line_heap.extend_from_slice(&line_stack[..n]);
                        }
                        line_heap.push(line);
                    }
                }
            }
            let lines = if line_heap.is_empty() {
                &line_stack[..n]
            } else {
                &line_heap[..]
            };
            if matches!(
                stream_minimum_pieces(lines, pair[1] - pair[0], pair[0] - start, &mut visitor)?,
                Action::Stop
            ) {
                return Some(Ok(()));
            }
        }
        Some(Ok(()))
    }

    pub(super) fn elapsed(
        windows: &[HitlagWindow],
        curves: &[HitlagCurveWindow],
        actor: usize,
        start: u64,
        end: u64,
    ) -> Option<Result<u64, TimingError>> {
        let mut total = Rat128::ZERO;
        let mut overflow = false;
        match stream_plan(windows, curves, actor, start, end, |piece| {
            let Some(inc) = piece.integral_rel(piece.to_rel) else {
                overflow = true;
                return Some(Action::Stop);
            };
            let Some(next) = total.checked_add(inc) else {
                overflow = true;
                return Some(Action::Stop);
            };
            total = next;
            Some(Action::Continue)
        })? {
            Ok(()) => {}
            Err(e) => return Some(Err(e)),
        }
        if overflow {
            return None;
        }
        Some(total.floor_u64().ok_or(TimingError::DeadlineOverflow))
    }

    pub(super) fn resolve(
        windows: &[HitlagWindow],
        curves: &[HitlagCurveWindow],
        actor: usize,
        start: u64,
        offset: u64,
    ) -> Option<Result<u64, TimingError>> {
        let mut max_end = start;
        for w in windows {
            let end = match w.end() {
                Ok(v) => v,
                Err(e) => return Some(Err(e)),
            };
            if w.actor_index == actor && w.start_real_us < u64::MAX && end > start {
                max_end = max_end.max(end);
            }
        }
        for c in curves {
            let end = match c.end() {
                Ok(v) => v,
                Err(e) => return Some(Err(e)),
            };
            if c.actor_index == actor && c.start_real_us < u64::MAX && end > start {
                max_end = max_end.max(end);
            }
        }
        let mut remaining = Rat128::from_u64(offset);
        let mut solved: Option<Result<u64, TimingError>> = None;
        let mut overflow = false;
        match stream_plan(windows, curves, actor, start, max_end, |piece| {
            let Some(available) = piece.integral_rel(piece.to_rel) else {
                overflow = true;
                return Some(Action::Stop);
            };
            let Some(cmp) = remaining.checked_cmp(available) else {
                overflow = true;
                return Some(Action::Stop);
            };
            if cmp == Ordering::Greater {
                let Some(next) = remaining.checked_sub(available) else {
                    overflow = true;
                    return Some(Action::Stop);
                };
                remaining = next;
                return Some(Action::Continue);
            }
            if piece.slope.num == 0 {
                let Some(need_width) = remaining
                    .checked_mul(Rat128::from_u64(PPM_SCALE))
                    .and_then(|v| v.checked_div(piece.rate))
                else {
                    overflow = true;
                    return Some(Action::Stop);
                };
                let Some(target_rel) = piece.from_rel.checked_add(need_width) else {
                    overflow = true;
                    return Some(Action::Stop);
                };
                solved = Some(
                    target_rel
                        .ceil_u64()
                        .and_then(|d| start.checked_add(d))
                        .ok_or(TimingError::DeadlineOverflow),
                );
                return Some(Action::Stop);
            }
            let Some(mut lo_rel) = piece.from_rel.floor_u64() else {
                overflow = true;
                return Some(Action::Stop);
            };
            let Some(mut hi_rel) = piece.to_rel.ceil_u64() else {
                overflow = true;
                return Some(Action::Stop);
            };
            while lo_rel < hi_rel {
                let mid_rel = lo_rel + (hi_rel - lo_rel) / 2;
                let Some(integral) = piece.integral_rel(Rat128::from_u64(mid_rel)) else {
                    overflow = true;
                    return Some(Action::Stop);
                };
                let Some(c) = integral.checked_cmp(remaining) else {
                    overflow = true;
                    return Some(Action::Stop);
                };
                if c != Ordering::Less {
                    hi_rel = mid_rel;
                } else {
                    lo_rel = mid_rel + 1;
                }
            }
            solved = Some(
                start
                    .checked_add(lo_rel)
                    .ok_or(TimingError::DeadlineOverflow),
            );
            Some(Action::Stop)
        })? {
            Ok(()) => {}
            Err(e) => return Some(Err(e)),
        }
        if overflow {
            return None;
        }
        if let Some(res) = solved {
            return Some(res);
        }
        let tail_len = u64::MAX - max_end;
        let cmp = remaining.checked_cmp(Rat128::from_u64(tail_len))?;
        if cmp == Ordering::Greater {
            return Some(Err(TimingError::DeadlineOverflow));
        }
        let delta = match remaining.ceil_u64() {
            Some(d) => d,
            None => return Some(Err(TimingError::DeadlineOverflow)),
        };
        Some(
            max_end
                .checked_add(delta)
                .ok_or(TimingError::DeadlineOverflow),
        )
    }
}
