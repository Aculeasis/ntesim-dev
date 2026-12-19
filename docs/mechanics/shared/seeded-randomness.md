# Reproducible RNG streams

The Rust core exposes reproducible RNG streams with version
`pcg32-xsh-rr-64-32-v1`, used by explicit simulator sampling policies.
Game distributions, shared/independent crit or proc rolls, draw timing and
native RNG semantics remain unknown and cannot become strict game defaults.

See [critical rolls](research-critical-hits.md) for the hit policy and [Scorch](cycles-and-break.md#selected-adler-scorch-dependency) for independent reaction streams.

## Algorithm and provenance

PCG32 uses an unsigned 64-bit state and the XSH-RR 32-bit output permutation.
The transition multiplier is 6364136223846793005; the odd increment is
`(sequence << 1) | 1`. All transition arithmetic wraps modulo 2^64.
Initialization sets state to zero, transitions once, adds the seed with
wrapping arithmetic, then transitions again. These two initialization
steps do not count as user draws. Output uses the previous state, truncates
`((state >> 18) ^ state) >> 27` to 32 bits, then rotates right by `state >> 59`.

Algorithm references:

- [PCG minimal C implementation](https://github.com/imneme/pcg-c-basic/blob/master/pcg_basic.c): transition, initialization and bounded rejection algorithm.
- [Upstream demo](https://github.com/imneme/pcg-c-basic/blob/master/pcg32-demo.c): fixed seed 42 and sequence 54.
- [Published usage example](https://www.pcg-random.org/using-pcg-c-basic.html): first six raw words `a15c02b7`, `7b47f409`, `ba1d3330`, `83d2f293`, `bfa4784b`, `cbed606e`.

The algorithm above and golden words define this version, independent of
future upstream changes. Upstream source URLs were inspected, not pinned
to a Git revision. The Rust port carries the upstream Apache-2.0 attribution
and a local license copy in [the RNG notice](../../../licenses/pcg32-NOTICE.txt).
No upstream executable is used and no additional Cargo dependency is added.
Original ntesim code uses MIT; upstream RNG attribution remains separate and must accompany distributions.

## Explicit streams and audit

`Rng::new(seed, sequences)` accepts a caller-supplied ordered map of stream
names to sequence selectors. Names must be nonempty and selectors unique
and at most 2^63 - 1. Rejecting larger selectors avoids silently discarding
the high bit and aliasing streams. An empty map is valid; referencing any
undeclared stream fails. Names identify streams but do not seed/hash them.
All streams use the supplied seed and their explicit selector. Adding or
consuming another stream leaves a stream's future words unchanged. Distinct
selectors do not establish empirical independence of actual game events.

`draw(name)` returns the name, zero-based raw draw index and unsigned word.
The counter is checked before mutation. Cloning the service preserves exact
continuation; serialization records version, seed and each stream's selector,
state and consumed word count in sorted name order. It is an audit snapshot;
there is no untrusted JSON state restoration interface at this checkpoint.

## Bounded sampling

`uniform(name, bound)` accepts 1 <= bound <= 2^32 and returns an integer in
`[0, bound)`. Let threshold = 2^32 mod bound. Raw words below the threshold
are rejected; the accepted word modulo bound is the result. The returned
receipt includes every rejected and accepted word/index in consumption order.
The accepted raw range has size divisible by the bound, avoiding modulo bias.
Even bound 1 consumes one word; bound 2^32 returns the unmodified word.
No floating point conversion or probability rounding is involved.

Each request permits at most 1,024 raw attempts. This is an explicit simulator
termination policy. Counter overflow, unknown streams, invalid bounds or
attempt exhaustion return an error and preserve the entire stream, including
tentative rejections. No partial receipt/result is promoted on failure.
Changing this policy or the algorithm requires a new RNG version.

An independent check for uniform bounded draws enumerates every 8-bit input for each bound from 1 through 256. After rejection, each residue must occur equally often. This establishes a property of the mapping, independent of the game's RNG.
