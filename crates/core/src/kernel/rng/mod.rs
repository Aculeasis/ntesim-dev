//! Versioned reproducible streams; these are simulator policies, not NTE rules.
// PCG32 transition/seeding adapted from pcg-c-basic, Copyright (c) 2014
// Melissa O'Neill. Licensed under Apache-2.0; see licenses/pcg32-APACHE-2.0.txt
// and licenses/pcg32-NOTICE.txt. Stream validation and receipts are ntesim code.
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, BTreeSet};

pub const VERSION: &str = "pcg32-xsh-rr-64-32-v1";
pub const WORD_RANGE: u64 = 1 << 32;
pub const MAX_ATTEMPTS: usize = 1024;

#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct Draw {
    pub stream: String,
    /// Zero-based raw draw index; initialization draws are excluded.
    pub index: u64,
    pub value: u32,
}

#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct Sample {
    pub bound: u64,
    pub value: u64,
    /// Includes rejected raw words, in consumption order.
    pub draws: Vec<Draw>,
}

#[derive(Clone, Debug, Eq, PartialEq, Serialize)]
pub struct Stream {
    sequence: u64,
    state: u64,
    draws: u64,
}

impl Stream {
    #[inline]
    fn word(&mut self) -> u32 {
        let old = self.state;
        self.state = old
            .wrapping_mul(6364136223846793005)
            .wrapping_add((self.sequence << 1) | 1);
        let shifted = (((old >> 18) ^ old) >> 27) as u32;
        shifted.rotate_right((old >> 59) as u32)
    }

    /// One explicitly selected stream for callers that already index by
    /// owner, such as the lanes of a compact trial group.
    pub fn new(seed: u64, sequence: u64) -> Result<Self, String> {
        if sequence > u64::MAX >> 1 {
            return Err("RNG sequence selector exceeds 63 bits".into());
        }
        let mut stream = Self {
            sequence,
            state: 0,
            draws: 0,
        };
        stream.word();
        stream.state = stream.state.wrapping_add(seed);
        stream.word();
        Ok(stream)
    }

    #[inline]
    pub fn uniform_value(&mut self, bound: u64) -> Result<u64, String> {
        check_bound(bound)?;
        self.sample(bound, MAX_ATTEMPTS, |_, _| {})
    }

    #[inline]
    fn sample(
        &mut self,
        bound: u64,
        limit: usize,
        mut observe: impl FnMut(u64, u32),
    ) -> Result<u64, String> {
        let mut candidate = self.clone();
        let threshold = WORD_RANGE % bound;
        for _ in 0..limit {
            let (index, value) = candidate.next_word()?;
            let word = u64::from(value);
            observe(index, value);
            if word >= threshold {
                *self = candidate;
                return Ok(word % bound);
            }
        }
        Err("RNG rejection attempt limit exceeded".into())
    }

    fn draw(&mut self, name: &str) -> Result<Draw, String> {
        let (index, value) = self.next_word()?;
        Ok(Draw {
            stream: name.into(),
            index,
            value,
        })
    }

    #[inline]
    fn next_word(&mut self) -> Result<(u64, u32), String> {
        let next = self
            .draws
            .checked_add(1)
            .ok_or("RNG draw counter overflow")?;
        let index = self.draws;
        let value = self.word();
        self.draws = next;
        Ok((index, value))
    }
}

#[inline]
fn check_bound(bound: u64) -> Result<(), String> {
    if !(1..=WORD_RANGE).contains(&bound) {
        return Err("RNG bound must be in 1..=2^32".into());
    }
    Ok(())
}

/// Explicit sequence selectors avoid implicit stream allocation by call order.
/// Serializable final state is an audit snapshot, not a restoration interface.
#[derive(Clone, Debug, Eq, PartialEq, Serialize)]
pub struct Rng {
    version: &'static str,
    seed: u64,
    streams: BTreeMap<String, Stream>,
}

impl Rng {
    pub fn new(seed: u64, sequences: BTreeMap<String, u64>) -> Result<Self, String> {
        let mut seen = BTreeSet::new();
        let mut streams = BTreeMap::new();
        for (name, sequence) in sequences {
            if name.is_empty() {
                return Err("RNG stream name is empty".into());
            }
            let stream = Stream::new(seed, sequence)?;
            if !seen.insert(sequence) {
                return Err("RNG sequence selector is reused".into());
            }
            streams.insert(name, stream);
        }
        Ok(Self {
            version: VERSION,
            seed,
            streams,
        })
    }

    pub fn contains(&self, name: &str) -> bool {
        self.streams.contains_key(name)
    }

    pub fn draw(&mut self, name: &str) -> Result<Draw, String> {
        self.streams
            .get_mut(name)
            .ok_or("unknown RNG stream")?
            .draw(name)
    }

    /// Uniform integer in [0, bound), with exact rejection rather than modulo bias.
    /// Errors preserve the stream, including draws tentatively rejected.
    pub fn uniform(&mut self, name: &str, bound: u64) -> Result<Sample, String> {
        self.uniform_with_limit(name, bound, MAX_ATTEMPTS)
    }

    pub fn uniform_value(&mut self, name: &str, bound: u64) -> Result<u64, String> {
        self.uniform_words(name, bound, MAX_ATTEMPTS, |_, _| {})
    }

    fn uniform_with_limit(
        &mut self,
        name: &str,
        bound: u64,
        limit: usize,
    ) -> Result<Sample, String> {
        let mut draws = Vec::new();
        let value = self.uniform_words(name, bound, limit, |index, value| {
            draws.push(Draw {
                stream: name.into(),
                index,
                value,
            });
        })?;
        Ok(Sample {
            bound,
            value,
            draws,
        })
    }

    fn uniform_words(
        &mut self,
        name: &str,
        bound: u64,
        limit: usize,
        observe: impl FnMut(u64, u32),
    ) -> Result<u64, String> {
        check_bound(bound)?;
        let original = self.streams.get_mut(name).ok_or("unknown RNG stream")?;
        original.sample(bound, limit, observe)
    }
}

#[cfg(test)]
mod tests;
