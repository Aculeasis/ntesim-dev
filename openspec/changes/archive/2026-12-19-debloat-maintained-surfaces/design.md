# Design

## Context

See the proposal for motivation. Rust owns simulation and public report semantics; CLI, WASM, shared JavaScript and Worker expose the legacy operations independently. The retired research game batch is distinct from simple prepared-game seed chunks and authored-source trial sessions.

## Goals / Non-Goals

Keep retained execution and transport unchanged while deleting exclusively owned paths. Do not broaden retirement into structured single-game/program execution, prepared-game chunks used by integration/transport checks, source trials or shared core execution services. No engine mechanics, translation, acquisition/history or disk cleanup changes.

## Decisions

- Remove entry points, models, reexports, implementations and owned example inputs together, rather than retaining deprecated aliases. Test rejection through CLI help/parsing, raw binary/JSON/byte transport, invoke and Worker.
- Move the five direct-hit reference calculations into existing core combat tests, with authored expected numbers and explanatory arithmetic. Delete the production tabular evaluator/reporting types rather than inventing a test framework. Keep independent reference evidence and known formula limitations.
- Delete the composition-only CSV/parser/models; preserve the canonical released registry, recommendation data and actual Studio presets/Team list.
- Replace retired parity cases with complete authored-source reports while retaining structured S1–S5 scenarios, lossless large integers and invoke metadata. Remove batch-input preparation and checkpoint dependencies, not saved receipts.
- Keep current requirements pending until this shared change is archived. At finalization remove fully retired capability owners after synchronizing removal deltas; repair active reference guidance alongside implementation.
- Work items 2–5 are behavior-preserving: merge only artificial file boundaries; consolidate CSS in original cascade order and preserve media behavior; use existing clap declarations as the simplest CLI description source; share preparation only where independent assertions and distinct boundary risks remain intact.

## Risks / Trade-offs

- Hidden dynamic calls → search direct names, raw operation strings, SDK declarations, Worker unions and packaging/checkpoint consumers.
- Independent numerical controls lost with the verifier → keep literal/fraction oracles in core before deleting production machinery.
- Shared helpers accidentally removed → trace all callers; retain `ExecutionLimits`, `CausalPriority`, RNG, clocks and canonical identity.
- Reduced parity signal → compare whole source/game reports in both binary and JSON encodings, not summary-only assertions.
- CSS or parser behavior drift in later items → focused UI/CLI checks and review after each item; no speculative redesign.

## Migration Plan

Callers migrate legacy experiments to authored gameplay `.nte` and existing source research APIs; no automatic conversion is promised. Local builds regenerate native/WASM artifacts. No deployment is part of this change. Git history retains the removed implementation for investigation; raw evidence and historical receipts stay untouched.
