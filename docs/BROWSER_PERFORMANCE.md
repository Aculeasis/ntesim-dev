# Production browser checks

## Reproduce

Install Chrome and point `NTESIM_PLAYWRIGHT_MODULE` to the absolute path of `cache/browser-tools/node_modules/playwright/index.mjs` after installing Playwright. [Local configuration](DEVELOPMENT.md#local-configuration) describes environment files. Override Chrome with `NTESIM_BROWSER_CHANNEL` and the output directory with `NTESIM_BROWSER_OUTPUT`.

```sh
python tools/check.py -- npm install --prefix cache/browser-tools --ignore-scripts --no-audit --no-fund playwright@1.58.2
python tools/cargo.py build -p ntesim-wasm --release --target wasm32-unknown-unknown --locked --offline
node tools/web.mjs build
node tools/web.mjs verify-trials --browser
```

The [driver](../tools/browser_acceptance.mjs) records browser versions, CPU affinity, workload, tool, asset and WASM identities. It tests [navigation and accessibility](../tools/browser_workspace.mjs), [continuation and search](../tools/browser_runs.mjs), comparison history, broken inputs, storage failures and [offline upgrades](../tools/browser_offline.mjs). Include new driver modules in receipt hashes and `tools/web.mjs` format targets. Without `--browser` the launcher runs [Worker calibration](BROWSER_CALIBRATION.md).

## Measurement boundaries and budgets

[Workloads](../tools/browser_workloads.mjs) include UI Run through rendering. Exact comparison and bounded search use the production Worker. Search resumes two candidates and two seeds in a new Worker after two trials.

| Metric | Limit and interpretation |
| --- | --- |
| Wall and CPU | 30 s each. CPU covers the Chrome process tree. Stop latency ends when Stopped appears. Resume includes prefix reconstruction and excludes idle time. |
| Retained memory | 512 MiB after V8 collection. Includes page and Worker JS heaps, backing stores and live WASM buffers. Process RSS and peak usage are outside this measure. |
| Serialized output | 64 MiB. A separate JSON pass measures encoding. Main-thread `postMessage` time is recorded separately. |
| Events | 100,000. Search also caps each run at 10,000 and receipts at 32 MiB. |

Run `python tools/check.py -- node tools/browser_acceptance.mjs --clock-performance` for eight trials each of the control, ordinary Ultimate and continuing Hotori workloads. Compare the same absolute 120-second prefix and the full endpoint, including event mix, report sizes, timer metadata and 30 seeks. For `--clock-baseline` retain the previous site, matching WASM and hash manifest before rebuilding.
