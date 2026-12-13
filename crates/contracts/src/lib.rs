pub mod errors;
pub mod ids;
pub mod models;

#[cfg(test)]
mod tests;

pub use errors::*;
pub use ids::*;
pub use models::*;

/// Largest integer that can cross a JavaScript number boundary exactly.
pub const MAX_SAFE_INTEGER: u64 = 9_007_199_254_740_991;

pub const SCHEMA_VERSION: u32 = 1;
pub const ENGINE_VERSION: &str = env!("CARGO_PKG_VERSION");
pub const ENGINE_SOURCE_SHA256: &str = match option_env!("NTESIM_ENGINE_SOURCE_SHA256") {
    Some(hash) => hash,
    None => "unavailable: build did not supply a source fingerprint",
};

pub fn sha256(bytes: &[u8]) -> String {
    use sha2::{Digest, Sha256};
    format!("{:x}", Sha256::digest(bytes))
}

/// Common divisor for exact scalar reduction, including gcd(0, 0) = 0.
pub fn gcd(mut a: u128, mut b: u128) -> u128 {
    if a == 1 || b == 1 {
        return 1;
    }
    if a == 0 {
        return b;
    }
    if b == 0 {
        return a;
    }
    if (a | b) <= u128::from(u64::MAX) {
        return u128::from(gcd_binary(a as u64, b as u64));
    }
    while b != 0 {
        (a, b) = (b, a % b);
    }
    a
}

fn gcd_binary(mut a: u64, mut b: u64) -> u64 {
    let shared_shift = (a | b).trailing_zeros();
    a >>= a.trailing_zeros();
    b >>= b.trailing_zeros();

    // Finite decimal inputs often leave only factors of five in the
    // denominator. Remove them before the binary GCD of the odd parts.
    let mut shared_fives = 1;
    while b.is_multiple_of(5) {
        b /= 5;
        if a.is_multiple_of(5) {
            a /= 5;
            shared_fives *= 5;
        }
    }
    if b == 1 {
        return shared_fives << shared_shift;
    }
    while a != b {
        let diff = a.abs_diff(b);
        a = a.min(b);
        b = diff >> diff.trailing_zeros();
    }
    (a * shared_fives) << shared_shift
}
