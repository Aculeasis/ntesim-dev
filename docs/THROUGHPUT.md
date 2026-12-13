# Measuring engine throughput

Use the [combat report totals](../openspec/specs/combat-execution/reference.md#reports-failures-and-horizon) to reconcile work across builds. Check completed trials, damage, hits and events before comparing execution times.

`tools/throughput.py` measures the prepared live source executor and the Rust
Studio collector. It is an explicit development experiment, outside checkpoint
and Team list calculation. Run from any working directory using the checkout's
script path; relative source/output arguments resolve against that checkout.
Outputs must stay in `cache/`; Cargo outputs stay in `target/`.

```powershell
python tools/throughput.py native --build --output cache/exact-throughput/native --count 1000 --repetitions 3
python tools/throughput.py wasm --build --output cache/exact-throughput/wasm --count 1000 --repetitions 3
python tools/throughput.py chunks --output cache/exact-throughput/chunks-4 --workers 4 --count 1000 --repetitions 3
python tools/throughput.py workers --output cache/exact-throughput/pool-4 --workers 4 --count 1000 --repetitions 3
```

`chunks` uses one, two or four compute Workers plus a dedicated aggregator by
default, identical chunk APIs and explicit per-instance warmup. `workers` uses
the Studio controller. Its `--workers` value is the total pool size. In a
parallel run all Workers compute chunks. The primary also prepares the source
and commits ordered observations. A single Worker uses the session API.
Keep these distinct when comparing scaling. All processes/threads share the
normal four-logical-CPU cap; run only one measurement or validator at a time.

## Worker measurements

After the compute phase, `chunks` transfers binary observation blocks to the
aggregator in authored offset order and takes the final Rust snapshot.
The raw repetition keeps those blocks in `observation_chunks`, with each
block's `start_offset`, `count` and `bytes_base64`. The cost of encoding
the raw blocks is recorded in `observation_archive_ms` outside
`execution_ms` and `aggregate_ms`.

## Diagnostics and references

Native `--diagnostics --build` enables phase/count and allocation measurements
through a non-default development feature. Compare headline timings without
that flag. `--oracle` separately retains detailed per-seed mechanics hashes and
independent sums of rounded hit receipts; its detailed execution/serialization
cost is outside the throughput comparison. Ordinary CLI/WASM/Studio builds do
not select the benchmark target or diagnostics feature.

For alternating historical/current measurements, retain the release benchmark
binary and complete `wasm-bindgen/` directory under `cache/`, with a manifest
containing `engine_source_sha256`, `damage_total_policy`, and a `files` object
mapping archive-relative paths to SHA256. Pass its path with `--reference`.
The driver verifies every archived file, binds the manifest hash, and checks
the executed engine identity. This development-only boundary cannot build or
select diagnostics/profiling artifacts; current application import contracts
are unchanged. Preserve old receipts and create new output directories for
reruns rather than changing the historical policy labels. Running `chunks`
against a reference requires WASM bindings that support the binary
observation protocol.

## Profiling

`--profile profiling --build` inherits release optimization, one
codegen unit and abort behavior while retaining symbols. Native outputs go to
`target/profiling/`; WASM and glue go to
`target/wasm32-unknown-unknown/profiling/` and
`target/wasm-bindgen-profiling/`. Ordinary generated glue is separate. The
profiling WASM preserves debug information through the same available optimizer.

Portable release measurements use level 3 with LTO disabled. Native PGO is a local
experiment with the pinned `llvm-tools-preview` component. Build the
`ntesim-throughput` target in separate target directories with the encoded
Rust flags `-C profile-generate=<absolute training directory>` and
`-C profile-use=<absolute merged profile>`, respectively. Use the same source
snapshot and release settings for both builds. Train the first executable
with the benchmark inputs and merge its `.profraw` files using the pinned
`llvm-profdata merge -o <merged profile> <raw profiles>`. Record the flags,
input identities, profile hashes and uninstrumented output identity. Pass
encoded flags only to the individual build process. The pinned
`wasm32-unknown-unknown` target lacks `profiler_builtins` for PGO.

## Reading results

Receipts bind runtime/source/artifact/tool identities, versions, affinity,
requested work, raw repetitions, process CPU, peak residency and timing
boundaries. Raw results retain observations/samples and aggregates. Report
execution, collection, first sample, initialization, transport/decoding and
aggregation separately, with median and spread. Process resource totals also
include raw receipt output; native observation-oracle work is untimed explicitly.
An incomplete or stale run leaves a failed receipt. See
[browser performance](BROWSER_PERFORMANCE.md) for production browser measurements.

`chunks --chunk-size 25|50|100` selects a fixed chunk size for the matched
compute experiment. `--shared-aggregator` reuses one compute Worker for the
final collector pass. This harness measures compute occupancy and collector
cost separately. The production controller commits observations during execution.

The native benchmark and source Worker share the typed batch outcome and Studio
collector. Compact execution validates hit parentage, the input-time partition,
elapsed clock totals and energy reconciliation while aggregating observations.
Compatible adjacent trials share live control flow in bounded groups, with
independent per-seed draws and settlement. For a useful comparison include
both a groupable script and a script with independent combat decisions.
Report controller wall time through the final result, the first update,
and the total CPU cost separately. A cold byte-buffer run includes Worker
startup and transport. Browser URL loading and rendering have different costs.
The first report and explicit replay sample retain detailed frames. Failed
batch seeds are executed again for a detailed diagnostic. Compare the compact
and detailed observations with `--oracle` on the native benchmark and use raw
receipt performance phases only within the corresponding detail level.
