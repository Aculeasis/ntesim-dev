use super::ExactFraction;
use crate::formula::Ratio;
use serde::{Deserialize, Serialize};

/// One slot's settled hits using its own CRIT Rate. Excess values are ratios.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct CritOvercap {
    pub eligible_hits: u64,
    pub over_hits: u64,
    #[serde(deserialize_with = "ntesim_contracts::deserialize_wire_u128")]
    pub over_damage: u128,
    pub min_excess: ExactFraction,
    pub max_excess: ExactFraction,
    pub total_excess: ExactFraction,
}

// A reduced excess a/b comes from a settled rate (a + b)/b. Only the
// observed extrema must fit a single hit. The pooled sum can be wider.
fn is_hit_excess(excess: ExactFraction) -> bool {
    excess.numerator > 0
        && excess.denominator > 0
        && excess
            .numerator
            .checked_add(excess.denominator)
            .is_some_and(|n| n <= u128::from(u64::MAX))
}

impl CritOvercap {
    /// Count a settled hit known to use the actor's own CRIT Rate.
    pub fn record(&mut self, rate: Ratio, damage: u64) -> Result<(), String> {
        if rate.numerator <= rate.denominator {
            self.eligible_hits = self
                .eligible_hits
                .checked_add(1)
                .ok_or("CRIT hit count overflow")?;
            return Ok(());
        }
        let excess = ExactFraction::new(
            (rate.numerator - rate.denominator).into(),
            rate.denominator.into(),
        )?;
        self.merge(&Self {
            eligible_hits: 1,
            over_hits: 1,
            over_damage: damage.into(),
            min_excess: excess,
            max_excess: excess,
            total_excess: excess,
        })
    }

    pub fn is_consistent(&self) -> bool {
        if self.over_hits == 0 {
            return self.over_damage == 0
                && self.min_excess.is_zero()
                && self.max_excess.is_zero()
                && self.total_excess.is_zero();
        }
        // Each observed extremum must occur at least once. For a single hit
        // these bounds force min, max and total to coincide.
        let remaining = ExactFraction {
            numerator: (self.over_hits - 1).into(),
            denominator: 1,
        };
        self.over_hits <= self.eligible_hits
            && is_hit_excess(self.min_excess)
            && is_hit_excess(self.max_excess)
            && self
                .min_excess
                .try_cmp(self.max_excess)
                .is_ok_and(|c| !c.is_gt())
            && self
                .min_excess
                .try_mul(remaining)
                .and_then(|v| v.try_add(self.max_excess))
                .and_then(|v| v.try_cmp(self.total_excess))
                .is_ok_and(|c| !c.is_gt())
            && self
                .max_excess
                .try_mul(remaining)
                .and_then(|v| v.try_add(self.min_excess))
                .and_then(|v| v.try_cmp(self.total_excess))
                .is_ok_and(|c| !c.is_lt())
    }

    pub fn merge(&mut self, other: &Self) -> Result<(), String> {
        self.eligible_hits = self
            .eligible_hits
            .checked_add(other.eligible_hits)
            .ok_or("CRIT hit count overflow")?;
        if other.over_hits == 0 {
            return Ok(());
        }
        if self.over_hits == 0 || other.min_excess.try_cmp(self.min_excess)?.is_lt() {
            self.min_excess = other.min_excess;
        }
        if other.max_excess.try_cmp(self.max_excess)?.is_gt() {
            self.max_excess = other.max_excess;
        }
        self.over_hits = self
            .over_hits
            .checked_add(other.over_hits)
            .ok_or("CRIT excess count overflow")?;
        self.over_damage = self
            .over_damage
            .checked_add(other.over_damage)
            .ok_or("CRIT damage overflow")?;
        self.total_excess = self.total_excess.add(other.total_excess)?;
        Ok(())
    }
}

#[test]
fn crit_overcap_allows_wide_totals_from_boundary_rates() {
    let mut stats = CritOvercap::default();
    for denominator in [u64::MAX - 1, u64::MAX - 2] {
        stats
            .record(
                Ratio {
                    numerator: u64::MAX,
                    denominator,
                },
                1,
            )
            .unwrap();
    }
    assert!(stats.total_excess.numerator > u128::from(u64::MAX));
    assert!(stats.total_excess.denominator > u128::from(u64::MAX));
    assert!(stats.is_consistent());
}

#[test]
fn crit_overcap_excludes_exact_cap_from_excess() {
    let mut stats = CritOvercap::default();
    for numerator in [85, 105, 115, 100, 110] {
        stats
            .record(
                Ratio {
                    numerator,
                    denominator: 100,
                },
                numerator,
            )
            .unwrap();
    }
    assert_eq!(
        (stats.eligible_hits, stats.over_hits, stats.over_damage),
        (5, 3, 330)
    );
    assert!(stats.is_consistent());
    assert_eq!(stats.min_excess, ExactFraction::new(1, 20).unwrap());
    assert_eq!(stats.max_excess, ExactFraction::new(3, 20).unwrap());
    assert_eq!(stats.total_excess, ExactFraction::new(3, 10).unwrap());
}
