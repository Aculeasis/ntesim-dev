# Web architecture

Studio runs the [Rust engine](ARCHITECTURE.md) locally through WASM. React and strict TypeScript own presentation, persistence and Worker integration. The [Studio contract](../openspec/specs/studio-application/spec.md) defines user-visible behavior.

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

[The WASM client](../web/src/infrastructure/wasm/client.ts) calls [the live source compiler](../crates/content/src/dsl/source.rs) via `compile_source`. Configuration can succeed when rotation preflight fails. Keep those inspected cards editable and block Run. When inspection fails, show the last valid cards read-only. Use [inspection](../openspec/specs/script-inspection/reference.md) for stats, `weapon_choices` for eligible equipment and `edit_character_build` for source edits. Use canonical IDs when display metadata is missing.

[Draft storage](../web/src/infrastructure/storage/config.ts) handles revisions across tabs. Invalid drafts stay editable and unavailable storage still permits execution. Team list displays [precomputed rows](DEVELOPMENT.md#studio-team-list-generation). Loading a preset previews its script and keeps previous results tied to the executed source. Browsing remains available during a run.

## Studio localization

Write English phrases with [`tr('Run {0}', name)`](../web/src/domain/locale.ts) at render time. Mark literal labels in static tables with `msg` and call `tr` when displaying them. Use `plural(count, 'hit', 'hits')` for counts. Register English labels derived from IDs in `dynamicLabels` when they have no literal in the UI.

Register new replay pools and inspection counters in [resource-label.ts](../web/src/domain/reports/resource-label.ts) using the exact report ID and the English name from the character's skill descriptions. The separate localization check compares these IDs with the Rust sources.

The [header selector](../web/src/app/LanguageSelector.tsx) loads a language on demand and remembers its code locally. Missing entries use English. Use the display catalog for labels and the original catalog for canonical names in scripts. Keep IDs, stored scripts, native diagnostics, transport and exports independent of display language.

For translation work follow [update-localization](../.agents/skills/update-localization/SKILL.md). Translated guides use `docs/CODE.NTE_DSL.md` and an explicit `<a id="options"></a>` line before each translated heading to preserve its English anchor.

## Studio language help

Edit [the DSL reference](NTE_DSL.md) to update Studio help. Vite parses it during development and production builds. Use document anchors for cross-references and relative links to selectable Studio scripts for examples. The build resolves those filenames through [the preset catalog](../presets/studio/index.json) and checks link targets. Changing the reference selects browser checks at checkpoint.

## Run and resume

The [controller](../web/src/infrastructure/worker/controller.ts) starts a [session](../web/src/infrastructure/worker/runner.ts) or schedules [parallel work](../web/src/infrastructure/worker/parallel.ts). Workers transport contiguous seed ranges. In a parallel pool the primary handles the detailed first seed and accepts compact work between ordered commits. Each Worker receives the engine source until initialization succeeds. The controller measures warm chunks to choose a size, shares the last partial round across the pool and bounds uncommitted chunks to twice the pool size. [Rust](ARCHITECTURE.md#research-and-migration) selects the detailed sample by global offset, validates observations and computes the aggregate. Failure reports retain the request and diagnostic outside completed statistics.

Stop terminates Workers and discards undelivered work. Only a stopped, nonempty, incomplete prefix can resume. [Rust](../crates/wasm/src/source_trials/session.rs) clears the old session and verifies the compiled artifact, engine and every retained sample in a fresh Worker. It rebuilds aggregates from the executed source and continues at the next contiguous seed. Active time includes reconstruction and excludes time stopped. Retry starts over.

Check Worker and task identity before accepting messages or fatal errors. Offset, callback and transport errors terminate the Worker and remain failures. Only typed cancellation means Stopped. Trace out-of-order results through `takePrefix` and `drainCompleted` in the parallel scheduler. The Worker also transports structured requests and search checkpoints through `INVOKE`.

The first detailed report remains available for export from Results. The [workspace](../web/src/app/useWorkspaceView.ts) mounts [Replay](../web/src/features/playback/SamplePage.tsx) on first use, including a direct timeline selection. It keeps the model, selected seed and cursor across tab switches within that run. A new run or imported report has a new identity and starts with a fresh cursor. Panel visibility is a separate local preference. [ReplayPanel](../web/src/features/playback/ReplayPanel.tsx) unmounts collapsed content. The log, rotation and player read the event cursor directly. The first visible consumer of a detailed snapshot folds the recorded state once for that cursor.

## Trace a report

For a damage value, identify the [owner rule](mechanics/README.md) and [damage formula](mechanics/shared/damage-and-stat-zones.md#6-implementation-and-verification-boundaries). [Report analysis](../crates/content/src/simulation/analysis.rs) reconciles settled hits with totals. Check overkill, exact DPS and field ownership with `python tools/cargo.py test -p ntesim-content --locked --offline -- report_contributions_reconcile`.

1. Follow [trial selection](../crates/research/src/trials/studio/observe.rs) and [observation encoding](../crates/wasm/src/obs_bin.rs). Trace the [WASM wire contract](../openspec/specs/wasm-transport/reference.md#2-typed-bindings-and-binary-transport) through the client to [trial result assembly](../web/src/infrastructure/worker/trial_result.ts).
2. Compare the [recorded result](../web/src/domain/contracts/report.ts) and its executed source with the selected seed. [Replay](../web/src/domain/replay/model.ts) applies sparse frames and exclusive receipt prefixes, including rewinds and equal-time boundaries. Use absolute event indices, causes and occurrences for [source selection](../web/src/domain/replay/source.ts). A timeline point picks the largest recorded hit in that bucket for the loaded seed. Aggregate points have no unique cause.
3. Download a [failure report](../web/src/features/results/FailureReport.tsx) using the original Rust JSON after matching the execution so wide integers survive. For portable files, follow [report decoding](../web/src/infrastructure/storage/report-codec.ts) and [validation](../web/src/infrastructure/storage/report-validation.ts) against the [container contract](../openspec/specs/studio-application/reference.md#portable-report-container-v1). Restore validated reports without simulating. Keep original PNGs because image processing can strip the attachment.

## Toolchain and build

Follow the [Local Studio setup](../README.md#local-studio) for the first build and the [Runbook](RUNBOOK.md#browser-and-wasm) for native/WASM rebuilds and web checks.

`node tools/web.mjs install` runs `npm ci --ignore-scripts` under `cache/web` with the committed lockfile. If a previous production Service Worker intercepts development, open [the development URL with a fresh query](http://127.0.0.1:5173/?dev). Vite serves a cleanup worker at `/sw.js` to remove that scope's Studio caches and unregister itself.

Serve `.wasm` as `application/wasm` for streaming compilation and debugger URLs. Other MIME types and hosts without streaming use byte loading. HTTP and compilation errors propagate. See [portable distribution](BROWSER_DISTRIBUTION.md) for artwork, notices and offline updates.

## Verification boundaries

Use [check selection](DEVELOPMENT.md#choosing-checks) for integration scope. Rust tests own formulas, event order and statistics. Test presentation risks where they arise.

- Check module imports and source boundaries with `node tools/web.mjs test web/tests/architecture.test.mjs`.
- For selection, replay and file restoration use `node tools/web.mjs test web/tests/studio.test.tsx web/tests/replay.test.mjs web/tests/report-validation.test.mjs`.
- For transport, streaming and cancellation use `node tools/web.mjs test web/tests/wasm_contract.test.mjs web/tests/streaming_trials.test.mjs web/tests/runner_lifecycle.test.mjs`. Build current WASM first as described in the [Runbook](RUNBOOK.md#browser-and-wasm).
