# Design

## Context

Inventory tests and verification paths from individual assertions to the commands that actually run them. Examples include `crates/content/src/build/tests`, `simulation/tests/support.rs` under content, research and Studio trial tests, `web/tests/fixtures`, `tests/test_architecture.py` and `tools/checkpoint.py`. A repeated scenario may protect a genuinely different transport risk.

## Goals / Non-Goals

Make a future maintainer able to find the smallest meaningful check. Keep each distinct failure detectable, including uncommon supported modes. Reduce redundant setup, copied suites, accidental implementation coupling and repeated orchestration. Preserve public verifier behavior, checkpoint guarantees and independent evidence.

## Decisions

Group by the defect a check would detect. For each family identify input, boundary, expected fact, oracle origin, execution entry point and unique failure. Include inline tests, feature modes, parity fixtures, browser drivers, tooling self-tests, packaged examples and manual-only checks. Compare discovery with actual selected checks. Trace cached success invalidation to the inputs each check reads.

Separate mechanics, integration and presentation evidence. Keep independent calculations, frozen reference facts, adversarial inputs and tests of errors. Replace tests that only mirror production steps or compare two consumers of the same flawed result with a discriminating observable. For each proposed deletion show the retained check would fail for the same reason. Use controlled perturbed inputs or a reversible local negative control where useful. Never make production code wrong in the delivered tree.

Consolidate repeated setup and cases using existing helpers at the closest shared owner. For instance compare native weapon projection baselines and the two weapon table fixture builders before sharing data. Preserve independently authored coefficients and invalid-unit cases. Keep test names and failure messages informative. Split sprawling suites by audited behavior. Retain the Rust oracle when simplifying browser integration checks. Keep necessary import rules while replacing brittle exact-text checks for call order with behavioral checks.

Review every runner and affected-path selector. Use existing Python and web harnesses, verify intended tests are discovered and preserve receipt invalidation, bounded CPU use and distinct package risks. No new verification framework or check per owner.

## Risks / Trade-offs

A shorter suite may miss an independent cause. Require the retained detection path and an actual focused run before removal. A passing parent command with no exercised cases is insufficient evidence.

## Migration Plan

Use `docs/architecture-audit/README.md` and `docs/architecture-audit/scope.md` from the repository root. Start from the current tree. No prerequisite or prior audit receipt is required. The selected `tasks.md` owns progress across contexts. Examples are probes. Discover, implement and verify every applicable family within this change.

Migrate one risk family with its fixtures, assertions and runner references. Run retained controls and compare discovery, diagnostics and selection. Restore a removed check if the replacement misses its distinct failure. Demonstrate the ordinary extension route in the test guidance.

**Luna assignment** — Start the latest available Luna with `fork_turns="none"` and `reasoning_effort="xhigh"`. Map disjoint suites to failure modes and actual runners. Which checks share an oracle or copy production, and what failure would be lost if one disappeared? Give an independent reader proposed consolidations to challenge. Return bounded path and symbol evidence, missed consumers and a counterexample. Research only. The primary agent decides, edits and runs checks.
