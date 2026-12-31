# Proposal

## Why

Shared encounter bonuses cannot currently be reproduced without changing unrelated damage or target inputs. Authors need permanent packet-scoped damage bonuses and channel-specific resistance penetration, with a separate Studio editing surface.

## What Changes

- Add exact authored Attack, Skill, Burst and Summon damage bonuses through `add stats`.
- Add common resistance penetration and six elemental plus Mental overrides, preserving omitted versus explicit zero.
- Add a Modifiers tab alongside the existing build dialog's Stats tab, with Stats selected by default; keep modifier fields outside Added stats.
- Preserve source-aware editing, shared native/WASM behavior and existing owner-specific eligibility.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `runtime-content`: exact authored combat modifiers and penetration fallback.
- `combat-execution`: packet eligibility and source-scoped resistance penetration.
- `studio-application`: separate modifier editing with shared draft/apply/cancel.

## Impact

Rust content projection, DSL inspection/editing/export, direct damage, reactions and Break, CLI/WASM contracts, Studio build editor and bundled English DSL reference. No new timed-buff language, team declaration, dependencies or localization refresh.
