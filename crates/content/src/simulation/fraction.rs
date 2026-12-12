pub use ntesim_core::combat::exact::ExactFraction;

pub(crate) fn native_fraction(
    value: ntesim_data::native::NativeScalar,
) -> Result<ExactFraction, String> {
    ExactFraction::new(value.numerator(), value.denominator())
}
