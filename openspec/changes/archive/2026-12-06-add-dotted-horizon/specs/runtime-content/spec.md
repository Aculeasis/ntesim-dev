# Spec Delta

## ADDED Requirements

### Requirement: Dotted Horizon equipment

The shared catalog SHALL expose Dotted Horizon (`weapon:fork_exe`) as an S-rank Plasma Arc with levels 1–80, six breakthroughs, and five refinements. Native and Studio runs SHALL use the same compatible-wearer rules, base ATK and CRIT DMG progression, and selected Ethereal Bond refinement.

#### Scenario: Equip and inspect Dotted Horizon
- **WHEN** a compatible wearer equips Dotted Horizon at level 80 and breakthrough 6
- **THEN** the Arc contributes 570 base ATK and 48 percentage points of secondary CRIT DMG before Ethereal Bond
- **AND** the assembled build reports the selected refinement and its permanent wearer effects separately from the Arc's progression stats
- **AND** the same build resolves in native execution and Studio

#### Scenario: Reject incompatible or out-of-range equipment
- **WHEN** a script equips Dotted Horizon on an incompatible wearer or requests a level above the selected breakthrough cap
- **THEN** build validation rejects the selection

### Requirement: Ethereal Bond refinement effects

Dotted Horizon SHALL apply Ethereal Bond's permanent wearer CRIT DMG and ATK bonuses at the selected refinement. Its stacking bonus SHALL add to the damage bonus zone for summon damage attributed to that wearer.

#### Scenario: Apply permanent bonuses at the selected refinement
- **WHEN** a compatible wearer equips a T1 or T5 Dotted Horizon
- **THEN** T1 adds 28 percentage points of CRIT DMG and 28% of the wearer's base ATK
- **AND** T5 adds 40 percentage points of CRIT DMG and 56% of the wearer's base ATK

#### Scenario: Resolve owner and summon damage with an active bonus
- **GIVEN** Ethereal Bond has active stacks at the wearer's selected refinement
- **WHEN** a direct attack and damage from the wearer's and an ally's summons settle
- **THEN** only the wearer's confirmed summon damage gains the bonus, from 2 percentage points per stack at T1 to 4 at T5
- **AND** each delivery retains its own source attribution, damage classification and applicable permanent stats

### Requirement: Ethereal Bond stack lifetime

Each positive-HP-loss Chaos skill hit attributed to the wearer SHALL build Ethereal Bond's summon damage bonus up to ten stacks. Reapplication SHALL refresh the wearer's shared 20-world-second deadline, including at cap. The simulator SHALL use its documented causal boundaries for counting, ordering, and lifetime.

#### Scenario: Accumulate stacks and refresh the shared lifetime
- **WHEN** the wearer delivers qualifying Chaos DMG before and after the cap is reached
- **THEN** the active count stays at or below ten and every qualifying reapplication moves the shared expiry to 20 world seconds after that hit
- **AND** the current count determines the selected refinement's bonus on subsequent eligible damage

#### Scenario: Preserve the trigger boundary in a continuing fight
- **WHEN** an attack delivers damage to multiple targets or the wearer switches out while the stack window is active
- **THEN** each eligible recipient that loses HP counts once after hit settlement, including for off-field wearer damage
- **AND** another actor's damage and merely summoning a creature grant no stacks
- **AND** eligible summon damage at or after the exact world-time deadline receives no expired bonus
