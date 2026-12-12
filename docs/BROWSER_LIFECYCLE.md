# Browser trial lifecycle

The [application contract](../openspec/specs/studio-application/reference.md) owns acceptance;
[ADR 0021](decisions/0021-browser-trial-prefix-resume.md) records continuation.
The Worker transports the shared Rust live executor and trial collector.

Trace a delayed chunk through `takePrefix` and `drainCompleted` in
[parallel.ts](../web/src/infrastructure/worker/parallel.ts). Only adjacent
offsets can advance the prefix. Check the first failure before publishing any
later completion. [The WASM session](../crates/wasm/src/source_trials/session.rs)
owns the collector and publishes a resumed session after prefix verification.
[The controller](../web/src/infrastructure/worker/controller.ts) checks Worker
and task identity. [useSimulation](../web/src/features/simulation/useSimulation.ts)
keeps the executed source and retained result together.
Run `node tools/web.mjs test web/tests/streaming_trials.test.mjs web/tests/runner_lifecycle.test.mjs`
for transport, cancellation and retry. For a malformed row after an accepted
prefix, run `python tools/cargo.py test -p ntesim-wasm --locked --offline -- chunks_preserve_native_live_reports_seeds_statistics_and_admission_failures`.

[useWorkspaceView](../web/src/app/useWorkspaceView.ts) controls tabs, keyboard
shortcuts and floating controls. Draft persistence stays with the editor.
[studio.css](../web/src/styles/studio.css) orders feature styles and layout
overrides. Keep the cascade order when changing the workspace or replay view.

Stop terminates the Worker immediately. Only delivered completed samples remain
available; an in-flight seed and undelivered completed work are discarded. The
retained result remains partial, exportable and bound to its executed source.
Resume is available for a stopped, nonempty incomplete prefix. It does not use
the editor draft, and it does not turn failed trials into resumable executions.

Resume loads a fresh Worker and asks Rust to validate the exact compiled artifact
against current engine/content/source identities. Rust reruns each retained seed,
checks eligibility and every retained sample field, and rebuilds all aggregates
from the reproduced native reports. It publishes the new session only after the
entire prefix matches. A rejected restore clears any older prepared session.
The returned result retains that validated compiled artifact, including source
limits. New work starts at the next contiguous seed. Prefix samples appear exactly once;
changing seed chunk boundaries does not change samples or native statistics.

Reconstruction costs CPU proportional to the retained trials; repeated small
stops can repeat that cost. Elapsed active wall time includes reconstruction and
subsequent work, added to the retained run time; time spent stopped is excluded.
This is trial-batch continuation, not an in-progress combat checkpoint. Each
seed still executes the complete authored live rotation with continuing state
within that seed. Native input-boundary continuation remains separately owned by
[native lifecycle](NATIVE_LIFECYCLE.md).

Task IDs reject obsolete responses, and Worker instance guards reject late fatal
errors and responses from replaced transports. Callback/offset/transport errors
terminate the Worker and remain visible failures. Only explicit cancellation
uses the cancellation error type; diagnostic prose containing "cancelled" cannot
change a failure into Stopped. The next request creates a fresh Worker.

The Rust WASM adapter tests verify prefix reconstruction, changed identities,
sample corruption, invalid prefixes and seed-chunk equality. Actual Worker tests
retain native aggregate/report agreement, Stop/resume/retry and visible failures;
controller tests cover stale transports and callback/offset recovery. Actual
production browser measurements, accessibility and offline acceptance are in
[browser performance](BROWSER_PERFORMANCE.md).
