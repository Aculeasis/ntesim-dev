## MODIFIED Requirements

### Requirement: Flexible stop policy

The simulation SHALL support `stop=time` and `stop=victory`. Under `stop=time`, execution SHALL finish at the authored relative duration or all-target defeat. Exhausting the live rotation earlier SHALL fail. Under `stop=victory`, execution SHALL ignore authored `duration` and finish at all-target defeat or the authored rotation endpoint. Admission failures, unresolved energy gates and safety limits SHALL interrupt execution with diagnostics.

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

## ADDED Requirements

### Requirement: Timed input diagnostics

Failed live action diagnostics SHALL preserve the source location, action and original cause, show the attempted combat time in seconds and report the remaining time or resource deficit when the admission check supplies these quantities.

#### Scenario: Skill on cooldown
- **WHEN** a Skill is rejected at 1.25 seconds with a deadline at 2 seconds
- **THEN** the diagnostic includes the 1.25 second attempt and 0.75 second remainder

#### Scenario: Resource shortage
- **WHEN** an input requiring 15 stamina is rejected with 5 available
- **THEN** the diagnostic includes the available amount, cost and deficit of 10
