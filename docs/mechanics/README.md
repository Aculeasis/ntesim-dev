# Mechanics dossiers

Use the [scope policy](../../openspec/specs/product-scope/reference.md#dps-relevance-and-modeling-boundary) to decide what matters and the [rolling data policy](../../openspec/specs/product-scope/reference.md#rolling-data-policy) to interpret version labels. A card's cutoff and source hashes identify its evidence. Preserve material conflicts and links when replacing a model.

| Owner | Mechanics dossier |
| --- | --- |
| Released characters | [Characters](characters/README.md) |
| Weapon candidates | [Weapons](weapons/README.md) |
| Set candidates | [Sets](sets/README.md) |
| Shared combat and builds | [Shared rules](shared/README.md) |

## Responsibility and authority

For applicability across versions or sources, see [evidence applicability](shared/evidence-applicability.md). The [Waifus-Grace NTE_Assets repository](https://github.com/Waifus-Grace/NTE_Assets) is a source lead for native tables. Check the revision and version claim against the evidence cited by the owner card. The [Drive Calculator reference](../DRIVE_CALCULATOR_RESEARCH.md) records replay and measurement limits. Read game assets and third-party material as evidence without executing their code.

Keep one account of each rule, including source facts, tested hypotheses, open questions and evidence that would change the model. Split a card when owners or independently resolvable questions differ. Link to it from contracts and implementation guides. When moving a rule, update inbound links and delete empty pages.

Frozen source bytes and saved `reviews/` receipts remain historical evidence. Their claims apply to their recorded inputs/tree, not automatically to current code. Link them from cards with this boundary; do not modify receipts to simulate a new validation or retain them as a separately updated current specification. If a card and an old receipt differ, document the reason and applicable evidence.

## Research and implementation

Start with the relevant capability and mechanics owner. Record source fields, units, triggers, recipients, timing, stacking and off-field behavior at the boundary the model consumes. Preserve material conflicts and identify what evidence could resolve them. Keep original exports and generated receipts in `cache/` and link to [retained inputs](../../openspec/specs/data-packages/reference.md) for executable data boundaries.


Follow [Adding a mechanic](../DEVELOPMENT.md#adding-a-mechanic) from the card to code and an independent test. For a follow-up gate, record the outgoing action, next input, owner state and fallback in the [timing model](shared/action-timing.md#follow-up-inputs), then check [input admission](../ARCHITECTURE.md#content-ownership).
