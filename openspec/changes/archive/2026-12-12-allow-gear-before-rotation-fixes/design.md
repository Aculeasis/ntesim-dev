# Design

## Context

Rust can inspect a valid party even when a rotation fails preflight. Studio currently checks the entire script before accepting a build change.

## Goals / Non-Goals

Allow gear and action edits in either order. Preserve existing restrictions on equipment groups and executable scripts.

## Decisions

Use the inspected actor's group and typed rarity for choices. Rust validates the edited build. Studio applies that edit directly and uses the existing draft compilation for diagnostics. Keep cards editable whenever the current party exists.

## Risks / Trade-offs

A changed build can temporarily leave the script unplayable. The existing diagnostic links to the action and Run remains disabled. When inspection fails, only stale, read-only cards can remain.
