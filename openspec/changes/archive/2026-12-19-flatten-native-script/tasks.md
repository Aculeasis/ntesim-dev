# Tasks

## 1. Concrete rotation and verification

- [x] 1.1 Implement exact setup and reached-input rendering with tests for constants, action parameters, state writes and input grouping.
- [x] 1.2 Implement export-only timing alignment and ordinary-source round-trip verification; test live observation boundaries, delayed choices, waits, implicit switches, truncation and recorded rejection.
- [x] 1.3 Add negative verification tests proving changed timing, parameters, RNG/combat outcomes and unsupported source-only failures cannot produce a verified artifact.

## 2. Native interface

- [x] 2.1 Add `flatten-script SOURCE OUTPUT [--seed SEED]` with bounded input/output and create-new publication; verify CLI parsing, authored/overridden seed, relocated output, failure status and no-overwrite behavior.
- [x] 2.2 Document command usage, verification guarantees, same-engine scope and failure limitations in the native runbook; exercise the documented command.

## 3. Integration and performance

- [x] 3.1 Run every selectable Studio Team list script through the CLI verifier and retain receipts in `cache/`.
- [x] 3.2 Exercise additional adversarial scripts covering nested control flow, timing boundaries, holds, dodge/parry, multiple targets, resource/Break writes, energy waits, incoming damage and timer pauses.
- [x] 3.3 Compare prepared native throughput against a pre-change baseline under the same CPU limit; run focused Rust/CLI checks and strict OpenSpec validation.
