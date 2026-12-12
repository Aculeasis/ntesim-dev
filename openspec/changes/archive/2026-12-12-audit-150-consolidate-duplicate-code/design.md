# Design

## Context

The same maintenance decision can recur in unrelated directories even when names differ. At the planning revision, search for `packet_cycle_grant` in `crates/content/src/`, `settle_healing` in weapons, and `markdown_anchors` in tools. These expose conversion, post-trigger settlement and document parsing. The scope includes every maintained language, folder and operation in the coverage guide.

## Goals / Non-Goals

Make an ordinary rule change possible in one place. Preserve intentional variation, independent tests and the Rust domain boundary. Do not equate repeated data, declarations or two implementations of an independent oracle with duplicated policy.

## Decisions

Use three complementary passes over the full inventory.

1. Find repeated spans and function bodies within and across files. Tokenize by language, preserving literal values and removing comments and layout safely. Index consecutive spans globally, extend matches, merge overlaps and retain **all** locations. Repeat with consistent identifier renaming and literal placeholders. Include short wrappers, small expressions and generated-input producers in the next pass. Check scanner coverage against known copies. Record any unparsable file and inspect it directly.
2. Build an operation index from callers, types and outputs. Group by what is being decided, such as a deadline, rounded grant, validation rule, conversion, grouping key, retry policy or fixture. Compare structurally different implementations and alternate entry points. Search consumers of the same fields and error messages across languages. Use history to find changes that had to be repeated or missed a sibling. Reconcile groups globally before closing a directory.
3. For each family compare inputs, units, clock, eligibility, rounding, side effects, ownership, failure order and legitimate future variation. Keep a working table under cache with operation, members, callers, existing service, differences, control and decision. Fold exact subsets into the larger family. A group can share a pure step while retaining separate triggers. Reject abstractions that just replace branches with flags or hide two algorithms.

Prefer an existing consumed service. Otherwise place a narrow rule at the lowest legitimate shared owner. For example, an ordinary kit can use one checked Cycle conversion while filtered kits reject foreign effects before calling it. Compare group selection in clock adapters separately from queue mutation. In tools, share parsing while preserving command-specific output and exit policy. For each migrated family remove old paths and unused imports, then search again using the old and new vocabulary. When languages must remain independent, use a single maintained input or a cross-boundary example where appropriate.

## Risks / Trade-offs

A large match can hide different semantics. Compare divergent inputs before sharing code. A tiny repeated decision can evade span matching. Follow all writers and readers of the affected value. Preserve independently derived expected results even when production code becomes shared.

## Migration Plan

Use `docs/architecture-audit/README.md` and `docs/architecture-audit/scope.md` from the repository root. Start from the current tree. No prerequisite or prior audit receipt is required. The selected `tasks.md` owns progress across contexts. Examples are probes. Discover, implement and verify every applicable family within this change.

Migrate one complete family at a time with an ordinary and exceptional control. Revert that increment if a difference cannot be explained. Repeat the same inventory and both structural scans on the finished tree. Review remaining families and verify the semantic pass independently. Teach reuse with a real migrated caller in the existing contributor guide.

**Luna assignment** — Start the latest available Luna with `fork_turns="none"` and `reasoning_effort="xhigh"`. Partition by language and subsystem. Which equivalent operations remain outside each local match group? Give another reader the merged operation index to find cross-directory copies and cases that must stay separate. Return bounded path and symbol evidence, missed consumers and a counterexample. Research only. The primary agent decides, edits and runs checks.
