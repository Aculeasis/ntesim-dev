//! Bounded exact compounding for capped resources whose rational components
//! can exceed u128 before the balance reaches its ordinary capacity.
use super::{ExactPool, ExactPoolSummary};
use crate::combat::exact::ExactFraction;
use num_bigint::BigInt;
use num_rational::BigRational;
use num_traits::{Signed, Zero};
use serde::{Deserialize, Serialize};
use std::sync::Arc;

const MAX_COMPONENT_BITS: u64 = 4096;
// The largest 4096-bit integer needs 1234 decimal digits.
const MAX_COMPONENT_DIGITS: usize = 1234;
const COMPONENT_LIMIT_ERROR: &str =
    "wide resource requires nonnegative rational components within 4096 bits";

fn checked(value: BigRational) -> Result<BigRational, String> {
    if value.is_negative()
        || value.numer().bits() > MAX_COMPONENT_BITS
        || value.denom().bits() > MAX_COMPONENT_BITS
    {
        return Err(COMPONENT_LIMIT_ERROR.into());
    }
    Ok(value)
}

// Most grants still have small components. Use the same reduced exact sum as
// the combat ledger while it fits, then let BigRational handle compounding.
fn sum(left: &BigRational, right: &BigRational) -> BigRational {
    use num_traits::ToPrimitive;
    let small = |value: &BigRational| {
        Some(ExactFraction {
            numerator: value.numer().to_u64()?.into(),
            denominator: value.denom().to_u64()?.into(),
        })
    };
    if let (Some(a), Some(b)) = (small(left), small(right))
        // try_add returns the other operand verbatim for a zero addend.
        && a.numerator != 0 && b.numerator != 0
        && let Ok(value) = a.try_add(b)
    {
        return BigRational::new_raw(value.numerator.into(), value.denominator.into());
    }
    left + right
}

pub fn wide_fraction(value: ExactFraction) -> Result<BigRational, String> {
    let value = ExactFraction::new(value.numerator, value.denominator)?;
    // Both components are bounded by u128 and try_new has already reduced them.
    Ok(BigRational::new_raw(
        BigInt::from(value.numerator),
        BigInt::from(value.denominator),
    ))
}

// Timeline reads outnumber changes. Cache the checked report representation
// separately from the ledger, without copying it into speculative states.
#[derive(Debug, Default, Eq)]
struct ReportCache(std::sync::OnceLock<ResourcePoolSummary>);

impl PartialEq for ReportCache {
    fn eq(&self, _other: &Self) -> bool {
        true
    }
}

impl Clone for ReportCache {
    fn clone(&self) -> Self {
        Self::default()
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct WidePool {
    capacity: BigRational,
    initial: BigRational,
    current: BigRational,
    granted: BigRational,
    spent: BigRational,
    overflow: BigRational,
    report: ReportCache,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct WideFraction {
    pub numerator: String,
    pub denominator: String,
}

impl Serialize for WideFraction {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        if !crate::formula::is_canonical_decimal_uint(&self.numerator)
            || !crate::formula::is_canonical_decimal_uint(&self.denominator)
            || self.denominator == "0"
        {
            return Err(serde::ser::Error::custom(
                "wide fraction components must be canonical unsigned decimal integers with nonzero denominator",
            ));
        }
        serializer.serialize_str(&format!("{}/{}", self.numerator, self.denominator))
    }
}

impl<'de> Deserialize<'de> for WideFraction {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        struct WideFractionVisitor;
        impl serde::de::Visitor<'_> for WideFractionVisitor {
            type Value = WideFraction;
            fn expecting(&self, formatter: &mut std::fmt::Formatter) -> std::fmt::Result {
                formatter.write_str("a canonical \"<numerator>/<denominator>\" rational string")
            }
            fn visit_str<E: serde::de::Error>(self, value: &str) -> Result<Self::Value, E> {
                if value.len() > 2 * MAX_COMPONENT_DIGITS + 1 {
                    return Err(E::custom(COMPONENT_LIMIT_ERROR));
                }
                let (n_str, d_str) =
                    crate::formula::parse_canonical_rational_str(value).map_err(E::custom)?;
                if n_str.len() > MAX_COMPONENT_DIGITS || d_str.len() > MAX_COMPONENT_DIGITS {
                    return Err(E::custom(COMPONENT_LIMIT_ERROR));
                }
                let n = n_str.parse::<BigInt>().map_err(E::custom)?;
                let d = d_str.parse::<BigInt>().map_err(E::custom)?;
                if n.bits() > MAX_COMPONENT_BITS || d.bits() > MAX_COMPONENT_BITS {
                    return Err(E::custom(COMPONENT_LIMIT_ERROR));
                }
                Ok(WideFraction::from(&BigRational::new(n, d)))
            }
        }
        deserializer.deserialize_str(WideFractionVisitor)
    }
}

impl From<&BigRational> for WideFraction {
    fn from(value: &BigRational) -> Self {
        Self {
            numerator: value.numer().to_string(),
            denominator: value.denom().to_string(),
        }
    }
}

#[derive(Clone, Debug, Deserialize, Serialize, PartialEq, Eq)]
#[serde(deny_unknown_fields)]
pub struct WidePoolSummary {
    pub capacity: WideFraction,
    pub initial: WideFraction,
    pub current: WideFraction,
    pub granted: WideFraction,
    pub spent: WideFraction,
    pub overflow: WideFraction,
    pub conserved: bool,
}

/// Wide goes first so numeric strings retain their exact wire representation
/// even when a legacy ExactFraction deserializer could accept their values.
#[derive(Clone, Debug, Deserialize, Serialize, PartialEq, Eq)]
#[serde(untagged)]
pub enum ResourcePoolSummary {
    // Timeline deltas retain small maps of immutable balances. Keep each
    // summary out of the tree node and share it with unchanged frames.
    Wide(Arc<WidePoolSummary>),
    Exact(Arc<ExactPoolSummary>),
}

impl From<ExactPoolSummary> for ResourcePoolSummary {
    fn from(value: ExactPoolSummary) -> Self {
        Self::Exact(Arc::new(value))
    }
}

impl From<WidePoolSummary> for ResourcePoolSummary {
    fn from(value: WidePoolSummary) -> Self {
        const SAFE_COMPONENT: u128 = ntesim_contracts::MAX_SAFE_INTEGER as u128;
        let compact = |value: &WideFraction| -> Option<ExactFraction> {
            let n = value.numerator.parse::<u128>().ok()?;
            let d = value.denominator.parse::<u128>().ok()?;
            if n > SAFE_COMPONENT || d > SAFE_COMPONENT {
                return None;
            }
            ExactFraction::new(n, d).ok()
        };
        let small = (|| {
            Some(ExactPoolSummary {
                capacity: compact(&value.capacity)?,
                initial: compact(&value.initial)?,
                current: compact(&value.current)?,
                granted: compact(&value.granted)?,
                spent: compact(&value.spent)?,
                overflow: compact(&value.overflow)?,
                conserved: value.conserved,
            })
        })();
        small.map_or_else(|| Self::Wide(Arc::new(value)), Self::from)
    }
}

impl WidePool {
    pub fn from_exact(pool: &ExactPool) -> Result<Self, String> {
        let value = pool.summary()?;
        Ok(Self {
            capacity: wide_fraction(value.capacity)?,
            initial: wide_fraction(value.initial)?,
            current: wide_fraction(value.current)?,
            granted: wide_fraction(value.granted)?,
            spent: wide_fraction(value.spent)?,
            overflow: wide_fraction(value.overflow)?,
            report: ReportCache::default(),
        })
    }

    pub fn current(&self) -> &BigRational {
        &self.current
    }

    pub fn capacity(&self) -> &BigRational {
        &self.capacity
    }

    /// Spend the available part of an exact requested amount. Resource owners
    /// decide whether an unpaid remainder may draw a separate credit line.
    pub fn spend_up_to(&mut self, maximum: BigRational) -> Result<BigRational, String> {
        let maximum = checked(maximum)?;
        if maximum.is_zero() || self.current.is_zero() {
            return Ok(BigRational::zero());
        }
        let (actual, current) = if maximum >= self.current {
            (self.current.clone(), BigRational::zero())
        } else {
            let current = checked(&self.current - &maximum)?;
            (maximum, current)
        };
        let spent = checked(sum(&self.spent, &actual))?;
        self.current = current;
        self.spent = spent;
        self.report.0.take();
        Ok(actual)
    }

    /// Record the full gain and discarded excess without rounding a component.
    /// A precision-limit failure leaves every ledger field unchanged.
    pub fn grant(&mut self, amount: BigRational) -> Result<(BigRational, BigRational), String> {
        let amount = checked(amount)?;
        if amount.is_zero() {
            return Ok((amount, BigRational::zero()));
        }
        let granted = checked(sum(&self.granted, &amount))?;
        if !self.initial.is_zero() {
            checked(sum(&self.initial, &granted))?;
        }
        // Most compounding gains fit. Avoid subtracting the balance from
        // capacity and normalizing two more rationals for a zero excess.
        if self.current == self.capacity {
            self.overflow = checked(sum(&self.overflow, &amount))?;
            self.granted = granted;
            self.report.0.take();
            return Ok((BigRational::zero(), amount));
        }
        let next = sum(&self.current, &amount);
        if next <= self.capacity {
            self.current = checked(next)?;
            self.granted = granted;
            self.report.0.take();
            return Ok((amount, BigRational::zero()));
        }
        let applied = &self.capacity - &self.current;
        let excess = checked(&amount - &applied)?;
        let overflow = checked(sum(&self.overflow, &excess))?;
        self.current.clone_from(&self.capacity);
        self.granted = granted;
        self.overflow = overflow;
        self.report.0.take();
        Ok((applied, excess))
    }

    /// Reuse the same conservation check and string conversion between
    /// mutations, including when a balance is too wide for numeric JSON.
    pub fn resource_summary(&self) -> Result<&ResourcePoolSummary, String> {
        if let Some(summary) = self.report.0.get() {
            return Ok(summary);
        }
        let summary = self.summary()?.into();
        Ok(self.report.0.get_or_init(|| summary))
    }

    pub fn summary(&self) -> Result<WidePoolSummary, String> {
        let conserved =
            &self.initial + &self.granted == &self.current + &self.spent + &self.overflow;
        if !conserved {
            return Err("wide resource conservation failed".into());
        }
        Ok(WidePoolSummary {
            capacity: (&self.capacity).into(),
            initial: (&self.initial).into(),
            current: (&self.current).into(),
            granted: (&self.granted).into(),
            spent: (&self.spent).into(),
            overflow: (&self.overflow).into(),
            conserved,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use num_traits::Zero;
    fn f(n: u128, d: u128) -> ExactFraction {
        ExactFraction::new(n, d).unwrap()
    }

    #[test]
    fn small_sums_and_overflow_fallback_match_reduced_wide_arithmetic() {
        let max = u128::from(u64::MAX);
        let values = [
            BigRational::zero(),
            BigRational::new_raw(6.into(), 8.into()),
            wide_fraction(f(max, max - 1)).unwrap(),
            wide_fraction(f(max - 1, max)).unwrap(),
            wide_fraction(f(max + 1, 3)).unwrap(),
        ];
        for a in &values {
            for b in &values {
                let expected = a + b;
                let actual = sum(a, b);
                assert_eq!(actual.numer(), expected.numer());
                assert_eq!(actual.denom(), expected.denom());
            }
        }
    }

    #[test]
    fn exact_partial_spend_retains_fractional_remainder_and_conserved_cap_overflow() {
        let mut pool = WidePool::from_exact(&ExactPool::new(f(100, 1), f(20, 1)).unwrap()).unwrap();
        pool.grant(wide_fraction(f(90, 1)).unwrap()).unwrap();
        assert_eq!(
            pool.spend_up_to(wide_fraction(f(29, 10)).unwrap()).unwrap(),
            wide_fraction(f(29, 10)).unwrap()
        );
        assert_eq!(pool.current(), &wide_fraction(f(971, 10)).unwrap());
        assert_eq!(
            pool.spend_up_to(wide_fraction(f(150, 1)).unwrap()).unwrap(),
            wide_fraction(f(971, 10)).unwrap()
        );
        let summary = pool.summary().unwrap();
        assert_eq!(
            summary.spent,
            WideFraction::from(&wide_fraction(f(100, 1)).unwrap())
        );
        assert_eq!(
            summary.overflow,
            WideFraction::from(&wide_fraction(f(10, 1)).unwrap())
        );
        assert!(summary.conserved);
        let before = pool.clone();
        assert!(
            pool.spend_up_to(BigRational::from_integer(BigInt::from(-1)))
                .is_err()
        );
        assert_eq!(pool, before);
    }

    #[test]
    fn compounding_crosses_u128_before_capacity_and_retains_exact_cap_overflow() {
        let mut small = ExactPool::new(f(16500, 1), f(0, 1)).unwrap();
        small.grant(f(450, 1)).unwrap();
        let mut pool = WidePool::from_exact(&small).unwrap();
        let tenth = wide_fraction(f(1, 10)).unwrap();
        for _ in 0..37 {
            pool.grant(pool.current() * &tenth).unwrap();
        }
        let expected = BigRational::new(
            BigInt::from(9) * BigInt::from(11).pow(37),
            BigInt::from(10).pow(37) / 50,
        );
        assert_eq!(pool.current(), &expected);
        assert!(pool.current().numer().bits() > 128);
        for _ in 37..150 {
            pool.grant(pool.current() * &tenth).unwrap();
        }
        assert_eq!(pool.current(), &BigRational::from_integer(16500.into()));
        let summary = pool.summary().unwrap();
        assert!(summary.conserved);
        let wire = serde_json::to_value(ResourcePoolSummary::from(summary)).unwrap();
        let granted = wire["granted"].as_str().unwrap();
        let (gn, gd) = granted.split_once('/').unwrap();
        assert!(gn.parse::<u128>().is_err());
        assert!(gd.chars().all(|c| c.is_ascii_digit()));
        let decoded: ResourcePoolSummary = serde_json::from_value(wire.clone()).unwrap();
        assert_eq!(serde_json::to_value(decoded).unwrap(), wire);
        for invalid in [
            r#""1/0""#,
            r#""01/2""#,
            r#""-1/2""#,
            r#"{"numerator":"1","denominator":"2"}"#,
        ] {
            assert!(serde_json::from_str::<WideFraction>(invalid).is_err());
        }
    }

    #[test]
    fn wide_fraction_decodes_components_within_the_bit_limit() {
        let too_wide = BigInt::from(1) << MAX_COMPONENT_BITS;
        let largest = (&too_wide - 1u8).to_string();
        let long = "1".repeat(MAX_COMPONENT_DIGITS + 1);
        for (numerator, denominator) in [(largest.as_str(), "1"), ("1", largest.as_str())] {
            let value = format!("{numerator}/{denominator}");
            let result: WideFraction =
                serde_json::from_value(serde_json::Value::String(value.clone())).unwrap();
            assert_eq!(serde_json::to_value(result).unwrap(), value);
        }
        for value in [
            format!("{too_wide}/1"),
            format!("1/{too_wide}"),
            format!("{long}/1"),
        ] {
            let error = serde_json::from_value::<WideFraction>(serde_json::Value::String(value))
                .unwrap_err();
            assert!(error.to_string().contains("4096 bits"));
        }
    }

    #[test]
    fn small_wide_ledger_preserves_existing_numeric_summary_and_prior_grants() {
        let mut small = ExactPool::new(f(5775, 10), f(0, 1)).unwrap();
        small.grant(f(5775, 10)).unwrap();
        let pool = WidePool::from_exact(&small).unwrap();
        assert_eq!(
            serde_json::to_value(ResourcePoolSummary::from(pool.summary().unwrap())).unwrap(),
            serde_json::to_value(small.summary().unwrap()).unwrap()
        );
    }

    #[test]
    fn report_cache_tracks_spends_grants_and_capped_overflow_independently_on_clones() {
        let mut pool = WidePool::from_exact(&ExactPool::new(f(100, 1), f(20, 1)).unwrap()).unwrap();
        let initial = pool.resource_summary().unwrap().clone();
        let copy = pool.clone();
        assert_eq!(copy, pool);
        let check = |pool: &WidePool| {
            assert_eq!(
                pool.resource_summary().unwrap(),
                &ResourcePoolSummary::from(pool.summary().unwrap())
            );
        };
        pool.grant(wide_fraction(f(8, 3)).unwrap()).unwrap();
        check(&pool);
        pool.spend_up_to(wide_fraction(f(2, 1)).unwrap()).unwrap();
        check(&pool);
        pool.grant(wide_fraction(f(100, 1)).unwrap()).unwrap();
        check(&pool);
        pool.grant(wide_fraction(f(1, 1)).unwrap()).unwrap();
        check(&pool);
        assert_eq!(copy.resource_summary().unwrap(), &initial);
    }

    #[test]
    fn previously_reported_balances_survive_promotion_to_wide_and_further_grants() {
        let mut pool = WidePool::from_exact(&ExactPool::new(f(100, 1), f(20, 1)).unwrap()).unwrap();
        let first = pool.resource_summary().unwrap().clone();
        let first_wire = serde_json::to_value(&first).unwrap();
        let tiny = BigRational::new(BigInt::from(1), BigInt::from(1) << 130);
        pool.grant(tiny.clone()).unwrap();
        let second = pool.resource_summary().unwrap().clone();
        let second_wire = serde_json::to_value(&second).unwrap();
        pool.grant(tiny).unwrap();
        assert!(matches!(first, ResourcePoolSummary::Exact(_)));
        assert!(matches!(second, ResourcePoolSummary::Wide(_)));
        assert_ne!(&second, pool.resource_summary().unwrap());
        assert_eq!(serde_json::to_value(first).unwrap(), first_wire);
        assert_eq!(serde_json::to_value(second).unwrap(), second_wire);
    }

    #[test]
    fn full_wallet_keeps_overflow_and_checks_the_initial_plus_granted_limit() {
        let mut pool = WidePool::from_exact(&ExactPool::new(f(1, 1), f(1, 1)).unwrap()).unwrap();
        let before = pool.clone();
        let largest = BigRational::from_integer((BigInt::from(1) << MAX_COMPONENT_BITS) - 1);
        assert!(pool.grant(largest).is_err());
        assert_eq!(pool, before);
        let amount = wide_fraction(f(7, 3)).unwrap();
        assert_eq!(
            pool.grant(amount.clone()).unwrap(),
            (BigRational::zero(), amount)
        );
        assert!(pool.summary().unwrap().conserved);
    }

    #[test]
    fn oversized_or_negative_gain_rejects_atomically() {
        let mut pool = WidePool::from_exact(&ExactPool::new(f(500, 1), f(0, 1)).unwrap()).unwrap();
        let before = pool.clone();
        assert!(
            pool.grant(BigRational::from_integer(BigInt::from(-1)))
                .is_err()
        );
        assert_eq!(pool, before);
        assert!(
            pool.grant(BigRational::from_integer(BigInt::from(1) << 4096))
                .is_err()
        );
        assert_eq!(pool, before);
        assert!(
            wide_fraction(ExactFraction {
                numerator: 1,
                denominator: 0
            })
            .is_err()
        );
        assert!(pool.current().is_zero());
    }
}
