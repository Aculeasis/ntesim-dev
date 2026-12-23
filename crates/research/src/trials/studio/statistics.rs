//! Empirical presentation statistics; exact combat totals remain in raw reports.
use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, Deserialize, PartialEq, Serialize)]
pub struct Statistics {
    pub count: usize,
    pub min: f64,
    pub max: f64,
    pub mean: f64,
    pub std: f64,
    pub p25: f64,
    pub p50: f64,
    pub p75: f64,
}

#[derive(Default)]
pub(super) struct CompensatedSum {
    sum: f64,
    correction: f64,
}

impl CompensatedSum {
    pub(super) fn add(&mut self, value: f64) {
        let adjusted = value - self.correction;
        let next = self.sum + adjusted;
        self.correction = (next - self.sum) - adjusted;
        self.sum = next;
    }

    pub(super) fn total(&self) -> f64 {
        self.sum
    }
}

impl Statistics {
    pub(super) fn constant(count: usize, first: f64) -> Self {
        Self {
            count,
            min: first,
            max: first,
            mean: first,
            std: 0.,
            p25: first,
            p50: first,
            p75: first,
        }
    }
}

pub(super) fn summarize(values: &mut [f64]) -> Statistics {
    let count = values.len();
    let first = values[0];
    let first_bits = first.to_bits();
    if values.iter().all(|v| v.to_bits() == first_bits) {
        return Statistics::constant(count, first);
    }
    values.sort_unstable_by(f64::total_cmp);
    let mean = if values[0] == values[count - 1] {
        values[0]
    } else {
        let mut total = CompensatedSum::default();
        for &value in values.iter() {
            total.add(value);
        }
        total.total() / count as f64
    };
    let percentile = |p: f64| {
        let i = (count - 1) as f64 * p;
        let lower = values[i.floor() as usize];
        lower + (values[i.ceil() as usize] - lower) * i.fract()
    };
    Statistics {
        count,
        min: values[0],
        max: values[count - 1],
        mean,
        std: (values.iter().map(|v| (v - mean).powi(2)).sum::<f64>() / count as f64).sqrt(),
        p25: percentile(0.25),
        p50: percentile(0.5),
        p75: percentile(0.75),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn discrete_population_and_interpolated_quantiles() {
        let s = summarize(&mut [0., 10., 10., 20., 30.]);
        assert_eq!((s.mean, s.p25, s.p50, s.p75), (14., 10., 10., 20.));
        assert!((s.std - 104_f64.sqrt()).abs() < 1e-12);
        let s = summarize(&mut [0.1; 100]);
        assert_eq!((s.mean, s.std, s.min, s.max), (0.1, 0., 0.1, 0.1));
    }
}
