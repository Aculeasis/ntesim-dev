# Design

## Context

The live source executor already distinguishes detailed replay from compact statistical trials. Existing parity checks compare exact summaries across those paths. Compact execution still constructs diagnostics before discarding them and projects detailed metadata before grouping sources.

## Decisions

- Keep gameplay state and causal identifiers shared. Make detailed trace construction lazy and retain only grants and spent invocation identity in batch. Gate independent report histories and random draw attachments at their producers. Keep RNG progression and rejection identical.
- Preserve the current source occurrence for execution and error context while retaining completed occurrence history only for detailed runs. Validate batch time coverage without building annotated input intervals. Keep runtime fields needed for stopping, recovery and replay of failed seeds.
- Accumulate compact damage by an identity shared by source and action statistics. Use exact rounded hit totals and retain independent actor, target and bin reconciliation where needed.
- Send deltas directly from the requested offset. Calculate snapshots only when readers publish an update. Decode samples from the same observation payload the aggregator receives.
- Use packet metadata IDs for hit identity. Compute final summaries once and resolve the final timeline boundary from those summaries, with native timer and stamina observations at the boundary. Update every Rust and Studio reader in the same change, including validators and export/replay.
- Use the release native throughput harness with one pinned logical CPU, three independent process runs and 1,000 seeds of the same curated rotation in each of two measurement phases. Report median runtime and Windows peak working set. Run functional checks before the final measurement.

## Risks / Trade-offs

- Action category can vary independently of the visible source key. Preserve enough identity for both projections.
- Batch-side pruning must preserve error reports, energy reconciliation, parentage and deterministic RNG. Existing detailed versus batch parity tests are the main guard.
- Wire and report changes require coordinated current-schema readers. Keep exact values and validate indexes, deltas and malformed payloads at the transport boundaries.
