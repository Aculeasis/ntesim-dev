# Explicit stochastic critical-hit policy

The explicit policy enables seed-sensitive experiments without inventing an unverified game RNG/crit binding. Source scripts opt into it via `crit=random`, while structured requests use `GameScenarioRequest.stochastic_crit`.

`GameScenarioRequest.stochastic_crit` is optional (`None` retains deterministic non-critical/expected settlement). Supplying it configures a nonempty `hypothesis`, explicit per-character `eligible_effects` (including the supported `*` wildcard for current/future owner packets), matching `actor_sequences` and `roll_policy: independent_per_target_hit_v1`. Unknown policies/fields, missing actors, empty effect lists, reused or invalid sequence selectors and invalid rates are rejected; nonnegative raw rates above one retain their provenance and clamp to one for sampling. Crit-rate denominators must be in `1..=2^32`.

Each eligible delivered hit samples uniformly from `[0, denominator)` using the named actor's versioned PCG32 stream with rejection sampling, then compares against the numerator. Separate actors cannot shift each other's stream. Endpoints 0%/100% consume no words; unlisted effects do not roll. This policy declares independent draws per delivered target/hit; it does not assert that NTE uses those rules.

Hit receipts retain actor/target/effect/time, raw `crit_rate`, non-critical and critical exact fractions, selected branch, all accepted/rejected raw RNG words, rounded damage and actual HP loss. `crit_rate` retains the summed stat or fixed-rate replacement; sampling uses its effective probability clamped to `[0,1]`, so a raw rate above one is guaranteed critical without consuming RNG words. Settlement rounds to nearest integer with ties upward using integer arithmetic. This is an explicit preview rounding policy; game quantization still needs evidence. Total exact damage, seed, horizon, policy and final RNG snapshot travel with the report. RNG snapshots are not a restoration API.

Admission failures consume no crit draw. Events strictly beyond the horizon remain pending, are not settled and consume no draw; a hit exactly on the horizon is included. Pending execution cannot establish a complete trial.

Rust unit and source checks (`crates/content/src/simulation/hit/calculation.rs` and `crates/content/src/simulation/tests/`) verify PCG golden words, probability endpoints, distinct seed replay, rejected policies/streams, admission failures, unhit targets, horizon boundaries and large exact-rounding endpoints. These tests verify implementation, not underlying game evidence.
