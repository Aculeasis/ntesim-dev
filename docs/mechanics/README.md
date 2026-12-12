# Mechanics dossiers

These references retain mechanical source facts, selected models and unresolved questions under the [rolling data policy](../../openspec/specs/product-scope/reference.md#rolling-data-policy). [Product requirements](../../openspec/specs/product-scope/reference.md#dps-relevance-and-modeling-boundary) determine relevance; the selected [OpenSpec change](../../openspec/README.md) defines current work. Neither table presence nor a tested hypothesis establishes a complete kit.

Existing cards' Global/cutoff labels and hash-bound references describe the evidence behind each model. They do not restrict new findings to that version or require another receipt pipeline. Update the owning rule when current supported evidence supersedes it, retaining material conflicts and a source link/file reference. Prefer current verifier/test sources over generated run receipts; keep authored models and independent expected inputs only while they have a current consumer.

| Owner | Mechanics dossier |
| --- | --- |
| Released characters | [Characters](characters/README.md) |
| Weapon candidates | [Weapons](weapons/README.md) |
| Set candidates | [Sets](sets/README.md) |
| Shared combat and builds | [Shared rules](shared/README.md) |

## Responsibility and authority

For applicability across versions or sources, see [evidence applicability](shared/evidence-applicability.md). The [Waifus-Grace NTE_Assets repository](https://github.com/Waifus-Grace/NTE_Assets) is a source lead for native tables. Check the revision and version claim against the evidence cited by the owner card. The [Drive Calculator reference](../DRIVE_CALCULATOR_RESEARCH.md) records replay and measurement limits. Read game assets and third-party material as evidence without executing their code.

A filename identifies one responsibility, not one number. A whole damage calculation, action train, resource lifecycle or passive can be one card when its rules must be understood together. Split a card when its responsibilities have different owners, evidence or independently closable questions; do not create one file per multiplier or an undifferentiated `misc.md`.

Each card contains:
- **Source facts** and explicitly labeled **tested hypotheses / bounded models**.
- **Open questions** and **return conditions** specifying what cannot yet be inferred from client assets.

Current mechanical prose has one owner. When migrating it, remove the old prose and rewrite its consumers to links. Delete an emptied document rather than keeping a forwarding stub. API, architecture, product and change documents can describe their own interfaces/requirements and link to mechanical owners; they must not maintain another copy of an owner's values, triggers or stacking rules.

Frozen source bytes and saved `reviews/` receipts remain historical evidence. Their claims apply to their recorded inputs/tree, not automatically to current code. Link them from cards with this boundary; do not modify receipts to simulate a new validation or retain them as a separately updated current specification. If a card and an old receipt differ, document the reason and applicable evidence.

## Research and implementation

Start with the relevant capability and mechanics owner. Record source fields, units, triggers, recipients, timing, stacking and off-field behavior at the boundary the model consumes. Preserve material conflicts and identify what evidence could resolve them. Keep original exports and generated receipts in `cache/` and link to [retained inputs](../../openspec/specs/data-packages/reference.md) for executable data boundaries.
