# Build legality

A successful [build calculation](equipment-builds.md) establishes the resulting stats. Acquisition and roll constraints require separate evidence.

## Open questions

| Question | Checked boundary | Effect |
| --- | --- | --- |
| Native random attribute pool membership, weights/tiers, main/sub exclusions, duplicate/reset/strengthening behavior | Frozen equipment rows name pools/slot counts; label/cost tables do not define the allocation rules | Supplied published values cannot certify a legal allocation or optimization domain |
| Minimum progression/acquisition prerequisites and stage-zero application | Base/growth/terminal pack arithmetic is available; selected cap is not proof of obtaining that stage at that level | Preview stats can describe an unobtainable selection |
| Meaning of `ExclusiveCharacterIDArray` and restrictions beyond the checked group match | Native group tokens are checked; exclusive arrays are preserved without imposing a guessed restriction | Full equip compatibility cannot be certified |

The [character](character-progression.md) and [weapon](weapon-progression.md) cards explain which progression inputs the simulator accepts.

## Evidence and limits

Frozen `DT_Equipment`, `DT_EquipmnetCoreRandomAttributeData`, `DT_EquipmentStrengthData`, `DT_ForkItemData`, progression packs and original exports cited in those cards. Do not infer pool legality from published endpoints or impose the historical 15-line scenario on universal builds.

An applicable roll or acquisition rule needs independent legal and illegal examples. Until then, treat supplied allocations as assumptions. [Release evidence](evidence-applicability.md) has its own version boundary.
