# Design

## Context

The source compiler currently copies scenario Fons into the runtime request and the party inspection. Both script evaluators expose it through `.team.fons`, while the damage path forwards it through `DamageContext`. Contemplative Cat applies its bonus from the wearer's projected `MamenFons` gear effect. The [proposal](proposal.md) moves the input to that effect's owner.

## Goals / Non-Goals

Carry the exact authored weapon input through the shared Rust build and damage path. Preserve the existing failure boundary when combat needs a value that the author omitted. Use the same compiled data for native execution, WASM/Worker execution, inspection, export, and replay. Preserve the last-calculated Team List DPS and its calculation identities as requested.

## Decisions

1. **Resolve Fons at equipment compilation.** Use the existing weapon extra-field syntax and duplicate-key checking. Accept `fons` after resolving the canonical weapon to `weapon:fork_mamen`. Evaluate it in the existing configuration expression scope and convert with the exact nonnegative safe-integer path. This keeps declared zero distinct from omission and uses the same units across Rust and Studio.
2. **Carry the value with the owner's projected weapon effect.** Add a typed optional Fons input to the build path and project it into `GearProcConfig::MamenFons`. Read that input from the owner's gear effect at the same damage-delivery boundary. A required declaration at build time would also block inspection and configurations that never reach the passive. Keep the existing refinement constants, bonus zone, stack cap, and reached model provenance. Apply the same weapon and exact-bound checks at the structured native input boundary.
3. **Update the source and transport contracts together.** Remove the global fields from option compilation/export, source options editing, native requests, party inspection, and `DamageContext`. Remove the lookup in both source evaluation contexts. Project authored `fons` into `WeaponInspection`, including explicit zero. Update compiled-source consistency checks and TypeScript contracts together with native and WASM tests. Studio Settings continues editing scenario options through Rust. Editor assistance points to the new equipment syntax.
4. **Update standard teams and keep calculation provenance.** The current selectable `chiz-charge` source is the Team List entry that equips `fork_mamen`. Put the explicit 1,000,000 Fons assumption on the weapon and record it in `presets/studio/teams.md`. Preserve the two-stack points used in focused threshold and cycle examples. The catalog generator's calculation path performs DPS simulations. Use a metadata-only edit to remove the obsolete options property from the checked-in catalog, and retain every stored DPS/status and its recorded source, engine, WASM, and generator identities. The Team List preset bundle supplies the new source when a row is loaded.

## Risks / Trade-offs

- An omitted value could silently become a zero bonus. Preserve the optional type through projection and check both paths with the existing passive tests.
- Source and serialized requests can diverge during migration. Exercise the same source through native and WASM/Worker inspection and execution, and check compiled export/replay using the equipped actor's value.
- The saved Chiz DPS predates the 1,000,000-Fons source. Preserve its historical calculation identity and verify that the metadata edit leaves ranking values intact.

## Migration Plan

For maintained scripts, remove the scenario option and put its intended value on each Contemplative Cat declaration. Apply `fons=1000000` to standard team builds, and use the distinct authored inputs required by focused mechanic fixtures. In Chiz finance scripts and tests, remove Fons-only checks while retaining the Grain and Loan assertions. Update current public and mechanics references with the implementation and sync the deltas during archive. Existing scripts outside the repository can migrate by editing the weapon declaration and removing the retired query.
