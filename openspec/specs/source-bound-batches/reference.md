# Source-bound research batches

`batch-game-built BUILD_REQUEST.json BATCH.json` accepts up to 4 MiB of [build input](../../../docs/mechanics/shared/native-build-projection.md) with optional [action coordinates](../../../docs/mechanics/shared/native-action-projection.md) and 1 MiB of [batch input](../research-batches/reference.md). Compilation and preflight errors produce no report. Compile once without a pilot or extra RNG draws.

[`run_built`](../../../crates/research/src/trials/game_batch/mod.rs) returns the full `build_binding` and nested `batch`. The batch's receipt budget excludes compilation and shared provenance. Apply the same exit codes, statistics and [quality rules](spec.md) as ordinary research batches.

| SHA-256 field | Bytes |
| --- | --- |
| `build_request_sha256` and CLI-only `request_sha256` | Original build request |
| `batch_request_sha256` | Original batch request |
| `input_sha256` | ASCII `ntesim-built-game-batch-v1` then build and batch bytes, each prefixed by its big-endian u64 length |
| `compiled_scenario_sha256` and `batch.scenario_sha256` | Compact UTF-8 JSON of `build_binding.compiled_scenario` with lexical object keys |
