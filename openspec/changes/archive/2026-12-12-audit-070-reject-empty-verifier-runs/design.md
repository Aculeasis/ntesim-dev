# Design

## Context

No prerequisite change. Evidence comes from `49f1a8b`.

Run `python tools/check.py --verbose -- python tools/ntetool.py verify kit --all` and repeat for `weapon`. Each reports zero passed and zero failed with exit 0. At this revision `git ls-files 'tools/verify_*.py'` finds only the WASM parity verifier. `tests/test_ntetool.py` checks listing status and discovery shapes.

## Goals / Non-Goals

Preserve direct aliases, list output and existing nonempty verifier behavior. No retirement of external commands, new verifier programs, automatic fallback suite or new mechanics oracle.

## Decisions

In `tools/ntetool.py` validate execution selections at the common suite boundary before creating the pool. Reconcile category and filter branches in main with the same rule. Return 1 with a concise stderr diagnostic and a relevant Rust test example for empty kit or weapon requests. Keep unknown named requests as errors. Listing an empty selection remains successful. The checkpoint and Rust test selectors are separate consumers with their own policies.

## Risks / Trade-offs

The local checkout may contain extra verifiers → use isolated empty discovery and a controlled nonempty runner in tests. Do not execute arbitrary discovered scripts during this check.

## Migration Plan

Land the focused change and its checks together. Revert that unit if the acceptance comparison fails. No data migration or compatibility path is required.

Use repository fixtures and the reproducible inputs described here. No game client access, gameplay sessions, video or manual calibration.
