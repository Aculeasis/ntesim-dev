# Studio scripts

Edit the complete public scripts in `*.nte`. `index.json` owns their IDs, labels,
menu order, visibility and the default preset. Add a script file and a catalog
entry to expose another preset; no TypeScript changes are required.
Start each selectable script with `#@name="..."` using its exact catalog label
so the title travels with copied or exported source.

`node tools/web.mjs dev`, `build`, `check` and `test` automatically serialize the
catalog and exact source texts into `web/src/generated/script-presets.json`.
Development also watches these files for changes. The generated JSON is a
bundling artifact; edit the `.nte` files and catalog rather than its contents.
The editor, default draft and Worker tests use this bundle.
Saved user drafts remain their own source artifacts.

Team list contains complete four-character compositions, with Nanally Blossom
as the default preset. S5 is a non-selectable historical control. Older partial
S1/S2/S3 and Baicang examples remain non-selectable regression sources. Rust tests
use `language-reference.nte` as a non-selectable regression script. Studio
builds its help from the [DSL reference](../../docs/NTE_DSL.md). Native request fixtures in
`examples/*game-scenario.json` do not generate these scripts or define the menu.

The curated scripts use 1,000 iterations, 120 relative seconds, `swap_delay=200ms`,
level-80 characters and Arcs, all four talents at level 8 and
[substats based on the fitted modules](teams.md#console-substats).
Each `.nte` file contains the complete build and
continuing rotation. Loading it never starts a simulation.
Follow the [rotation guidelines](teams.md#writing-team-list-rotations)
when writing or revising a team.
[Builds, rotations, investment exceptions and model limits](teams.md) explain
their exact conditions and dated sources.

Generate current display values with `python tools/check.py -- node tools/web.mjs
teams`, then run `teams-check` through the same wrapper. See the
[generation workflow](../../docs/DEVELOPMENT.md#studio-team-list-generation) for
the required current WASM build and cache behavior.
