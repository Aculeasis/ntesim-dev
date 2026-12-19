# Data inputs

Validate each required input before compiling or reporting [dataset results](spec.md).

## Typed content

Schema-1 research projections such as `character-stats`, `weapon-stats`, `team-stats` and `damage-values` require `content_id: "ntesim-current"`. This identifies the current [typed runtime content](../runtime-content/spec.md). Each projection validates the request and its required fields before compiling. Explicit in-memory research overlays retain their own schemas and validation.

## Research datasets

The [maintained research inputs](../../../presets/research/README.md) define variant and gear inventory formats. Default inputs are embedded in Rust. Operations that accept a custom dataset validate what they read and derive reports and counts from that input and the actual execution outcomes. Executable research uses authored builds and rotations rather than manual preview defaults.

## Evidence

Original exports, decoded graphs and generated verification receipts belong in the ignored acquisition cache. Source IDs, file/field references and material applicability limits belong in the owning [mechanics reference](../../../docs/mechanics/README.md). Assess applicability and release separately under the [rolling data policy](../product-scope/reference.md#rolling-data-policy).
