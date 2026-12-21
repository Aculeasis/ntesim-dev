# Design

## Context

The offline search dialog uses the Studio catalog and resolves display names separately from script identifiers.

## Goals / Non-Goals

Keep filtering local to each open dialog. Leave Rust combat rules, CLI, WASM, Worker and build editing unchanged.

## Decisions

- Use the first `DT_Character.PlayerViewTagArray` entry for the primary role (Damage, Buff or Survival). Secondary combat tags describe effects and can overlap across roles.
- Carry Arc grade and group from the native `studio-build-catalog` export alongside the existing display names. Matching by stable keys keeps filtering independent of translations and avoids compiling a party for every search.
- Resolve the five [Arc type labels](https://gamewith.ai/nte/en/character) by matching Zero, Mint, Nanally, Sakiri and Adler to their catalog groups. Use the same labels in both galleries.
- Use toggle buttons in a collapsible panel. A count keeps selections visible when collapsed. Combine groups by intersection and allow alternatives within each group.

## Risks / Trade-offs

New catalog entries can lack filter data. Check coverage in editor tests and compare Arc grades and groups in the existing native parity fixture. Keep results scrollable on narrow screens.
