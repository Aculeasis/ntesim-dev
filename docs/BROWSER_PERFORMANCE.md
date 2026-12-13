# Browser performance and application acceptance

Browser acceptance uses the production Studio and its actual bundled
Worker/WASM at a directory prefix. [Lifecycle](BROWSER_LIFECYCLE.md) owns Stop,
delivered prefixes and continuation; the [application contract](../openspec/specs/studio-application/reference.md)
owns input, accessibility and offline requirements. Accepted portable
distribution/release has its own [artifact workflow](BROWSER_DISTRIBUTION.md).

## Reproduce

Use installed Chrome and a separate Playwright installation. If needed, install Playwright under the ignored cache with `python tools/check.py -- npm install --prefix cache/browser-tools --ignore-scripts --no-audit --no-fund playwright@1.58.2`. Its entry point is `cache/browser-tools/node_modules/playwright/index.mjs`. The receipt records the actual versions.
Set `NTESIM_PLAYWRIGHT_MODULE` in your environment to the absolute path of the Playwright entry point (or use the explicit environment-file runner documented in
[local configuration](DEVELOPMENT.md#local-configuration)). Then build current artifacts:

```powershell
python tools/cargo.py build -p ntesim-wasm --release --target wasm32-unknown-unknown --locked --offline
python tools/check.py -- node tools/web.mjs build
node tools/web.mjs verify-trials --browser
```

The launcher enforces the shared four-CPU affinity through `tools/cpu_limit.py`.
`NTESIM_BROWSER_CHANNEL` optionally selects another installed Chromium channel;
Chrome is the recorded default. `NTESIM_BROWSER_OUTPUT` optionally selects an output directory.
[The driver](../tools/browser_acceptance.mjs) owns prerequisites, receipt status and cleanup.
[Clock and throughput workloads](../tools/browser_workloads.mjs) use the measured page.
Ordinary acceptance then checks [workspace and navigation](../tools/browser_workspace.mjs),
[trial continuation and candidate search](../tools/browser_runs.mjs) and
[offline upgrades and degraded startup](../tools/browser_offline.mjs).
When adding a driver module, include it in both the receipt tool hashes and the format targets in `tools/web.mjs`.

The tool replaces the summary with a nonpassing running receipt before loading the browser, records
failures, and closes its browser and local server. No public deployment occurs.

The receipt binds the current Rust source identity, WASM bytes, every production
asset, measurement tools, source workloads, browser/runtime versions and CPU
affinity. Stale WASM, changed build assets, failed/incomplete workloads and budget
failures reject. Screenshots and raw measurements stay outside Git. The existing
`verify-trials` mode without `--browser` remains the Node Worker calibration check.

Include actual browser acceptance in a checkpoint by passing
`--extra-checks` with this literal command array:

```json
[["node", "tools/web.mjs", "verify-trials", "--browser"]]
```

Then run `python tools/checkpoint.py run --extra-checks browser-checks.json`
with `NTESIM_PLAYWRIGHT_MODULE` set. The ordinary checkpoint still retains the
complete current-artifact native/WASM/Worker parity and web regression boundary.

## Measurement boundaries and budgets

Ordinary workloads include real UI Run, Worker loading/execution, streamed
messages and completed rendering. Studio checks baseline selection, stored pairs, script changes, switching sides and history search. The separate exact comparison workload measures retrieval of the native JSON receipt through the production Worker. The bounded native search runs through `INVOKE`
in the actual production Worker: two authored refinements, two seeds, a two-trial
checkpoint and continuation in a fresh Worker. Rust owns eligibility, budgets,
ranking and checkpoint verification. This transport does not add a search UI.

Browser CPU is the change in Chrome's cumulative CPU time across its own process
tree. Retained memory is measured after explicit V8 collection in the page and
Worker: used JS heap, backing stores and queried live `WebAssembly.Memory`
buffers. Their conservative sum is not process RSS or peak residency; it does
not measure every native browser allocation. Worker JSON bytes and encoding time
come from an extra measured encoding pass on received messages; they do not
isolate structured-clone cost. Main-to-Worker synchronous `postMessage` time is
recorded separately. Compact UI retention bytes and exact native report/checkpoint
text bytes have separate fields.

Each measured workload must finish within 30 seconds wall and browser CPU,
retain at most 512 MiB of measured JS/WASM memory, and serialize at most 64 MiB.
Ordinary workloads process at most 100,000 events. Search additionally retains
the native authored 10,000 events/run, 100,000 total events and 32 MiB receipt
budgets. These are explicit practical host budgets, not automatically calibrated
thresholds or guarantees for arbitrary iterations, source, hardware or horizons.
Stop latency is measured from the available Stop control to the visible stopped
state. Resume active time includes reconstruction; stopped idle time is excluded.

## Application checks

The browser checks cover keyboard navigation and playback, responsive views,
invalid imports and drafts, inaccessible storage and corrupt WASM. The Service
Worker tests cache installation and staged updates, preservation of unrelated
caches, offline reload and actual offline Worker execution. The portable
archive includes the artwork and dependency notices described in
[browser distribution](BROWSER_DISTRIBUTION.md).

The relative-combat-clock acceptance also uses `node tools/browser_acceptance.mjs --clock-performance` through the shared check runner. It measures a no-Ultimate control, ordinary multi-character Ultimates and continuing Hotori, with eight trials each. Each receipt retains source hashes, actual packet/trace mix through the matching absolute120-second prefix and the complete endpoint, raw/compact/compressed report sizes, timer/buff metadata counts and30 absolute seeks. This separates additional or suppressed combat work from elapsed-clock bookkeeping rather than interpreting every timing difference as overhead.

For the before measurement, retain the existing production site, matching WASM and hash-bearing artifact manifest before rebuilding. `--clock-baseline` runs those archived production assets and records their original engine identity and report fields only inside the measurement boundary. It does not import obsolete reports into the current application. Raw measurements and screenshots stay ignored; the ordinary current browser acceptance remains required for delivery.
