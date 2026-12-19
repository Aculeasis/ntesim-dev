# Research seed batches

Use authored `.nte` `batch-script`, `compare-scripts` and `search-scripts`; see the [CLI guide](../../../docs/RUNBOOK.md#batches-and-comparisons) and [requirements](spec.md). The separate structured `batch-game`/`batch-game-built` timing-multiplier service is retired.

## Limits

The [source runner](../../../crates/research/src/trials/source/mod.rs) validates distinct explicit seeds and nonzero event and receipt budgets before execution. Each seed starts fresh and preserves its authored program, actual failures and input order.

`max_events_per_run`, `max_total_events` and `max_receipt_bytes` bound the experiment. Reserve event allowance before each trial; budget exhaustion preserves the retained prefix and reports incomplete execution.

## Results

Receipts retain source, compiled program, engine and request identities alongside each run. Failed or ineligible trials cannot enter successful aggregates.

Mean damage and relative DPS use exact arithmetic; an unavailable aggregate does not erase independently representable values or eligible receipts. Comparisons retain both arms and candidate-minus-baseline deltas. Exit 0 means a successful complete result, 2 preserves incomplete results and 1 rejects invalid inputs.
