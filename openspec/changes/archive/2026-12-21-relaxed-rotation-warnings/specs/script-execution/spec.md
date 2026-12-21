## MODIFIED Requirements

### Requirement: Flexible stop policy

The simulation SHALL support `stop=time` and `stop=victory`. Under `stop=time`, execution SHALL finish at the authored relative duration or all-target defeat. Exhausting the live rotation earlier SHALL fail. Under `stop=victory`, execution SHALL ignore authored `duration` and finish at all-target defeat or the authored rotation endpoint. Unrecovered admission failures, unresolved energy gates and safety limits SHALL interrupt execution with diagnostics.

#### Scenario: Stop on target defeat under time policy
- **GIVEN** a scenario with `stop=time` where all targets reach 0 HP before the horizon
- **WHEN** the killing blow settles
- **THEN** execution terminates with success and completion marked true
- **AND** no error or dead-target action failure diagnostic is produced

#### Scenario: Stop on time horizon under time policy
- **GIVEN** a scenario with `stop=time` where targets remain alive at the duration endpoint
- **WHEN** the relative time horizon is reached
- **THEN** execution finishes cleanly at the authored relative duration

#### Scenario: Victory policy completes on rotation end when targets survive
- **GIVEN** a scenario with `stop=victory` whose finite rotation ends while targets remain alive and an effect is due after the rotation endpoint
- **WHEN** execution settles through the final action's input window and any final authored wait without hitting a safety limit
- **THEN** execution finishes cleanly with `execution_completed=true` and `source_exhausted=true`
- **AND** effects due through the endpoint settle and the later effect remains pending
- **AND** explicit safety-limit diagnostics remain distinct when the safety ceiling is hit first

#### Scenario: Victory policy allows rotation duration access without declared duration
- **GIVEN** a scenario with `stop=victory` and no declared `duration`
- **WHEN** rotation code evaluates `.duration`
- **THEN** `.duration` evaluates successfully to the execution safety limit without diagnostic error
- **AND** that query does not turn the safety limit into an authored relative stop target

#### Scenario: Timer pause extends absolute execution
- **GIVEN** `stop=time duration=120`, living targets and exactly twenty seconds of mode-timer pause before completion
- **WHEN** execution reaches 120 relative seconds without a safety or admission failure
- **THEN** it completes at 140 absolute seconds and retains damage settled during the pause

#### Scenario: Exact endpoint and later pending damage
- **GIVEN** an admitted action has a hit at the absolute instant the relative horizon is first reached and another hit one microsecond later
- **WHEN** the horizon settles
- **THEN** the endpoint hit and its equal-time causal children are included and the later hit remains pending
- **AND** a new player input at that completed boundary cannot extend the run by opening a timer pause

#### Scenario: Time stop during a command
- **GIVEN** an admitted action or ordinary authored wait starts before the relative duration and ends after it
- **WHEN** stop=time reaches that duration
- **THEN** execution completes successfully at the exact endpoint, including eligible equal-time causal effects
- **AND** later effects remain pending without contributing damage or requiring the command to finish
- **AND** no subsequent source input or expression is evaluated, including after a truncated implicit switch

#### Scenario: Timed rotation runs out of inputs
- **GIVEN** a living target and a [timed script](../../../../../../docs/NTE_DSL.md#ending-a-run) with ten relative seconds requested
- **WHEN** execution finishes the last input and reaches the end of the rotation at four relative seconds
- **THEN** the run fails at that boundary, reporting four seconds elapsed and six remaining
- **AND** replay preserves the prefix and comparisons exclude the failure

### Requirement: Automatic timing of adjacent rotation inputs

Adjacent inputs, including live branch choices, SHALL use the earliest supported owner transition or ordinary completion if unknown. Offensive inputs SHALL preserve pending direct hits and cast effects without waiting for independent deliveries. Jump and Dodge SHALL use native gates even when clipping hits. Cinematic release and admission still apply. Local delays SHALL preserve the transition. Timing SHALL consume no RNG draws and add no default latency.

#### Scenario: An ordinary Skill chains into an available Ultimate
- **GIVEN** active Akane uses [ordinary tap Skill](../../../../../../docs/mechanics/characters/akane/action-damage.md#4-montage-timing-projectile-delivery-hitpause-and-cancelswitch-gates) with sufficient Ultimate Energy and no external pause
- **WHEN** her first Ultimate immediately follows
- **THEN** it starts at the Skill's AnySkill gate before ordinary recovery
- **AND** the earlier Skill hit settles at its original deadline

#### Scenario: Normal chain and fresh opener
- **WHEN** consecutive ground attacks are written as separate statements, a comma list or an attack count
- **THEN** equivalent inputs have identical start times and packet histories for the same seed
- **AND** each stage uses its own eligible continuation, with a separate admission for restarting a finished chain

#### Scenario: Direct switch and unavailable ability
- **WHEN** the next directly authored action requires a different active character
- **THEN** the outgoing action first uses the switch gate, including applicable switch restrictions, before resolving the incoming owner's action
- **AND** a failed cooldown, resource or state check at admission follows the selected strict or relaxed policy

#### Scenario: A wait, observation or unknown transition
- **WHEN** an action has no known adjacent input, is followed by a wait or observation that does not select an immediate input, or has no supported early gate for its successor
- **THEN** the default completion policy applies before the interpreter continues
- **AND** a zero wait requests ordinary completion without additional idle time

#### Scenario: An interruption changes pending damage
- **WHEN** a follow-up is admitted after a contact pause or a finite cinematic
- **THEN** its timestamp reflects the relevant clock and release boundaries, and the outgoing action applies its existing cancellation and independent delivery rules
- **AND** the executed command and time receipts reproduce the same outcome on replay

#### Scenario: A live condition chooses the next button
- **GIVEN** a live `if` or `while` can select an immediate input after the current action
- **WHEN** a supported input window opens or a settled event changes the selection at an open window
- **THEN** the selected input uses its own gate and sees only state settled through that instant
- **AND** equivalent guarded and straight-line inputs have the same timing when they select the same successive buttons at the same gates

#### Scenario: Selection reaches an authored boundary
- **WHEN** the selected path reaches a wait, state mutation, or observation before any next input
- **THEN** the interpreter uses ordinary completion for that path and executes the authored operation at its normal boundary
- **AND** previewing other paths produces no input, effects or diagnostics

#### Scenario: Zero switches while the Skill is still casting
- **GIVEN** Zero admits his [armed Skill](../../../../../../docs/mechanics/characters/zero/action-damage.md#follow-up-inputs) without a pause, switch restriction, authored delay or automatic entry action
- **WHEN** an immediately following explicit swap or implicit switch brings in an eligible ally
- **THEN** the switch uses the Skill's provisional early switch opening, and an eligible subsequent ally action can start at that boundary
- **AND** if combat advances to the fourth Skill contact without interruption or pause, it settles at its own deadline under Zero's original Skill command
- **AND** replay preserves switch time, original cast attribution, resource settlement and causal order

#### Scenario: Full recovery and delays retain their authored timing
- **GIVEN** a Redirect Skill has a provisional early switch opening
- **WHEN** the script inserts `wait(0)` before switching
- **THEN** the switch waits for ordinary recovery
- **AND** without the wait, `swap_delay` applies to the early switch boundary after the first press

#### Scenario: A legal transition would lose a hit
- **WHEN** Elyms chains her first Skill directly into her second
- **THEN** the finisher lands before the second Skill begins

### Requirement: Explicit swaps require a different character

In strict mode a live [swap](../../../../../../docs/NTE_DSL.md#aim-and-switching) to the character already on field at admission SHALL fail the run at that press. The failure SHALL identify the source location, action, combat time and cause. Replay SHALL reproduce the rejection.

#### Scenario: A loop repeats a successful switch
- **GIVEN** strict admission applies and Akane enters on the first input and the loop repeats `akane swap` with a 200 ms swap delay and no other elapsed time
- **WHEN** the second input reaches admission at 200,000 µs
- **THEN** the run fails at that occurrence because Akane is already on field
- **AND** no further iteration or switch effect occurs

#### Scenario: The starting character is selected
- **WHEN** the first strict input selects the starting character with an explicit swap at 0 µs
- **THEN** the run fails at 0 µs

#### Scenario: A guard skips the redundant switch
- **GIVEN** Akane is active
- **WHEN** the script reaches `if !.akane.onfield { akane swap; }` followed by an eligible attack
- **THEN** the attack proceeds without a switch or swap delay

## ADDED Requirements

### Requirement: Relaxed rotation inputs

[Scripts](../../../../../../docs/NTE_DSL.md#when-an-input-fails) SHALL default to strict admission. With `strict=false` ordinary live inputs SHALL wait through known cooldowns, switch locks and predictable recovery, rechecking live admission after advancing combat. They SHALL skip redundant switches, missing permissions, exhausted stance limits and shortages without known recovery. Record cause, actor, line, elapsed wait in microseconds and skipped outcome.

#### Scenario: Preserve hard failures
- **WHEN** an exact press fails, an unsupported action or invalid parameter is reached, a safety limit fires or execution ends early
- **THEN** relaxed mode preserves the normal failure and incomplete-run rules

#### Scenario: Recover a Skill
- **WHEN** a relaxed Skill has 750000 µs of cooldown remaining and no other block
- **THEN** combat advances through that time and the Skill pays its cost once

#### Scenario: Recognize the Ultimate gauge
- **WHEN** Hotori lacks Timepiece or Shinku lacks Defiant Spirit for her initial Ultimate
- **THEN** the warning identifies insufficient energy even for a custom energy pool

#### Scenario: Skip an unavailable stance action
- **WHEN** Shinku lacks Fading Reason without known recovery or Blackbird lacks Skill permission
- **THEN** the blocked input spends nothing and the next statement runs with a resource or availability warning respectively
