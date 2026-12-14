# Native CLI performance

Build the CLI, then choose a new output directory.

```sh
python tools/cargo.py build -p ntesim-cli --locked --offline
python tools/check.py -- python tools/benchmark_native_wasm.py --native-only --iterations 3 --output cache/native-performance
```

The [harness](../tools/native_benchmark.py) records identities, stdout, profiles and `measurement.json` for continuing recipes, search and [cancellation](RUNBOOK.md#cancellation-and-resume). It compares resumed output with uninterrupted execution. The cancelled prefix is an expected exit 2. Use [throughput](THROUGHPUT.md) for prepared execution.

Per process allow 30 s each for wall and CPU time, 512 MiB peak residency, 5 s encoding, 64 MiB report and 100,000 events. The collector kills stalled children after 60 s.

CLI `--profile NEW_JSON_PATH` records command time including input and compilation. Encoding uses a separate counting pass including the final newline and excluding stdout I/O. Process CPU and peak memory include startup, instrumentation and output. Serialized byte counts measure retained output size.
