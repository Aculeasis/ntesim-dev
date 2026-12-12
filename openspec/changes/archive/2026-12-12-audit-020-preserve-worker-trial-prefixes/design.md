# Design

## Context

No prerequisite change. Evidence comes from `49f1a8b`.

Use `web/tests/streaming_trials.test.mjs` and its controlled Worker fixture with four Workers. Change the initial Mint source to 51 trials from seed 42. Hold the request at offset 1. After publishing seed 42, deliver a later successful chunk after the next flush interval. Stop on the next partial callback or after observing that chunk drain. A real Worker run published `[42, 45]` and `resume_source_trials` rejected it with `retained sample mismatch`. The later seed varies by schedule.

`parallel.ts::drainCompleted` singles out offset zero, then splices in arrival order. Only the final sample list is sorted. Rust checks membership and duplicates in `Collector::add_observations`. Resume in `crates/wasm/src/source_trials.rs` reconstructs consecutive offsets and compares every sample.

## Goals / Non-Goals

Preserve concurrent progress, transport cancellation, elapsed-time accounting and the existing binary and JSON payloads. Keep Rust validation strict. No persisted draft changes.

## Decisions

Buffer completed chunks by start offset and track the next uncommitted offset. Send only adjacent ranges to the aggregation Worker, in order. Validate each response’s expected count, sample seeds and failed seed before use. Advance samples and the matching aggregate together after acknowledgement. Preserve the first detailed execution, immutable earlier updates and the pipeline cap including buffered ranges. Sorting samples alone leaves aggregate rows and holes unresolved.

Stop dispatch on a known simulation failure while allowing outstanding earlier offsets to settle. Commit successes preceding the earliest failure, including the successful part of a failing chunk. Surface the corresponding detailed failure once and discard later work. Retain immediate transport-error and user cancellation paths. Check the current task after awaits. Keep computed progress separate from resumable results.

`wasm-transport/reference.md` section 4 specifies earliest failed seed. The reordered-failure test currently accepts trials 2 through 7 even when trial 1 also fails. Replace that expectation, preserving the held-first progress and bounded-work checks.

## Risks / Trade-offs

Backpressure can deadlock if capacity is released only after dispatch → make completion drain independent of new work, bound held chunks and release waiters on cancellation. Force delivery with fixture barriers and a controlled flush boundary. Compare one and four Workers on identical seeds, excluding only progress cadence and wall timing.

## Migration Plan

At the integration milestone use [the paired timing procedure](#paired-timing) with matched builds and idle agents. Preserve the release baseline before rebuilding. Compare completed work before interpreting timing.

Land the focused change and its checks together. Revert that unit if the acceptance comparison fails. No data migration or compatibility path is required.

**Luna assignment** — Check available models and start the latest Luna with `fork_turns="none"` and `reasoning_effort="xhigh"`. Read AGENTS.md first. Trace stop, stale replies and failed chunk ownership across web/src/infrastructure/worker, wasm source_trials and controlled_trial_worker.mjs. Where can a buffered response reach a replacement task? Return paths, symbols, exceptions and one counterexample. Research only, with bounded tracked searches and no builds, edits or further delegation. The primary agent decides the design and runs all checks.

Use repository fixtures and the reproducible inputs described here. No game client access, gameplay sessions, video or manual calibration.

## Paired timing

Use the [throughput guide](../../../../docs/DEVELOPMENT.md#opt-in-throughput-measurements) and run `tools/throughput.py workers` once per sample with `--workers 4 --count 1000 --repetitions 1`. Run each driver from its matching source tree. The original audit guide is at `../../../../docs/architecture-audit/timing.md` in checkouts with the audit notes.

The comparison used the release WASM and bindings from `62b9bd3` with its original Worker controller (A) and the revised controller (B). Both used the same engine, driver, authored source bytes, four logical CPUs and four Studio Workers. A preliminary export normalized line endings and failed engine identity verification. It was excluded before measurement and replaced with a byte-preserving copy.

Each scenario used one warmup per build, two A/A pairs and four ABBA blocks. Every run completed seeds 42 through 1041. Samples and aggregate rows matched exactly in order, excluding elapsed time and trials per second. Progress and update cadence varied.

| Scenario | Trials | Damage | Hits | Events |
| --- | ---: | ---: | ---: | ---: |
| Zankou Insight | 1,000 | 6,109,194,153 | 925,000 | 4,652,000 |
| Nanally Blossom | 1,000 | 3,667,527,693 | 1,230,000 | 5,308,000 |

The primary metric was Worker end-to-end `wall_ms`. Paired changes use 100 × (B / A − 1). The brackets show the interquartile range across eight adjacent pairs.

| Scenario | Wall median [IQR] | AB median | BA median | Process CPU median [IQR] |
| --- | ---: | ---: | ---: | ---: |
| Zankou Insight | +0.26% [−0.39%, +1.17%] | +0.20% | +0.54% | +0.51% [−0.33%, +0.97%] |
| Nanally Blossom | −0.82% [−1.69%, +0.44%] | +0.15% | −1.13% | −0.26% [−2.58%, +0.78%] |

No repeatable substantial slowdown appeared. Small differences are inconclusive. A/A wall changes reached 4.60% and 3.49% respectively, and the Nanally block means drifted from −5.68% toward zero. The controlled Mint test separately reproduced the old publication of seeds 42 and 45 while 43 was missing.
