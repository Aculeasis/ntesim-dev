pub use ntesim_core::combat::exact::ExactFraction;

// NativeScalar can only be constructed from a checked, reduced scalar.
pub(crate) fn native_fraction(value: ntesim_data::native::NativeScalar) -> ExactFraction {
    ExactFraction {
        numerator: value.numerator(),
        denominator: value.denominator(),
    }
}
