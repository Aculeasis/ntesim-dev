# Tasks

Start implementation only on a separate user request. Work on one character at a time in the order below. During implementation send one short update after each completed character, listing the transitions updated or confirmed, any gaps, their missing evidence and the retained behavior. Group setup and migration work silently. Resume at the first open task after an interruption.

Preserve all Team list script files. In the selectable presets checked at seed 42, Chiz Charge fails validation on `window=skill` and S5 reaches its first Zero Skill recast during cooldown. The user will repair these rotations separately.

Until sections 1–3 are complete, use static inspection and editing only. Author test expectations alongside the implementation. Defer simulator execution, builds, tests, smoke checks, benchmarks and checkpoints to section 4. Checking off an owner records source review and edits; executable verification is pending until section 4.

## 1. Shared behavior and authoring contract

- [x] 1.1 Extend the Rust source runner and admission path for ordinary adjacent inputs. Cover direct statements, comma lists, attack counts, held variants, implicit switches, control-flow boundaries, full completion fallback, contact pauses and cinematic release in existing source and replay tests. Inspect the new expectations against the spec.
- [x] 1.2 Remove the public `window=skill` value from parsing, validation, serialization and exposed authoring surfaces where present. Keep the internal Skill gate available to automatic resolution. Add a precise diagnostic case and inspect coverage of the remaining explicit values.
- [x] 1.3 Update AGENTS.md with a short linked instruction for new and revised kits. Update docs/NTE_DSL.md, the script-execution reference and the shared mechanics timing reference with the default, evidence hierarchy, fallback and migration example. Cross-check wording against the delta.

## 2. Character implementation, in order

For **each** item, cover the common action families in design decision 4 as well as the character-specific cases below. A task delivers the audited owner profile, verified existing values or corrected bindings, the owning mechanics card with source pointers and unresolved pairs, and any necessary edits to existing owner tests. Statically check each changed constant against its source and consumer. Record missing data explicitly even if an entire variant stays on its current fallback.

- [x] 2.1 Zankou — compare Reality and Illusion Normal chains, terminal resets, form-switch Skills and all three Ultimate variants.
- [x] 2.2 Zero — reconcile armed Normal stages, Skill contacts and Ultimate release against the 046 montages and inherited 051 components.
- [x] 2.3 Akane Rin — bind ordinary and enhanced Skill follow-ups, both Ultimate stages, Normal loops and the conditions for held Melee.
- [x] 2.4 Adler — trace grounded chains, Skill, Ultimate and transitions into and out of riposte or plunge.
- [x] 2.5 Aurelia — distinguish ordinary and enhanced actions across Cadenza, Crescendo, Staccato and their relevant follow-ups.
- [x] 2.6 Baicang — check Normal, held branches, Skill and Ultimate against the finite clock, including entry jump and pending contacts.
- [x] 2.7 Blackbird — compare ordinary and evolved gates, held branches, both Ultimates and form changes.
- [x] 2.8 Chaos — check both forms, Normal continuation, Skill and Verdict gates against available resources.
- [x] 2.9 Chiz — check tap, held and stock-consuming Skill continuations and the Barren switch lock.
- [x] 2.10 Daffodil — trace held, Normal and Skill branches, contact pauses and Phantom deliveries.
- [x] 2.11 Edgar — reconcile Normal, Skill and Ultimate gates with the finite owner clock and remaining effects.
- [x] 2.12 Elyms — distinguish Skill variants, both Ultimate paths and their cinematic release gates.
- [x] 2.13 Fadia — check ordinary inputs and interruptions against her finite clock and continuing effects.
- [x] 2.14 Haniel — separate caster recovery from Hootie, cannon and already spawned deliveries.
- [x] 2.15 Hathor — reconcile grounded, airborne and held branches, consecutive Skills and Cyclone admission.
- [x] 2.16 Hotori — check ordinary and Katana chains, the finisher, time-stop permissions and replayed actions.
- [x] 2.17 Iroi — distinguish ordinary and transformed branches, Skill and Ultimate gates and persistent bud copies.
- [x] 2.18 Jiuyuan — check Normal resets and Pact-dependent follow-ups against resource and state admission.
- [x] 2.19 Lacrimosa — check both forms, Gift, bat exit, Skill and swap transitions, including incoming replacements.
- [x] 2.20 Linko — compare normal, Skill and Ultimate variants with the conditions for synced attacks.
- [x] 2.21 Mint — check Normal chains, hold release, redirect and riposte against contact pauses.
- [x] 2.22 Nanally — check Normal, Skill and Ultimate gates alongside Underboss and autonomous deliveries.
- [x] 2.23 Sakiri — trace grounded and secondary inputs and distinguish summoned attacks from caster recovery.
- [x] 2.24 Shinku — check ordinary and stance-specific follow-ups, the Ultimate sequence and finisher permissions.
- [x] 2.25 Skia — distinguish Normal, Skill, Ultimate and entry-state follow-ups, including shadow-dependent routes.

## 3. Migrate remaining consumers before executing code

- [x] 3.1 Migrate maintained examples and fixtures outside Team list that use `window=skill`, including the Chiz, Mint, Daffodil and Blackbird coverage. Inspect transitions with intervening waits or observations individually. Search tracked active consumers, including editor hints, for remaining authoring uses and verify the Team list scripts are unchanged.
- [x] 3.2 Inspect the integrated diff and inventory against the registry's 25 kits. Check changed expected times, source occurrences, hit ownership and any rotation that relies on later contacts for resources. Confirm the owner cards and agent guide explain how future additions are maintained.

## 4. Execute the final validation batch

- [x] 4.1 After all edits, run the focused Rust owner, shared admission, DSL and replay checks together using the repository wrappers. Check the first divergent event on failure and rerun affected checks after fixes.
- [x] 4.2 Exercise the affected maintained rotations and the three reference kits via the native source runner. Verify Akane tap Skill to Ultimate at 908,030 µs, Zankou stage transitions with and without contact pause, and Zero Skill and Ultimate against the selected evidence. Confirm native replay identity and expected failure behavior.
- [x] 4.3 Run the shared WASM/Worker smoke boundary once for the completed roster, serially with other validators. Validate the OpenSpec change, review the stable diff and run `python tools/checkpoint.py run` before committing. Report results and remaining timing uncertainties.

## Workflow follow-up

- Archive the completed change and sync accepted requirements after verification.
