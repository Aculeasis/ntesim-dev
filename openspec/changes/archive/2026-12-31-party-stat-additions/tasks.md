# Tasks

## 1. Shared Rust configuration and projection

- [x] 1.1 Implement party declarations and shared exact stat accumulation/projection; verify ordering, repeated rows, Puka, initial HP, modifier inheritance and invalid source diagnostics in Rust tests.
- [x] 1.2 Keep inspection and personal editing independent, including machine-readable provenance and its TypeScript contract; verify shared rows survive unchanged, modified and cleared personal builds.
- [x] 1.3 Preserve party additions in concrete exports and verify a flattened execution reruns identically.

## 2. Script authoring

- [x] 2.1 Document syntax, units, setup-only scope and modifier composition in the English DSL guide; add snippet/highlighting without a new visible breakdown and verify editor tests and TypeScript checks.

## 3. Integration validation

- [x] 3.1 Extend an existing WASM/native parity test for shared inspection and personal build editing; rebuild CLI/WASM and run the focused integration check.
- [x] 3.2 Run affected Rust tests, formatting checks and strict OpenSpec validation; inspect the final diff for scope and scenario coverage.

## Workflow follow-up

- Archive after apply reports no remaining tasks and all affected checks pass.
- Review synchronized specs and run the final checkpoint.
