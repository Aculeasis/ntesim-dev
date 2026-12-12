# Retained data inputs

The [data input contract](spec.md) defines validation and reporting for the data an operation consumes.

## Typed content

Schema-1 research projections such as `character-stats`, `weapon-stats`, `team-stats` and `damage-values` require `content_id: "ntesim-current"`. This identifies the current [typed runtime content](../runtime-content/reference.md). Each projection validates the request and its required fields before compiling. Explicit in-memory research overlays retain their own schemas and validation.

## Research datasets

The [maintained research inputs](../../../presets/research/README.md) define variant, gear and acceptance input formats. Default inputs are embedded in Rust. Operations that accept a custom dataset validate what they read and derive manifests and counts from that input and the actual execution outcomes.

## Evidence

Original exports, decoded graphs and generated verification receipts belong in the ignored acquisition cache. Source IDs, file/field references and material applicability limits belong in the owning [mechanics reference](../../../docs/mechanics/README.md). Historical source identity and numeric integrity do not establish native applicability or Global release.
