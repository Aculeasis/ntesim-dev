# Design

## Context

No prerequisite change. Evidence comes from `49f1a8b`.

Run `python tools/cargo.py run -p ntesim-cli --locked --offline -- run-script presets/studio/baicang-scorch.nte`. Seed 42, command 93 emits both `GA_Daffodill_QTE` and `GA_Daffodill_Melee`. Daffodill has three support dispatches and three Other casts. Full QTE/Other counts are 2/4 and compact counts 4/2. In `zankou-blackbird.nte` both give 11 QTEs against eight. Replay assigns both #93 events role Other.

In `crates/research/src/trials/studio/tests.rs`, prepare each selectable index entry and compare `run_sample` plus `observe` with `run_batch` plus `observe_batch` on 42, 43 and 12345. Across 81 trials, 12,192 invocation spends had unique (command, recipient, ability) triples and one matching category. Sixty command-only lookups were ambiguous. The affected presets were Baicang Scorch, Zankou Blackbird, Zankou Break, Blackbird Nova and Aurelia Nova. Both paths agreed with individual rounded hit totals.

## Goals / Non-Goals

Fix admitted categories and playback markers only. Keep the grouped ledger, serialized fields, damage attribution, player controls, autonomous actions, trace order, quality and failure handling. Do not treat a hit as proof of admission.

## Decisions

Keep `simulation/report_actions.rs` as category owner. For detailed observations index ledger occurrences by command, actor and ability. Count each `invoke_ability` spend once, using its own metadata. Never select by grouped row order. Match control suppression to the actual bound invocation. Preserve utility exclusions and player receipts counted once. Retain multiplicity even for repeated categories. Reject unresolved conflicting metadata instead of guessing. The sampled key is a lookup key with no guarantee of global uniqueness.

For compact trials retain the category and actor at `admission.rs::finish_admission` through the existing rollback-aware admission buffer. Preserve the invocation versus utility distinction and player binding. Eliminate the command-only first-wins map in `runtime/batch.rs`. Avoid cloning detailed metadata per hit. In `web/src/domain/replay/events.ts` resolve admitted roles using the same receipt coordinates. Check `reports/energy.ts` for conflicting last-wins joins. Share the existing Rust input vocabulary in TS request and receipt contracts and make labels exhaustive. A plain Mint jump already renders Jump from its trace.

## Risks / Trade-offs

Full/compact agreement can hide equal errors → compare support dispatches per owner independently and verify complementary Other counts. Inspect RotationLanes markers, EnergyPanels means, exported and restored results. Damage share stays hit-based, including overkill. Retain cancellations, multi-target trains and automatic effects.

## Migration Plan

At the integration milestone use the [throughput guide](../../../../docs/DEVELOPMENT.md#opt-in-throughput-measurements) with matched builds and idle agents. Preserve the release baseline before rebuilding. Compare completed work before interpreting timing. The paired timing procedure is at `../../../../docs/architecture-audit/timing.md` in checkouts with the audit notes.

Land the focused change and its checks together. Revert that unit if the acceptance comparison fails. No data migration or compatibility path is required.

**Luna assignment** — Check available models and start the latest Luna with `fork_turns="none"` and `reasoning_effort="xhigh"`. Read AGENTS.md first. List readers of action_metadata_ledger, input controls and compact admissions from Rust through WASM, replay, storage and exports. Which can still collapse two abilities at one switch? Return paths, symbols, exceptions and one counterexample. Research only, with bounded tracked searches and no builds, edits or further delegation. The primary agent decides the design and runs all checks.

Use repository fixtures and the reproducible inputs described here. No game client access, gameplay sessions, video or manual calibration.

## Implementation and verification

The compact buffer holds one actor and category for each independent invocation. The player input route identifies its own invocation explicitly and keeps the previous authored behavior for Hotori. Compact execution no longer needs spend traces. Detailed counts consume each matching control binding once. Arc carries its identity, while a Special can have one direct ability or only a mode change. Conflicting categories or an ambiguous Special fail observation.

Energy validation resolves each spend by command, recipient and ability, checks multiplicity against the grouped ledger and hands the resolved actions to playback. The lookup is rebuilt from the report on import. Binary Worker aggregation and JSON aggregation both yielded Daffodill means of three QTEs and three Other casts for Baicang Scorch at seeds 42 and 43. Export and restore preserved the means and damage breakdown.

All 27 selectable presets completed at seeds 42, 43 and 12345. Both observation paths matched each other and the per-owner support dispatch counts. Compared with `ce7f83e`, only QTE and Other counts changed in the five presets identified above. Detailed execution hashes excluding the engine fingerprint matched across all 81 runs, including RNG, clocks, event order and individual hits. The runs settled 69,210 hits and 226,990 events for 363,441,002 rounded damage.

## Paired release measurements

The native `tools/throughput.py` driver compared the verified release reference from `ce7f83e` (A) with the revised engine (B) on Rust 1.98.1. Each process used the same source bytes, one worker, four logical CPUs and seeds 42 through 241. Each scenario had one warmup per build, two A/A pairs and four ABBA blocks. Separate detailed oracle runs on seeds 42 through 44 matched mechanics hashes and rounded hits.

| Scenario | Completed per run | Damage | Hits | Events |
| --- | ---: | ---: | ---: | ---: |
| Zankou Insight | 200 | 1,223,260,532 | 185,000 | 930,400 |
| Nanally Blossom | 200 | 734,034,072 | 246,000 | 1,061,600 |
| Baicang Scorch | 200 | 469,025,820 | 120,200 | 437,327 |

Ordered samples matched. Apart from timing, the only aggregate differences were Daffodill's Baicang Scorch QTE and Other statistics. Their means changed from 3.99 and 2.01 to 3 and 3.

The primary metric was `execution_ns`. Each cell gives the median percentage change, 100 × (B / A − 1). Brackets show the interquartile range across eight adjacent pairs.

| Scenario | Execution | AB | BA | Process wall | Process CPU |
| --- | ---: | ---: | ---: | ---: | ---: |
| Zankou Insight | +3.84 [1.19, 4.25] | +2.74 | +4.07 | +3.82 [0.93, 4.30] | +4.09 [0.88, 4.26] |
| Nanally Blossom | +0.51 [−0.58, 3.01] | +1.29 | +0.34 | +0.32 [−0.76, 2.83] | +0.34 [−0.71, 3.04] |
| Baicang Scorch | −0.42 [−1.69, 0.20] | +0.22 | −1.99 | −0.53 [−1.33, −0.01] | −0.46 [−1.55, 0.01] |

Zankou Insight was modestly slower in both orders. No scenario reached the guide's 10% investigation signal. The direction for Baicang Scorch is inconclusive given opposite order effects and A/A shifts of −8.70% and −5.49%. Median paired changes for collection ranged from −0.82% to +3.47% and for snapshots from −0.37% to +3.83%. Each phase took less than 6 ms at the median.
