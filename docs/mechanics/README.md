# Combat mechanics

Start with the mechanic that triggered the event. A character card describes the action, a weapon or set card describes its extra effect, and a shared rule explains how the simulator settles the result.

| Look up | Start here |
| --- | --- |
| Attacks, follow-up inputs, resources, passives and awakenings | [Characters](characters/README.md) |
| Arc effects, refinement tiers and level scaling | [Weapons](weapons/README.md) |
| Two-piece stats and four-piece triggers | [Equipment sets](sets/README.md) |
| Formulas, clocks, targets, gauges and build rules | [Shared mechanics](shared/README.md) |

## Following a rule

- To check whether a hit buffs itself, compare [Quiet Manor](sets/quiet-manor/passive.md) with the [callback order](shared/action-timing.md#time-domain-rules-and-hit-cadence).
- To check when an action can be replaced, find the outgoing action, next input and owner state in the character card. [Follow-up inputs](shared/action-timing.md#follow-up-inputs) explains delays and the completion fallback. [Clocks](shared/clocks-and-action-timing.md) explains pauses.
- To reproduce damage, start with the owner's packet and talent level, then apply [stat zones](shared/damage-and-stat-zones.md) and [rounding](shared/quantization.md). Check [target assumptions](shared/dummy-targets.md) before comparing totals.

## Responsibility and authority

Record what a reader cannot recover from Rust alone. Cite the source, version, fields and units. Explain conflicting observations, the chosen interpretation, uncertain fallbacks and what would change them. Preserve independent calculations and source measurements needed to check the model. See [Call of the Twisted City](weapons/castle/passive.md).

Keep executable values in Rust. Link to the relevant rule, script or test when it helps reproduce a result. Skip transcriptions of code, test lists and pass counts. A correction that implements an already documented rule needs no card edit.

## Reading the evidence

Use the [scope policy](../../openspec/specs/product-scope/reference.md#dps-relevance-and-modeling-boundary) for relevance, the [rolling data policy](../../openspec/specs/product-scope/reference.md#rolling-data-policy) for version labels and [evidence applicability](shared/evidence-applicability.md) for source limits. A cutoff and source hashes identify the reviewed inputs. Check the revision and version of leads such as [NTE_Assets](https://github.com/Waifus-Grace/NTE_Assets) against the owner card. The [Drive Calculator reference](../DRIVE_CALCULATOR_RESEARCH.md) explains replay and measurement limits.

Frozen source bytes and saved `reviews/` receipts describe their recorded inputs and tree. Keep them intact and explain any difference from the current model in the card. Read assets and third-party material without executing their code. Original exports and generated receipts stay in `cache/`. See [retained inputs](../../openspec/specs/data-packages/reference.md) and [Adding a mechanic](../DEVELOPMENT.md#adding-a-mechanic) for the path from evidence to implementation and independent tests.
