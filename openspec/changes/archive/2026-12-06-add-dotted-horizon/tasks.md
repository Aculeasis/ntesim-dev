# Tasks

## 1. Release evidence

- [x] 1.1 Resolve the global-release identity, progression, T1–T5 values, and recipient scope from matching client evidence. Establish the qualifying sources, hit-count unit, same-time ordering, expiry clock, refresh at cap, and relevant off-field and multiple-copy behavior. Record versioned sources, observations, and any bounded uncertainty in `docs/mechanics/weapons/dotted-horizon/passive.md` and update the delta with concrete verified expectations.

## 2. Equipment and combat

- [x] 2.1 Register Dotted Horizon's typed progression and refinement data, project permanent wearer stats through the shared equipment adapter, and update the Studio weapon catalog with its display name. Verify compatible equipment, breakthrough caps, the Lv. 80 endpoint, and the five refinement projections in the existing Rust build tests.
- [x] 2.2 Resolve Ethereal Bond from qualifying damage settlement with the confirmed summon ownership, stack limit, refresh, and expiry rules. Extend focused Rust combat coverage for one versus multiple targets, wearer versus ally sources, eligible summon versus direct damage, cap refresh, and expiry in continuing combat. Check the actual bonus against independently calculated damage at representative refinements and retain applicable model limits in the mechanics reference.

## 3. Integration

- [x] 3.1 Compile the same authored Dotted Horizon build in native CLI and Studio and verify matching equipment, refinement, and observed effects through the existing WASM/Worker smoke path. Review the stable diff and pass `python tools/openspec.py validate add-dotted-horizon --strict` and `python tools/checkpoint.py run --wasm-smoke`.

## Workflow follow-up

- Archive after the tracked tasks and applicable checks pass.
