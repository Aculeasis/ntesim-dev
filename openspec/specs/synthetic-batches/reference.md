# Synthetic seed ensembles

`batch-rotation-synthetic FIXTURE.json ROTATION.nte SEEDS.json` prepares one [rotation](../synthetic-rotations/reference.md) and executes it from fresh state for each seed in request order. Repeats within one run retain state. Schema 1 requires `seeds` with 1–1,000 distinct u64 values. Reject unknown fields and requests over 1 MiB.

## Completeness and work limits

Preflight rejects unknown actor actions, nested invocations and estimates above 1,000,000 events. Count two events per root command plus actor leaf effects and possible damage hits, multiplied by seed count. A short horizon or expected failure never reduces the estimate.

Retain each seed's clocks, pending count, diagnostics, hashes and partial target metrics. `success` means execution succeeded. `complete` also requires zero pending events. Count eligible rows but set `target_statistics` to null if any seed is incomplete. Never retry or replace seeds. Exit 0 for complete results, 2 for incomplete reports and 1 for I/O, schema, compilation or preflight errors.

## Metrics and uncertainty

Track `final_hp`, cumulative `hp_lost`, `shield_absorbed`, `overkill` and `offered_damage` in synthetic health units. Offered damage sums loss, absorption and overkill from settled successful hits. Healing leaves past loss intact.

Use checked u128 totals. Serialize extrema, sum and `mean_numerator` as decimal strings. The integer `mean_denominator` equals the sample count. Also report approximate mean, sample variance (divisor n−1) and standard error `sqrt(variance / n)`. Center integers before floating conversion and clamp negative roundoff to zero. Variance and error are null for one sample. Interpreting standard error assumes independent samples.

## Hashes and replay

Hash ASCII `synthetic-seed-batch-v1` followed by fixture, rotation and seed request bytes, each prefixed by its big-endian u64 byte length. Retain separate SHA-256 hashes of the originals.

Replay with `run-rotation-synthetic FIXTURE.json ROTATION.nte --seed U64`. The override appends ASCII `seed-override-v1` and the big-endian u64 seed to the rotation identity even for the original seed. `report_sha256` hashes the complete seeded report as compact serde JSON with sorted object keys. See [implementation](../../../crates/research/src/trials/batch/mod.rs) and [tests](../../../crates/research/src/trials/batch/tests.rs).
