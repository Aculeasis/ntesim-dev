# Configured gear effects

Structured research requests supply explicit parameters. [Equipped builds](equipment-builds.md) instead resolve values from the item and refinement.

## Admission

Structured research requests accept exact supported `GearProcConfig` variants. Duplicate kinds on an actor reject so counters/cooldowns cannot alias. Native builds/Studio obtain source-bound parameters through item owners; arbitrary research parameters do not establish native legality or full passive coverage. Unknown fields/kinds and unrepresentable resources/deadlines reject.

For configured timed stacks, duration is positive, ratio denominators are nonzero and the technical cap is in `1..=64`. The shared [buff service](buffs-and-callbacks.md) and [energy accounting](energy-accounting.md) own their exact state transitions. Item eligibility, recipients and order belong to [Fireflies](../sets/fireflies/passive.md) and other [gear owners](../weapons/README.md).
