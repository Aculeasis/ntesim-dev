# Measuring engine throughput

Run [the driver](../tools/throughput.py) separately from checkpoint and Team list generation. Use new output directories in `cache/`. Paths resolve from the checkout. Select a different script with `--source`.

```powershell
python tools/throughput.py native --build --output cache/exact-throughput/native --count 1000 --repetitions 3
python tools/throughput.py wasm --build --output cache/exact-throughput/wasm --count 1000 --repetitions 3
python tools/throughput.py chunks --output cache/exact-throughput/chunks-4 --workers 4 --count 1000 --repetitions 3
python tools/throughput.py workers --output cache/exact-throughput/pool-4 --workers 4 --count 1000 --repetitions 3
```

| Mode | Measurement |
| --- | --- |
| `native` | Prepared live source executor and Rust collector |
| `wasm` | Same engine through generated bindings |
| `chunks` | One, two or four warmed compute Workers, then ordered binary transfer and a dedicated aggregator. Use `--shared-aggregator` to reuse a compute Worker or `--chunk-size` for 25, 50 or 100 trials. |
| `workers` | Production controller, with `--workers` counting the entire pool. The primary also prepares source and commits ordered observations during execution. One Worker uses the session API. |

## Reading results

Reconcile completed trials, damage, hits and events against [report totals](../openspec/specs/combat-execution/reference.md#reports-failures-and-horizon). Include groupable and independent scripts. Match source, artifacts, flags and affinity. Report median and spread for initialization, first update, execution, transfer, collection and wall time through the final result. Process CPU and peak residency include receipt output. [Browser measurements](BROWSER_PERFORMANCE.md) include loading and rendering.

`chunks` retains `observation_chunks` with `start_offset`, `count` and `bytes_base64`. Archive encoding time (`observation_archive_ms`) sits outside execution and aggregation. Native `--oracle` records detailed per-seed hashes and independent rounded sums outside the timed comparison. Use `--diagnostics --build` separately for native phase and allocation counts.

## Reference runs

For alternating measurements, retain the release binary and entire `wasm-bindgen/` under `cache/`. Pass `--reference` a manifest with `engine_source_sha256`, `damage_total_policy` and `files` mapping archive-relative paths to SHA-256. The driver verifies hashes and engine identity. Reference runs exclude build, diagnostics and profiling. Chunk comparisons require compatible binary observations.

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
