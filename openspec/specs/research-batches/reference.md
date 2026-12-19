# Research seed batches

`batch-game SCENARIO.json BATCH.json` runs research critical-hit scenarios. For live script means and comparisons see the [CLI guide](../../../docs/RUNBOOK.md#batches-and-comparisons) and [requirements](spec.md).

## Limits

The [runner](../../../crates/research/src/trials/game_batch/mod.rs) accepts schema 1 with 1–1,000 distinct seeds and 1–3 distinct timing multipliers. Keep seed order within each condition. `scale_recovery_and_hit_delay_v1` requires factors ≥1 and rounds scaled recovery and hit delays up to whole microseconds. Equivalent fractions are duplicates. Command times, cooldowns, switches, buffs and horizon stay fixed. Retain collisions as failed trials.

- `max_events_per_run` ranges from 1 to the [default execution event budget](../execution-safety/spec.md#requirement-bounded-execution). A smaller caller limit still applies.
- Seeds × conditions × requested event cap must fit `max_total_events` (at most 1,000,000). Exhaustion leaves the next event pending.
- `max_run_receipt_bytes` limits retained compact receipts to 64 MiB total. Preserve the retained prefix on exhaustion.

## Results

Hash the version `research-game-seed-batch-v1` followed by original scenario bytes, batch bytes and serialized effective limits, each prefixed by its big-endian u64 length. Rows bind transformed seeded inputs and full report hashes. Preserve partial traces. Errors without a report have a diagnostic and null damage/event metrics.

Only complete retained experiments report exact min, max, sum and mean, approximate sample variance and standard error under the declared RNG policy. Variance and standard error are null for one seed. Exit 0 means the experiment completed, 2 preserves incomplete results and 1 rejects invalid inputs. Model status remains `INCOMPLETE` and `acceptance_ready` stays false. See [examples](../../../docs/RUNBOOK.md#structured-research-examples) and [tests](../../../crates/research/src/trials/game_batch/tests.rs).
