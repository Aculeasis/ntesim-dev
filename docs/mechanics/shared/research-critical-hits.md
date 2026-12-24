# Critical rolls in the simulator

For ordinary action packets, [scripts](../../NTE_DSL.md#options) default to random critical rolls and [structured requests](../../../openspec/specs/combat-execution/reference.md#request-boundary) settle ordinary hits as noncritical unless `stochastic_crit` is enabled. [Scorch](cycles-and-break.md#selected-adler-scorch-dependency) rolls independently of this policy.

## Admission and eligibility

`independent_per_target_hit_v1` pairs each actor's nonempty `eligible_effects` (`*` for all eligible owner packets) with its own `actor_sequences` selector. Reject unknown policies or fields, missing actors, reused or invalid selectors and static rate denominators outside `1..=2^32`. Static rates must be in [0,1] except in [relaxed random scripts](../../NTE_DSL.md#crit-rate-above-100) and their replays (`relaxed_crit`). Combat bonuses can push the live rate above one.

## Draw order and endpoints

For each eligible delivered hit with a rate strictly between zero and one, use the actor's PCG32 stream to draw uniformly from `[0, denominator)` by rejection sampling. A value below the numerator selects critical damage. Separate actors have independent streams. Zero and guaranteed critical rates consume no words. Neither do unlisted effects, rejected actions or hits pending beyond the [settled endpoint](../../../openspec/specs/script-execution/spec.md#requirement-flexible-stop-policy).

The default script policy and Scorch both use selector `54 + slot` in separate RNG instances. Their counters advance separately, so a Scorch tick cannot shift an ordinary roll. The same seed, slot and raw draw index produce the same word in both streams. At 50% chance in each, seed 42 and slot 0 give two noncritical hits followed by a critical hit in both streams (the [first three words](seeded-randomness.md#algorithm-and-provenance) are odd, odd and even). This correlation matters when interpreting trial variance.

## Hit receipts and rounding

Detailed hits retain identity, time, raw rate, exact damage branches, selected outcome, sampled words including rejections, rounded damage and actual HP loss. An eligible live rate at or above one guarantees a critical hit without a draw. See [packet rounding](damage-and-stat-zones.md#6-implementation-and-verification-boundaries), [open questions about native settlement](quantization.md#open-questions) and [stream replay](seeded-randomness.md).

## Native evidence and limits

Owner `FixedCritRate` fields, descriptions and graphs support specific overrides. Damage kind and curve names alone cannot determine eligibility, stat capture time or whether a roll is shared across hits or targets. A multi-hit, multi-target observation can distinguish shared from independent rolls. Preserve the model ID and conflicting evidence when comparing distributions. Reproducible PCG draws establish simulator behavior only.
