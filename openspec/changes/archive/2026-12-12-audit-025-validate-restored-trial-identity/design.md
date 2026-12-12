# Design

## Context

Requires merged `audit-020-preserve-worker-trial-prefixes`. Re-export a stopped, resumed and failed run from the merged Worker before tightening import checks. Evidence comes from `49f1a8b`.

The import cases in `web/tests/report-import-cases.mjs` use `web/tests/report-trial-cases.mjs` for the Worker fixtures and independent mutations. Run a real three-trial random Mint attack with seed 42. Use `SimulationController` with the controlled Worker from `web/tests/fixtures/controlled_trial_worker.mjs` and this source.

```text
options duration=10 iteration=3 seed=42 crit=random;
mint char lvl=80/80 awakening=0 talent=1,1,1 qte=1 start_energy=0;
target hp=100000000 def=0 resist%=0; active mint;
mint attack; wait(1);
```

Clone the exported success separately for each mutation. Set sample 3's seed to sample 2's, change sample 2 to 800, or attach `failed_trial` from the same script with zero starting energy and `mint burst` instead of `mint attack`. All pass `web/src/infrastructure/storage/report-validation.ts` at this revision. Reversing the samples fails the first-seed check.

`files.ts` imports these bundles and `features/simulation/useSimulation.ts` restores status from `failure` while `features/results/FailureReport.tsx` consumes the attached evidence. A valid execution object alone cannot establish that it belongs to this run.

## Goals / Non-Goals

Validate the saved evidence before applying any editor or result change. Retain all three formats and exact integers. Exclude simulation, recomputation of damage, authentication, new schemas and matching a historical engine to today's installed build.

## Decisions

Keep one validator on the decoded bundle. Match each sample to the request's first seed plus its zero-based position with exact integer operations, respecting the existing wire rules. Keep the aggregate, count and first playback checks. Validate failed execution source, requested range, seed, failure state and shared build identity against the saved evidence wherever present. An attached failed trial requires a nonempty failure, excludes cancellation and must lie beyond published successes. Enforce the producer’s guarantees for new exports. A partial report can also omit unpublished work, so validate the saved range without assuming that every intervening trial is present. Do not require attached execution data for a transport error.

Keep legitimate in-progress exports, cancellation and coherent partial failure. Replace the test fixture that attaches failure to success with a consistent failed prefix. Use independent single-field mutations for negatives. Reject before `loadReport` instead of attempting repairs or sorting.

A restored snapshot exported during progress has no active Worker and retains `cancelled: false`. Use a separate partial display status so re-export preserves that distinction. Only a stopped prefix is eligible for resume.

Compare the saved compiled artifacts and the shared source program, engine and setup fields. Generated commands, sampled incoming damage and replay input digests can differ by seed. An incomplete energy wait can carry `success: true` and `status: "ok"` with `execution_completed: false`. Keep that evidence separate from completed trials.

## Risks / Trade-offs

Overly strict validation can reject an export created during progress → round-trip real Worker results and wide seed strings. For malformed files check that both the current draft and the previous result survive and the Worker remains idle.

## Migration Plan

Land the focused change and its checks together. Revert that unit if the acceptance comparison fails. No data migration or compatibility path is required.

**Luna assignment** — Check available models and start the latest Luna with `fork_turns="none"` and `reasoning_effort="xhigh"`. Read AGENTS.md first. Which identity fields are actually shared by failed and successful evidence? Trace web/src/infrastructure/storage, features/simulation/useSimulation.ts and the Worker export and import fixtures. Return paths, symbols, exceptions and one counterexample. Research only, with bounded tracked searches and no builds, edits or further delegation. The primary agent decides the design and runs all checks.

Use repository fixtures and the reproducible inputs described here. No game client access, gameplay sessions, video or manual calibration.
