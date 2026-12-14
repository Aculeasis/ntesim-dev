# Shared mechanics

Choose the question that matches the simulation step. Character and equipment exceptions live in the [mechanics index](../README.md).

## Actions and time

| Question | Reference |
| --- | --- |
| When can the next input, cancel or switch happen? | [Action timing and follow-up inputs](action-timing.md) |
| Can an actor pay the cost and start the action? | [Action admission on a local clock](action-admission.md) |
| What survives interruption, switching or defeat? | [Field ownership and action lifecycle](actor-lifecycle.md) |
| How do pauses and hitlag affect deadlines and DPS? | [Clocks, pauses and action deadlines](clocks-and-action-timing.md) |
| Who receives a buff and when do stacks, cooldowns and callbacks resolve? | [Buffs, stacking and callbacks](buffs-and-callbacks.md) |

## Combat

| Question | Reference |
| --- | --- |
| How do base stats, damage zones, DEF and RES combine? | [Combat formulas and stat zones](damage-and-stat-zones.md) |
| Which reactions occur on a switch and who owns them? | [Esper Cycle reactions and Break](cycles-and-break.md) |
| How does a dummy lose gauge and become Broken? | [Target gauge and Broken state](content-break-model.md) |
| Which packets grant Energy or Cycle and how does stamina recover? | [Energy, Cycle and stamina](energy-and-gauges.md) |
| How do efficiency, carry, caps and spending interact? | [Energy settlement and carry](energy-accounting.md) |
| Which properties can a stationary target have? | [Anonymous stationary dummy targets](dummy-targets.md) |
| How do declared hits, Critical Dodge and parry affect the simulation? | [Declared incoming damage, dodge and parry](incoming-damage-harness.md) |
| Which hits draw a critical roll under the explicit policy? | [Critical rolls in the simulator](research-critical-hits.md) |
| How are streams selected and replayed? | [Reproducible RNG streams](seeded-randomness.md) |

## Builds and source values

| Question | Reference |
| --- | --- |
| How do growth, breakthroughs and passives affect a character? | [Character progression](character-progression.md) |
| How do level and breakthrough contribute to weapon stats? | [Weapon level and breakthrough stats](weapon-progression.md) |
| How does a tier select the passive parameters? | [Weapon refinement parameters](weapon-refinement-values.md) |
| How are console stats and set effects applied? | [Authored console stats and equipped set effects](equipment-builds.md) |
| What does a static team and target report contain? | [Static team loadouts and scenarios](team-loadouts.md) |
| Which talent coordinate and packet metadata supply a coefficient? | [Native damage coefficients](native-damage-values.md) |

## Research interfaces

| Question | Reference |
| --- | --- |
| How are static stats transferred to a research run? | [Build projection for research runs](native-build-projection.md) |
| How are talents and native packet rows bound to research actions? | [Action projection for research runs](native-action-projection.md) |
| How are equipped values transferred to a research scenario? | [Equipment projection for research runs](research-gear-projection.md) |
| Which explicit proc parameters are admissible? | [Configured gear effects](configured-gear-procs.md) |
| How are exact expressions evaluated and rounded? | [Exact scaling arithmetic](exact-scaling-arithmetic.md) |
| How do isolated explicit-trigger tests work? | [Explicit reaction and Break tests](reaction-and-break-harness.md) |

## Evidence and open questions

| Question | Reference |
| --- | --- |
| Which releases and source versions does the evidence cover? | [Release and version evidence](evidence-applicability.md) |
| What do the client tables and reaction graphs establish? | [Client evidence for Cycle reactions and Break](cycle-source-findings.md) |
| Is an accepted build obtainable? | [Build legality](build-legality.md) |
| Where does native settlement round? | [Stat and settlement rounding](quantization.md) |
| Which native critical rolls or snapshots might be shared? | [Critical-hit evidence](research-critical-hits.md#native-evidence-and-limits) |
| Which native hurt and survival rules still need evidence? | [Incoming damage evidence](incoming-damage-harness.md#native-evidence-and-limits) |

## Contracts

The [combat-data contract](../../../openspec/specs/runtime-content/spec.md) covers extracted inputs. See [execution](../../../openspec/specs/execution-safety/reference.md), the [game runner](../../../openspec/specs/combat-execution/reference.md) and [DSL execution](../../../openspec/specs/script-execution/reference.md) for scheduling and reports. The shared timeline and in-range dummies are product requirements. Native timing and targeting still need independent evidence.
