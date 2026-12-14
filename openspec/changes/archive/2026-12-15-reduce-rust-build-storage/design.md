# Design

## Context

The checkpoint runner splits a selected set into individual Cargo calls. This changes dependency feature resolution and duplicates compiled libraries. Rust already shares reusable object files across incremental sessions.

## Goals / Non-Goals

Reduce native development storage while keeping focused selection and valid package successes. Leave release, WASM, Worker and UI behavior unchanged.

## Decisions

Use line tables in the development profile. Keep incremental compilation and disabled LTO. Pass pending packages to one Cargo test invocation. Retain the original per-package input snapshot through the final stability check. Include member manifests because another selected member can affect feature resolution.

Before a checkpoint that builds the native CLI, compare build configuration with the last baseline. Use Cargo's workspace clean for the development profile only after a change and a cooldown. Establish the initial baseline without deletion. Keep cleanup outside reusable validation results so cached successes cannot suppress maintenance. Let Cargo identify and lock its outputs.

## Risks / Trade-offs

Full variable inspection requires an explicit debug override. A failed group retries all pending members. Cleaning a changed configuration can also remove current workspace variants and requires a rebuild. A missing baseline favors preservation. Document scope and recovery in the runbook.
