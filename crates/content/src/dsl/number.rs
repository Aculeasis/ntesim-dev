//! Bounded exact arithmetic for authored DSL expressions and request settlement.

use num_bigint::BigInt;
use num_rational::{BigRational, Ratio};
use num_traits::{Signed, ToPrimitive, Zero};
use std::{borrow::Cow, cmp::Ordering};

use crate::MAX_SAFE_INTEGER;

const MAX_BITS: u64 = 4096;
const MAX_LITERAL_DIGITS: usize = 1000;

/// Numeric form input may use a sign, leading decimal point or exponent. Scripts
/// keep the smaller decimal grammar; normalization never passes through f64.
pub fn canonical_decimal(text: &str) -> Result<String, String> {
    let text = text.trim();
    let (negative, unsigned) = match text.as_bytes().first() {
        Some(b'-') => (true, &text[1..]),
        Some(b'+') => (false, &text[1..]),
        _ => (false, text),
    };
    let (mantissa, exponent) = if let Some(index) = unsigned.find(['e', 'E']) {
        let exponent = unsigned[index + 1..]
            .parse::<i32>()
            .map_err(|_| "Invalid number exponent.")?;
        if exponent.unsigned_abs() > 1000 {
            return Err("Numeric literal exponent exceeds its size limit.".into());
        }
        (&unsigned[..index], exponent)
    } else {
        (unsigned, 0)
    };
    let (whole, fraction) = mantissa.split_once('.').unwrap_or((mantissa, ""));
    if whole.len() + fraction.len() == 0
        || !whole
            .bytes()
            .chain(fraction.bytes())
            .all(|c| c.is_ascii_digit())
    {
        return Err("Expected a finite number.".into());
    }
    if whole.len() + fraction.len() > MAX_LITERAL_DIGITS {
        return Err("Numeric literal exceeds its size limit.".into());
    }
    let digits = format!("{whole}{fraction}");
    let point = whole.len() as i32 + exponent;
    let decimal = if point <= 0 {
        format!("0.{}{digits}", "0".repeat((-point) as usize))
    } else if point >= digits.len() as i32 {
        format!("{digits}{}", "0".repeat(point as usize - digits.len()))
    } else {
        format!(
            "{}.{}",
            &digits[..point as usize],
            &digits[point as usize..]
        )
    };
    if decimal.bytes().filter(u8::is_ascii_digit).count() > MAX_LITERAL_DIGITS {
        return Err("Numeric literal exceeds its size limit.".into());
    }
    Ok(if negative {
        format!("-{decimal}")
    } else {
        decimal
    })
}

pub fn input_decimal(text: &str) -> Result<ExactNumber, String> {
    let canonical = canonical_decimal(text)?;
    if let Some(unsigned) = canonical.strip_prefix('-') {
        ExactNumber::decimal(unsigned).map(|number| number.negate())
    } else {
        ExactNumber::decimal(&canonical)
    }
}

/// Live conditions, timers and ordinary resources need no heap storage.
/// Both components of an inline value are at most i64::MAX in magnitude,
/// so two cross-products and their sum fit in i128. Promote larger results
/// before the next operation, preserving the same bound as wide inputs.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ExactNumber(Number);

#[derive(Clone, Debug, PartialEq, Eq)]
enum Number {
    Inline(Ratio<i128>),
    Wide(Box<BigRational>),
}

const INLINE_LIMIT: i128 = i64::MAX as i128;

fn widen(value: Ratio<i128>) -> BigRational {
    BigRational::new_raw((*value.numer()).into(), (*value.denom()).into())
}

impl Ord for ExactNumber {
    fn cmp(&self, other: &Self) -> Ordering {
        match (&self.0, &other.0) {
            (Number::Inline(a), Number::Inline(b)) => {
                (a.numer() * b.denom()).cmp(&(b.numer() * a.denom()))
            }
            _ => self.wide().cmp(&other.wide()),
        }
    }
}

impl PartialOrd for ExactNumber {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

impl From<i64> for ExactNumber {
    fn from(value: i64) -> Self {
        Self::compact(Ratio::from_integer(i128::from(value)))
    }
}

impl ExactNumber {
    fn compact(value: Ratio<i128>) -> Self {
        if value.numer().abs() <= INLINE_LIMIT && *value.denom() <= INLINE_LIMIT {
            Self(Number::Inline(value))
        } else {
            Self(Number::Wide(Box::new(widen(value))))
        }
    }

    fn wide(&self) -> Cow<'_, BigRational> {
        match &self.0 {
            Number::Inline(value) => Cow::Owned(widen(*value)),
            Number::Wide(value) => Cow::Borrowed(value),
        }
    }

    /// Exact DSL expression, never a floating-point presentation conversion.
    pub(crate) fn script_literal(&self) -> String {
        match &self.0 {
            Number::Inline(value) => value.to_string(),
            Number::Wide(value) => value.to_string(),
        }
    }

    pub(crate) fn from_unsigned(value: u64) -> Self {
        Self::compact(Ratio::from_integer(i128::from(value)))
    }

    pub(crate) fn from_fraction(
        value: ntesim_core::combat::exact::ExactFraction,
    ) -> Result<Self, String> {
        let value =
            ntesim_core::combat::exact::ExactFraction::new(value.numerator, value.denominator)?;
        if (value.numerator | value.denominator) <= INLINE_LIMIT as u128 {
            return Ok(Self(Number::Inline(Ratio::new_raw(
                value.numerator as i128,
                value.denominator as i128,
            ))));
        }
        Ok(Self(Number::Wide(Box::new(BigRational::new_raw(
            value.numerator.into(),
            value.denominator.into(),
        )))))
    }

    pub(crate) fn from_rational(value: BigRational) -> Result<Self, String> {
        if value.numer().bits().max(value.denom().bits()) > MAX_BITS {
            return Err("Exact arithmetic exceeds its size limit.".into());
        }
        Ok(Self::from_bounded(value))
    }

    /// Unary operations preserve the size bound, but rounding may bring a
    /// normalized wide value back into the inline range.
    fn from_bounded(value: BigRational) -> Self {
        if let (Some(n), Some(d)) = (value.numer().to_i64(), value.denom().to_i64())
            && n != i64::MIN
        {
            Self(Number::Inline(Ratio::new_raw(n.into(), d.into())))
        } else {
            Self(Number::Wide(Box::new(value)))
        }
    }

    /// Parse the unsigned decimal grammar emitted by the lexer; signs are unary AST nodes.
    pub fn decimal(text: &str) -> Result<Self, String> {
        Self::scaled_decimal(text, 1)
    }

    pub(super) fn scaled_decimal(text: &str, divisor: u64) -> Result<Self, String> {
        let (whole, fraction) = text.split_once('.').unwrap_or((text, ""));
        if whole.is_empty()
            || !whole
                .bytes()
                .chain(fraction.bytes())
                .all(|c| c.is_ascii_digit())
            || (text.contains('.') && fraction.is_empty())
        {
            return Err("Expected a decimal literal.".into());
        }
        if whole.len() + fraction.len() > MAX_LITERAL_DIGITS {
            return Err("Numeric literal exceeds its size limit.".into());
        }
        // Fold the unit into the denominator before allocating the rational.
        // Keep the full literal grammar and wide fallback for long decimals.
        if let Ok(integer) = whole.parse::<u64>()
            && let Some(scale) = 10u64.checked_pow(fraction.len() as u32)
        {
            if scale == 1 && divisor == 1 {
                return Ok(Self::from_unsigned(integer));
            }
            let tail = if fraction.is_empty() {
                0
            } else {
                fraction
                    .parse::<u64>()
                    .expect("validated digits fit the decimal scale")
            };
            return Self::from_fraction(ntesim_core::combat::exact::ExactFraction {
                numerator: u128::from(integer) * u128::from(scale) + u128::from(tail),
                denominator: u128::from(scale) * u128::from(divisor),
            });
        }
        let digits = format!("{whole}{fraction}");
        let numerator =
            BigInt::parse_bytes(digits.as_bytes(), 10).ok_or("Expected a decimal literal.")?;
        let denominator = BigInt::from(10).pow(fraction.len() as u32) * divisor;
        Self::from_rational(BigRational::new(numerator, denominator))
    }

    pub fn is_zero(&self) -> bool {
        match &self.0 {
            Number::Inline(value) => value.is_zero(),
            Number::Wide(value) => value.is_zero(),
        }
    }

    pub fn negate(&self) -> Self {
        match &self.0 {
            Number::Inline(value) => Self(Number::Inline(-value)),
            Number::Wide(value) => Self::from_bounded(-value.as_ref()),
        }
    }

    pub fn absolute(&self) -> Self {
        match &self.0 {
            Number::Inline(value) => Self(Number::Inline(value.abs())),
            Number::Wide(value) => Self::from_bounded(value.abs()),
        }
    }

    pub fn floor(&self) -> Self {
        match &self.0 {
            Number::Inline(value) => Self(Number::Inline(value.floor())),
            Number::Wide(value) => Self::from_bounded(value.floor()),
        }
    }

    pub fn ceil(&self) -> Self {
        match &self.0 {
            Number::Inline(value) => Self(Number::Inline(value.ceil())),
            Number::Wide(value) => Self::from_bounded(value.ceil()),
        }
    }

    pub fn add(&self, other: &Self) -> Result<Self, String> {
        match (&self.0, &other.0) {
            (Number::Inline(a), Number::Inline(b)) => Ok(Self::compact(a + b)),
            _ => Self::from_rational(self.wide().as_ref() + other.wide().as_ref()),
        }
    }

    pub fn subtract(&self, other: &Self) -> Result<Self, String> {
        match (&self.0, &other.0) {
            (Number::Inline(a), Number::Inline(b)) => Ok(Self::compact(a - b)),
            _ => Self::from_rational(self.wide().as_ref() - other.wide().as_ref()),
        }
    }

    pub fn multiply(&self, other: &Self) -> Result<Self, String> {
        match (&self.0, &other.0) {
            (Number::Inline(a), Number::Inline(b)) => Ok(Self::compact(a * b)),
            _ => Self::from_rational(self.wide().as_ref() * other.wide().as_ref()),
        }
    }

    pub fn divide(&self, other: &Self) -> Result<Self, String> {
        if other.is_zero() {
            return Err("Division by zero.".into());
        }
        match (&self.0, &other.0) {
            (Number::Inline(a), Number::Inline(b)) => Ok(Self::compact(a / b)),
            _ => Self::from_rational(self.wide().as_ref() / other.wide().as_ref()),
        }
    }

    /// Remainder uses a quotient truncated towards zero, including negative operands.
    pub fn remainder(&self, other: &Self) -> Result<Self, String> {
        if other.is_zero() {
            return Err("Division by zero.".into());
        }
        match (&self.0, &other.0) {
            (Number::Inline(a), Number::Inline(b)) => Ok(Self::compact(a % b)),
            _ => Self::from_rational(self.wide().as_ref() % other.wide().as_ref()),
        }
    }

    fn integer(&self) -> Result<Option<i64>, String> {
        match &self.0 {
            Number::Inline(value) if value.is_integer() => Ok(value.numer().to_i64()),
            Number::Wide(value) if value.is_integer() => Ok(value.numer().to_i64()),
            _ => Err("Expected an integer.".into()),
        }
    }

    pub fn to_safe_integer(&self) -> Result<u64, String> {
        self.integer()?
            .and_then(|n| u64::try_from(n).ok())
            .filter(|n| *n <= MAX_SAFE_INTEGER)
            .ok_or_else(|| "Expected a nonnegative safe integer.".into())
    }

    pub(super) fn to_signed_safe_integer(&self) -> Result<i64, String> {
        self.integer()?
            .filter(|n| n.unsigned_abs() <= MAX_SAFE_INTEGER)
            .ok_or_else(|| "Expected a safe integer.".into())
    }

    pub fn to_safe_ratio(&self) -> Result<(u64, u64), String> {
        if let Number::Inline(value) = self.0
            && let Some(n) = value.numer().to_u64()
            && n <= MAX_SAFE_INTEGER
            && *value.denom() <= i128::from(MAX_SAFE_INTEGER)
        {
            return Ok((n, *value.denom() as u64));
        }
        Err("Expected a nonnegative ratio within the safe integer range.".into())
    }

    /// Presentation only; request arithmetic and settlement must use exact methods.
    pub fn to_display_number(&self) -> Result<f64, String> {
        let value = self.wide();
        if value.abs() > BigRational::from_integer(BigInt::from(MAX_SAFE_INTEGER)) {
            return Err("Expected a finite safe number.".into());
        }
        value
            .to_f64()
            .filter(|v| v.is_finite())
            .ok_or_else(|| "Expected a finite safe number.".into())
    }

    /// Seconds settle once at the request boundary, without rounding sub-microsecond values.
    pub fn to_microseconds(&self) -> Result<u64, String> {
        // Most action holds fit directly in the scaled numerator. Avoid
        // reducing a temporary rational just to test integrality.
        if let Number::Inline(value) = self.0
            && let Some(scaled) = value
                .numer()
                .to_u64()
                .and_then(|n| n.checked_mul(1_000_000))
            && let Some(denominator) = value.denom().to_u64()
        {
            if !scaled.is_multiple_of(denominator) {
                return Err("Expected an integer.".into());
            }
            let us = scaled / denominator;
            if us <= MAX_SAFE_INTEGER {
                return Ok(us);
            }
        }
        self.multiply(&Self::from(1_000_000))?.to_safe_integer()
    }

    pub fn floor_product(&self, integer: u64) -> Result<u64, String> {
        self.multiply(&Self::from_unsigned(integer))?
            .floor()
            .to_safe_integer()
    }
}
