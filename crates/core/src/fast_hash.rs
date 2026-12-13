//! Fast, non-cryptographic hasher for internal compiler, simulation and cache keys.
use std::collections::HashMap;
use std::hash::{BuildHasher, Hasher};

const K: u64 = 0x517cc1b727220a95;

#[derive(Default, Clone, Copy, Debug)]
pub struct FxHasher(u64);

impl Hasher for FxHasher {
    #[inline]
    fn finish(&self) -> u64 {
        self.0
    }

    #[inline]
    fn write(&mut self, bytes: &[u8]) {
        // Cache keys are mostly action, packet and stat names. Mix full
        // words without requiring alignment, including on wasm32.
        let (words, mut tail) = bytes.as_chunks::<8>();
        for word in words {
            self.write_u64(u64::from_le_bytes(*word));
        }
        if let Some((word, rest)) = tail.split_first_chunk::<4>() {
            self.write_u64(u32::from_le_bytes(*word).into());
            tail = rest;
        }
        if let Some((word, rest)) = tail.split_first_chunk::<2>() {
            self.write_u64(u16::from_le_bytes(*word).into());
            tail = rest;
        }
        if let Some(&byte) = tail.first() {
            self.write_u64(byte.into());
        }
    }

    #[inline]
    fn write_u64(&mut self, i: u64) {
        self.0 = (self.0.rotate_left(5) ^ i).wrapping_mul(K);
    }

    #[inline]
    fn write_usize(&mut self, i: usize) {
        self.write_u64(i as u64);
    }
}

#[derive(Default, Clone, Copy, Debug)]
pub struct FxBuildHasher;

impl BuildHasher for FxBuildHasher {
    type Hasher = FxHasher;

    #[inline]
    fn build_hasher(&self) -> Self::Hasher {
        FxHasher(0)
    }
}

pub type FastHashMap<K, V> = HashMap<K, V, FxBuildHasher>;
pub type FastHashSet<T> = std::collections::HashSet<T, FxBuildHasher>;
