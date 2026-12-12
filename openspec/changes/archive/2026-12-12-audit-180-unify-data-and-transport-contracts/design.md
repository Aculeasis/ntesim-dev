# Design

## Context

Input and report meanings cross source parsing, native data, execution, observations and presentation. For example, timeline sizing and metric construction cross `crates/content/src/simulation/runtime/batch.rs`, `crates/research/src/trials/studio/{observe,mod}.rs`, WASM observation encoding and Studio consumers. A review of one serializer cannot find every independent projection.

## Goals / Non-Goals

Each contract family has an authoritative definition, an explicit projection for each genuinely different view and a check at its consumers. Keep existing accepted formats and semantics, including public JS interfaces and exports. Rust owns mechanics. Preserve independent wire validation and independent numerical oracles.

## Decisions

Enumerate contracts from both ends. From exposed commands, data schemas, serde models, binary codecs, Worker messages, TypeScript declarations, importers, exporters and visible reports, trace producer, transformation and last use. Reverse the trace from consumers to catch implied defaults and fall-through labels. Include omitted fields, nullability, exact units, signedness, integer width, overflow, order, identity cardinality, error and completion conventions. Group fields that follow the same route. Treat generated assets through their maintained sources.

Keep an existing typed Rust definition as the source for domain meaning. Share conversions where the same value crosses several adapters. Define explicit distinctions for authored versus derived values, absolute versus relative time, valid zero versus unavailable, generic versus source-bound APIs and detailed versus compact evidence. Consolidate common observation construction without allocating full reports for compact trials. Share maintained TypeScript declarations where wire shapes agree. Use exhaustive consumers and independent boundary fixtures for cross-language coverage. Evaluate existing generation mechanisms before introducing machinery.

Probe one-to-many joins, wide integers and exact fractions, action and owner identity, timing buckets, aggregates and incomplete results across each route. Follow `crates/wasm/js/ntesim.d.ts` through real JS and `web/src/domain/contracts/` to storage and rendering. Treat type mismatches as evidence to inspect. Do not silently narrow accepted values or invent a new wire schema. Distinguish explicit trust-boundary checks from competing product rules.

## Risks / Trade-offs

Round trips can agree on the same error. Use independent source facts and hand-derived receipts as controls. Preserve detailed validation even when compact execution supplies trusted totals. Keep unsupported results distinct from absent display fields.

## Migration Plan

Use `docs/architecture-audit/README.md` and `docs/architecture-audit/scope.md` from the repository root. Start from the current tree. No prerequisite or prior audit receipt is required. The selected `tasks.md` owns progress across contexts. Examples are probes. Discover, implement and verify every applicable family within this change.

Migrate one complete producer-to-consumer family at a time with all its adapters. Compare same-input native and WASM results and a stored round trip before closing each family. Revert the affected group on unexpected drift. Update references at their owning boundaries.

**Luna assignment** — Start the latest available Luna with `fork_turns="none"` and `reasoning_effort="xhigh"`. Partition by input, execution, observations and output. Which consumer redefines a field, variant or key? Trace forward and reverse, including binary versus JSON and native versus browser. Identify contract differences to preserve. Return bounded path and symbol evidence, missed consumers and a counterexample. Research only. The primary agent decides, edits and runs checks.
