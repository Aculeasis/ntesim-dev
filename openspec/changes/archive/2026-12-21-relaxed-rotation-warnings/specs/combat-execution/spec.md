## MODIFIED Requirements

### Requirement: Failed action admission

Unless the live script opts into [relaxed admission](../script-execution/spec.md#requirement-relaxed-rotation-inputs), an invalid ordinary action SHALL halt with its actual admission diagnostic, preserving costs, windows and state instead of adding an implicit wait.

#### Scenario: Skill is on cooldown
- **GIVEN** an actor uses strict admission and has a Skill cooldown remaining
- **WHEN** an ordinary Skill input is attempted without an authored wait
- **THEN** admission fails immediately and no elapsed wait is inserted

### Requirement: Personal switch cooldown

Each real switch SHALL start a [re-entry cooldown](../../../../../../docs/mechanics/shared/action-timing.md) on the departing character. Public swaps use 900,000 µs of absolute time with no global cooldown. Explicit and implicit swaps SHALL check the incoming character at the actual press after applicable delays and independently respect outgoing action restrictions. Failed switches and inputs without a field transfer SHALL leave personal cooldowns unchanged.

#### Scenario: Another ally is available immediately
- **GIVEN** A switches to B at time zero with no action locks or automatic entry actions
- **WHEN** B switches to a ready C with a 200 ms swap delay
- **THEN** C enters at 200 ms and A remains unavailable until 900 ms of absolute time

#### Scenario: Return before the deadline
- **WHEN** a player in strict mode attempts to bring A back 899,999 µs of absolute time after A left
- **THEN** the switch fails with the cooldown deadline and the script reports an incomplete run without waiting or triggering entry effects

#### Scenario: Delay reaches the deadline
- **GIVEN** A left 700 ms ago with no other restrictions
- **WHEN** a subsequent input switches to A with a 200 ms swap delay
- **THEN** A can enter at exactly 900 ms after exit

#### Scenario: The return cooldown expires during a pause
- **GIVEN** A leaves and the incoming character starts an Ultimate or Time Stop that pauses World time for longer than 900 ms
- **WHEN** the action permits switching again and A is otherwise eligible
- **THEN** A can return immediately even if fewer than 900 ms of World time have elapsed since exit
- **AND** cooldown expiry alone cannot release an active switch restriction

#### Scenario: Relaxed implicit return
- **WHEN** a relaxed input requires A to return 899,999 µs after leaving and no other restrictions apply
- **THEN** the switch waits 1 µs before entering and the selected action proceeds from the updated state
