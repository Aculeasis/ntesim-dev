# Architecture decisions

Use these records to understand earlier trade-offs. [Active requirements](../../openspec/README.md) govern current behavior. Record a new decision here only when its rationale will matter beyond the change and has no existing owner. Link back to a superseded decision without rewriting its history.

## Platform

Recorded retrospectively on 2026-10-16 as accepted (original dates unknown).

- **0001**. [One Rust engine](../ARCHITECTURE.md#one-engine) prevents CLI and browser semantics from drifting. The cost is maintaining both native and WASM builds. Revisit if target support or measured performance blocks a required workflow. Preserve [parity](../../openspec/specs/wasm-transport/spec.md) and independent model checks.
- **0002**. [React and TypeScript](../WEB_ARCHITECTURE.md) compose editors and reports. Local Workers keep computation off the UI thread and allow offline use without a simulation service. Revisit framework accessibility or device limits using [browser measurements](../BROWSER_PERFORMANCE.md). Server persistence would change product scope.

The project reviewed [gcsim's service boundaries](https://github.com/genshinsim/gcsim/tree/a3b24946babe26eb5b9e9101d0e0a55c20a2ea59/pkg) and [browser workflow](https://github.com/genshinsim/gcsim/tree/caf738dc807a646e2eee7e7b572f225dd6deb510/ui) for architecture only. See [NOTICE](../../NOTICE).

## Engine and replay

| Record | Read when changing | Summary rationale |
| --- | --- | --- |
| [0003: Shared services and content owners](0003-shared-services-and-content-owners.md) | Crate dependencies, per-kit state, shared abstractions | Decouples individual kit semantics into content modules while sharing common math and runtime services in core |
| [0004: Event-driven simulation](0004-event-driven-simulation.md) | Scheduling, readiness, polling, clock and RNG behavior | Event/deadline advancement avoids tick-polling overhead and supports deterministic causality with stable ordering and RNG |
| [0005: DPS modeling boundary](0005-dps-modeling-boundary.md) | Fidelity, scenario scope, omissions and unsupported dependencies | Models direct and indirect causal paths to team DPS while bounding costly unrelated game systems |
| [0006: Sequential rotation language](0006-sequential-rotation-language.md) | Public script semantics, interpreter ownership, compiler migration | Human-readable DSL preserves author intent and enables per-trial dynamic live state inspection |
| [0007: Failed action admission](0007-failed-action-admission.md) | Admission failure, automatic retry/wait policy, explicit waits | Invalid ordinary inputs halt immediately; authors explicitly request waits or conditional skips |
| [0009: Anonymous targets and typed content](0009-anonymous-targets-and-typed-content.md) | Target scope and runtime data | Explicit script-authored dummies; only consumed typed Rust constants, without enemy or JSON runtime catalogs |
| [0012: Admitted Arc input identity](0012-admitted-arc-input-identity.md) | Player-input weapon effects and delayed report/replay ownership | Link weapon packets to the actual Arc activation without inventing an ordinary ability cast |
| [0014: Autonomous owner event identity](0014-autonomous-owner-event-identity.md) | Autonomous activations, descendant report/replay origins and HP settlement observers | Preserve actual causes and captured recipients without inventing authored actions |
| [0015: Triggered damage parent identity](0015-damage-parent-identity.md) | Damage follow-up report/aggregation/replay causality | Retain the actual earlier damage packet and its command, owner, target and switch identity without inventing a cast |
| [0016: Spread replacement causality](0016-spread-replacement-causality.md) | Ownership replacement followed by status spreading to other recipients | Preserve the original replacement cause while native owners select later recipients; distinguish it from direct damage parentage |
| [0017: Sequential admission replay](0017-sequential-admission-replay.md) | Source exports, same-time native replay and owner generation identities | Retain settled source input boundaries without changing scheduled native admission or real timestamps |
| [0018: Authored input windows](0018-authored-input-windows.md) | Source action completion, early controls and cancellation-oriented authoring | Explicitly yield at native owner gates while keeping actual admission, costs and pending effects in the engine |
| [0019: Causal state observations](0019-causal-state-observations.md) | Native report timelines, field ownership and settlement observations | Sparse event-boundary state and exact settlement receipts without inferred combat inputs or resumable-state claims |

## Continuation

Accepted 2026-11-06. Observation frames omit pending work, RNG and interpreter state. Replaying a verified prefix avoids serializing the scheduler or collector. Reconsider serialization if measured latency or reconstruction cost blocks a workflow.

- **0020**. [CLI](../RUNBOOK.md#cancellation-and-resume) stops between complete source inputs and reconstructs the same trial. Check relocated tokens, corrupt prefixes and equality with uninterrupted execution.
- **0021**. [Studio](../WEB_ARCHITECTURE.md#run-and-resume) terminates the Worker immediately. A fresh Worker rebuilds statistics from completed seeds. Check chunk independence, discarded work, mismatched identities and stale Worker events.
