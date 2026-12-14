# Web architecture

Studio runs the [Rust engine](ARCHITECTURE.md) locally through WASM. React and strict TypeScript own presentation, persistence and Worker integration. The [Studio contract](../openspec/specs/studio-application/reference.md) defines user-visible behavior. See the [browser decision](decisions/0002-react-static-browser.md) for the choice of React and static hosting.

## Module boundaries

Compose features in the app. Keep imports acyclic and domain code independent of React, features and infrastructure. Infrastructure has no feature or component dependencies. Use typed contracts at each boundary and guard unknown payloads.

| Directory | Responsibility |
| --- | --- |
| `web/src/app` | Entry point, tabs and feature composition |
| `web/src/features/editor` | Config editing, diagnostics and name search |
| `web/src/features/team` | Compiled team, equipment and stat cards |
| `web/src/features/results` | Completed-trial charts and research metadata |
| `web/src/features/playback` | Replay controls, event log and recorded state |
| `web/src/features/simulation` | Run status, streaming snapshots and cancellation |
| `web/src/features/settings`, `import-export` | Settings and file dialogs |
| `web/src/components` | Reusable presentation components and charts |
| `web/src/domain` | Presentation contracts and existing report/replay adapters; no DSL or stat compiler |
| `web/src/infrastructure` | generated WASM bindings, binary transport, Worker protocol and local persistence |
| `web/src/generated` | Display catalogs, labels, messages and prepared presets |
| `web/src/styles` | Small CSS modules preserving the existing cascade |

For a new source-location display, reuse [SourceView](../web/src/components/ui/SourceView.tsx) and the shared `textareaRange` conversion. Both the editor and replay use it for normalized line endings. Use `ReferenceLink` for guide buttons. The editor provides the navigation context. Keep the damage interval type with replay events and selection messages in playback. Components consume presentation contracts without importing features or transport.

## Edit a script

[The WASM client](../web/src/infrastructure/wasm/client.ts) calls [the Rust compiler](../crates/content/src/dsl/compiler.rs). Configuration can succeed when rotation preflight fails. Keep those inspected cards editable and block Run. When inspection fails, show the last valid cards read-only. Use [inspection](../openspec/specs/script-inspection/reference.md) for stats, `weapon_choices` for eligible equipment and `edit_character_build` for source edits. Use canonical IDs when display metadata is missing.

[Draft storage](../web/src/infrastructure/storage/config.ts) handles revisions across tabs. Invalid drafts stay editable and unavailable storage still permits execution. Team list displays [precomputed rows](DEVELOPMENT.md#studio-team-list-generation). Loading a preset previews its script and keeps previous results tied to the executed source. Browsing remains available during a run.

## Studio language help

Edit [the DSL reference](NTE_DSL.md) to update Studio help. Vite parses it during development and production builds. Use document anchors for cross-references and relative links to selectable Studio scripts for examples. The build resolves those filenames through [the preset catalog](../presets/studio/index.json) and checks link targets. Changing the reference selects browser checks at checkpoint.

## Run and resume

The [controller](../web/src/infrastructure/worker/controller.ts) starts a [session](../web/src/infrastructure/worker/runner.ts) or schedules [parallel work](../web/src/infrastructure/worker/parallel.ts). Workers transport contiguous seed ranges. In a parallel pool the primary handles the detailed first seed and accepts compact work between ordered commits. Each Worker receives the engine source until initialization succeeds. The controller measures warm chunks to choose a size, shares the last partial round across the pool and bounds uncommitted chunks to twice the pool size. [Rust](ARCHITECTURE.md#research-and-migration) selects the detailed sample by global offset, validates observations and computes the aggregate. Failure reports retain the request and diagnostic outside completed statistics.

[Stop and resume](BROWSER_LIFECYCLE.md) preserve delivered results. Stop terminates Workers. Resume reconstructs and verifies the prefix in Rust in a fresh instance. Retry starts a new run. The Worker also transports structured requests and exact search checkpoints through `INVOKE`.

The first detailed report remains available for export from Results. The [workspace](../web/src/app/useWorkspaceView.ts) mounts [Replay](../web/src/features/playback/SamplePage.tsx) on first use, including a direct timeline selection. It keeps the model, selected seed and cursor across tab switches within that run. A new run or imported report has a new identity and starts with a fresh cursor. Panel visibility is a separate local preference. [ReplayPanel](../web/src/features/playback/ReplayPanel.tsx) unmounts collapsed content. The log, rotation and player read the event cursor directly. The first visible consumer of a detailed snapshot folds the recorded state once for that cursor.

## Trace a report

For a damage value, identify the [owner rule](mechanics/README.md) and [damage formula](mechanics/shared/damage-and-stat-zones.md#6-implementation-and-verification-boundaries). [Report analysis](../crates/content/src/simulation/analysis.rs) reconciles settled hits with totals. Check overkill, exact DPS and field ownership with `python tools/cargo.py test -p ntesim-content --locked --offline -- report_contributions_reconcile`.

1. Follow [trial selection](../crates/research/src/trials/studio/observe.rs) and [observation encoding](../crates/wasm/src/obs_bin.rs). Trace the [WASM wire contract](../openspec/specs/wasm-transport/reference.md#2-typed-bindings-and-binary-transport) through the client to [trial result assembly](../web/src/infrastructure/worker/trial_result.ts).
2. Compare the [recorded result](../web/src/domain/contracts/report.ts) and its executed source with the selected seed. [Replay](../web/src/domain/replay/model.ts) applies sparse frames and exclusive receipt prefixes, including rewinds and equal-time boundaries. Use absolute event indices, causes and occurrences for [source selection](../web/src/domain/replay/source.ts). A timeline point picks the largest recorded hit in that bucket for the loaded seed. Aggregate points have no unique cause.
3. Download a [failure report](../web/src/features/results/FailureReport.tsx) using the original Rust JSON after matching the execution so wide integers survive. For portable files, follow [report decoding](../web/src/infrastructure/storage/report-codec.ts) and [validation](../web/src/infrastructure/storage/report-validation.ts) against the [container contract](../openspec/specs/studio-application/reference.md#portable-report-container-v1). Restore validated reports without simulating. Keep original PNGs because image processing can strip the attachment.

## Toolchain and build

Follow the [Local Studio setup](../README.md#local-studio) for the first build and the [Runbook](RUNBOOK.md#browser-and-wasm) for native/WASM rebuilds and web checks.

`install` copies the committed manifest/lock into `cache/web` and runs `npm ci --ignore-scripts`. Integrity hashes and versions come from `web/package-lock.json`. Dependencies and npm/Vite caches stay in `cache/`; the launcher resolves them without another `node_modules` directory. The runtime test configuration resolves React's JavaScript exports; strict checking resolves its declarations. `dev` serves localhost:5173. `test` first makes a fresh production build for the offline manifest regression.

Vite serves development responses with `Cache-Control: no-store`. If a production build previously used the same address, its Service Worker can still intercept the first visit. Open [the development URL with a fresh query](http://127.0.0.1:5173/?dev) to bypass the cached entry. Vite answers the browser's `/sw.js` update check with a script that unregisters itself and removes only Studio offline caches for that scope. Subsequent reloads require the server.

The editor and Worker share the pointer-free client and NTE wire v1 decoder described in the [WASM contract](../openspec/specs/wasm-transport/reference.md#2-typed-bindings-and-binary-transport). Generated glue owns WASM memory; full batch reports preserve exact integers and provenance.

Serve `.wasm` with `Content-Type: application/wasm`. The editor and Worker instantiate the fetched Response with `WebAssembly.instantiateStreaming`, preserving the asset URL for browser debuggers. Hosts with other MIME types or runtimes without streaming fall back to bytes; those loads may retain Firefox's synthetic WASM URL and its source-map warning. HTTP and compilation failures remain visible.

Studio reads the checked-in [display catalog](../web/src/generated/catalog.json) and [localized names](../web/src/generated/names.json). Builds/tests require no game installation, upstream checkout or acquisition tools. [Portable distribution](BROWSER_DISTRIBUTION.md) ships identity illustrations and original SVG icons; source-site descriptions and acquisition evidence remain excluded. The typed UI artwork map resolves canonical display IDs to bundled files without reconstructing mechanics.

[Portable distribution](BROWSER_DISTRIBUTION.md) covers the Service Worker, release identity, licensing and ZIP verification. [Browser performance](BROWSER_PERFORMANCE.md) describes production measurements.

## Verification boundaries

Use [check selection](DEVELOPMENT.md#choosing-checks) for integration scope. Rust tests own formulas, event order and statistics. Test presentation risks where they arise.

- Check module imports and source boundaries with `node tools/web.mjs test web/tests/architecture.test.mjs`.
- For selection, replay and file restoration use `node tools/web.mjs test web/tests/studio.test.tsx web/tests/replay.test.mjs web/tests/report-validation.test.mjs`.
- For transport, streaming and cancellation use `node tools/web.mjs test web/tests/wasm_contract.test.mjs web/tests/streaming_trials.test.mjs`. Build current WASM first as described in the [Runbook](RUNBOOK.md#browser-and-wasm).
