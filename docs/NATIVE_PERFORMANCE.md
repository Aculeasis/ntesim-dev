# Native performance acceptance

F1-F3 native acceptance uses the ordinary CLI, continuing source recipes and a
bounded authored search. [Lifecycle](NATIVE_LIFECYCLE.md) declares cooperative
cancellation boundaries and deterministic replay costs. Browser CPU/memory and Worker lifecycle have their own [integration checks](BROWSER_PERFORMANCE.md).

## Reproduce

Build the current native executable, then choose a new cache output directory:

```powershell
python tools/cargo.py build -p ntesim-cli --locked --offline
python tools/check.py -- python tools/benchmark_native_wasm.py --native-only --iterations 3 --output target/reviews/native-performance-new
```

The measurement fails for stale engine/schema identities, failed/incomplete
ordinary workloads, changed inputs/executables during collection, corrupt output,
resume mismatch or an exceeded budget. A deliberately cancelled prefix is a
separately labelled exit-2 sample, never a completed scoring input. Native output,
per-process profiles, a relocated checkpoint and `measurement.json` stay outside
Git. The receipt binds executable, engine source, tools and input hashes.

`--profile NEW_JSON_PATH` on the CLI records command time and JSON encoding time;
source/search commands also expose processed events and report/checkpoint bytes. Existing profile files
are refused without truncation. Command time includes input IO, compilation,
simulation and conversion to a JSON value. Encoding time measures an additional
pretty-JSON pass to a counting sink, excluding stdout IO and a second full buffer.
Measured output bytes match actual stdout, including the trailing newline.
Whole-process CPU/peak residency include startup, ordinary stdout IO and this
opt-in instrumentation. Windows uses process kernel/user times and peak working
set; POSIX uses per-child `wait4` CPU/peak RSS (platform-adjusted units).
Serialized retention bytes describe portable output size, not the live Rust heap;
peak residency supplies the separate process-memory measure.

## Workload budgets

Each bounded measurement has a 30-second wall and CPU budget, a 512 MiB
peak-residency budget, a five-second encoding budget, a 64 MiB report limit
and a 100,000-event limit. The collector times out and reaps a stuck child
after 60 seconds. Compare runs using matching inputs and engine identities.
Resume time includes reconstruction of the retained prefix.
