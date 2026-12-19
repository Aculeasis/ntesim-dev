# Design

## Context

See proposal.md for motivation. Detailed source execution already retains reached occurrences, pre-projection native commands, parameter maps and input-time contexts. `dsl::live::Input` is concrete at each yield. Compact simulation deliberately omits detailed receipts. Automatic input windows depend on adjacent source and live choices, so removing observations can advance an otherwise identical input.

## Goals / Non-Goals

**Goals:** Produce a normal runnable `.nte`, preserve exact units and causal behavior, and verify it before writing. Keep new capture, allocation and serialization outside normal source and compact execution.

**Non-Goals:** DSL extensions, rotation optimization, loop discovery, preserving original formatting, Studio integration, or replay guarantees across engine/content revisions.

## Decisions

- Build concrete setup from the parsed configuration and exact evaluator, not projected totals or floating-point presentation stats. Preserve scenario declarations, including periodic damage laws and their seeded sampling.
- Reconstruct reached public actions and state writes from source identities and typed executed parameter maps. Capture evaluated energy thresholds through an export-only input observer, including zero-time gates omitted by the ordinary time ledger. Do not infer public inputs from damage packets. Keep native stages of one held press together; make implicit switches explicit where representable.
- Retain ordinary waits and literal energy thresholds. Remove variable/control statements and fold reached delays into the actual press timing. An export-only alignment pass uses the same executor with a statically dispatched before-input hook to compute additional local delay from the original timestamp. The default hook is a zero-sized no-op, not a runtime recording option. Recompile and run the resulting text without a hook for final verification.
- Compare native command/parameter streams and complete combat reports after narrowly excluding source identity, coordinates and input-time classification. Handle any intentionally changed wait-command identities explicitly; do not discard combat fields to make mismatches pass.
- Reject source-only evaluation/work-limit failures rather than synthesizing a successful rotation or introducing a new failure primitive. Recorded admission failures remain valid debugging outputs with unsuccessful execution status.
- Bound generated source size and execution with existing native limits. Build and verify before `create_new` output. CLI owns file handling; Rust content owns transformation and verification. No WASM, Worker or UI contract changes.

## Risks / Trade-offs

- [Removing a live observation changes a transition] → Align actual press times and independently rerun emitted source; exercise known observation-boundary tests.
- [One public input produces several native commands] → Preserve occurrence grouping and verify the complete concrete command stream.
- [Final input/wait is truncated or a pending press never happens] → Preserve the settled endpoint and refuse any differing termination.
- [Metadata or source-time differences obscure combat comparison] → Use a narrow documented normalization and negative verification tests.
- [Generic hook changes optimized ordinary execution] → Keep no-op specialization allocation-free and compare prepared native throughput before/after.
- [Verification costs multiple single trials] → Confine that cost to the explicit CLI command; avoid iterative whole-rotation correction.
