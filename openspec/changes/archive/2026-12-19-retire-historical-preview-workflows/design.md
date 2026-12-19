# Design

## Context

See the proposal for scope. `registry::profiles` currently gets identity through a manual build, and the DSL, reactions, Break and Studio aggregation consume those descriptors. The historical research command group supplies its own fixed timelines, build-search placeholders, screening and checkpoints. Composition enumeration and gear recommendations still have native and WASM consumers and are not retired.

## Goals / Non-Goals

**Goals:** remove a complete historical execution path without changing authored simulation outcomes; retain independent tests at their actual owners.

**Non-Goals:** combat changes, synthetic language retirement, a narrower Worker/WASM operation set, CLI redesign, dependency changes, translation maintenance or historical receipt cleanup.

## Decisions

### Character definitions own ordinary descriptors

Build cached descriptors from typed character definitions. Canonical IDs are owned strings derived from native IDs, rather than leaked allocations or another handwritten identity table. Keep canonical slug matching, lexicographic descriptor order and unknown-identity failures. Move awakening validation with the registry's character services; do not merge the executable roster with the catalog.

### Retire preview execution as a connected unit

Remove the eight native commands named in the proposal with their research modules, manual profiles, acceptance conditions and exclusively owned fixtures. Preserve `teams::composition` and the CSV parser, but validate character slugs through ordinary descriptors. Keep existing composition output semantics, recommended gear inputs, tabular checks, source research and structured/synthetic batches.

Shared purchased/effective skill-level projection is live combat code even though it currently lives in `preview_projection.rs`. Move it to a properly named build module; remove only the preview action wrapper and migrate relevant coefficient/unknown-owner assertions to retained projection tests.

### Keep tooling proportional to maintained verifiers

Retain generic name/filter/list execution in `ntetool` and make a multi-verifier selection serial: only native/WASM parity currently exists. Remove empty categories, owner aliases and parallel-suite scaffolding instead of inventing replacement infrastructure. Preserve child failure status, diagnostics and checks for links/syntax. Delete checkpoint's unreachable oracle-specific branches, not current parity/build/receipt logic.

### Preserve behavior rather than historical execution scaffolding

Existing Rust tests own formulas, admission, energy conservation, source batches, search checkpoints and failures. Keep those; remove tests exclusively asserting retired workflow behavior. Extend ordinary descriptor, composition parser and CLI rejection tests. Capture representative pre-change source reports and compare the complete JSON after removing only engine-source identity fields.

## Risks / Trade-offs

- Hidden identity consumers → compile all workspace targets and run content, research, CLI and WASM tests.
- Preview-named live helpers → trace all references before removal and retain universal skill-level and mixed-scaling assertions.
- Accidental public browser retirement → retain all WASM operations, composition schemas and Worker messages.
- Obsolete docs or fixture links → update active owners and run link checks; leave historical reviews and archive receipts unchanged.
- Tooling regression → cover empty selection, argument rejection, child success/failure and static checks with existing Python tests, then run checkpoint.

## Migration Plan

Explicitly author builds and rotations in `.nte`; use `inspect-script`, `batch-script`, `compare-scripts` and `search-scripts` rather than replaying manual preview defaults. Existing source files, reports, generic scenario requests and synthetic fixtures are unchanged. No compatibility aliases or automatic conversions are introduced.
