use super::*;

pub(crate) fn receipt(value: &Value) -> Result<ExactFraction, String> {
    let number = |key| ntesim_data::native::receipt_component(value, "build", key);
    ExactFraction::new(number("numerator")?, number("denominator")?)
}

pub(crate) fn ratio(value: ExactFraction) -> Result<Ratio, String> {
    Ok(Ratio {
        numerator: value
            .numerator
            .try_into()
            .map_err(|_| "build numerator exceeds runner u64")?,
        denominator: value
            .denominator
            .try_into()
            .map_err(|_| "build denominator exceeds runner u64")?,
    })
}

pub(crate) fn integer(value: &Value, name: &str) -> Result<u64, String> {
    integral(receipt(value)?, name)
}

pub(crate) fn native_fraction(value: ntesim_data::native::Scalar) -> ExactFraction {
    ExactFraction {
        numerator: value.numerator(),
        denominator: value.denominator(),
    }
}

pub(crate) fn native_scalar(value: ExactFraction) -> Result<ntesim_data::native::Scalar, String> {
    ntesim_data::native::Scalar::from_parts(value.numerator, value.denominator)
}

pub(crate) fn integral(value: ExactFraction, name: &str) -> Result<u64, String> {
    if value.denominator != 1 {
        return Err(format!(
            "fractional build {name} requires an evidenced quantization policy"
        ));
    }
    value
        .numerator
        .try_into()
        .map_err(|_| format!("build {name} exceeds runner u64"))
}

pub(crate) fn nearest_integer(value: &Value, name: &str) -> Result<u64, String> {
    receipt(value)?
        .round_u64()
        .map_err(|error| format!("build {name} nearest-integer settlement failed: {error}"))
}
