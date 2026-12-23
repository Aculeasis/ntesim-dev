## MODIFIED Requirements

### Requirement: Equipment effect eligibility

Equipment effects SHALL distinguish cast admission from delivered hits, the wearer from other damage owners, and action identity from additional damage tags. Each effect SHALL use its specified counting unit, acquisition gate, cap and refresh policy.

#### Scenario: A tagged hit creates stacks after settlement
- **GIVEN** a weapon such as [Dotted Horizon](../../../../../../docs/mechanics/weapons/dotted-horizon/passive.md) that counts each recipient with positive HP loss and buffs the wearer's summon damage
- **WHEN** one qualifying hit damages two targets and misses a third
- **THEN** the hit uses the previous bonus and grants two stacks subject to the cap
- **AND** subsequent eligible damage retains its original action and source even when it also counts as summon damage
- **AND** creating a summon or delivering an ally's damage grants no wearer stacks

#### Scenario: A counter advances per packet
- **GIVEN** an admitted cast arms a counter that counts qualifying follow-up packets
- **WHEN** one packet hits two targets and a second packet hits at the same timestamp
- **THEN** the counter advances twice and refreshes the effect only after the threshold packet settles
- **AND** a replacement cast starts a new count while a rejected cast leaves the count unchanged

#### Scenario: Separate effect windows
- **GIVEN** two active weapon effects with independent World deadlines
- **WHEN** a qualifying wearer action refreshes only one effect at its stack cap
- **THEN** that effect retains its cap and receives its configured new deadline
- **AND** the other effect ends at its original deadline

#### Scenario: Mental damage activates a wearer bonus
- **GIVEN** a Solid wearer with [e8=Q#](../../../../../../docs/mechanics/weapons/e8-q/passive.md) at refinement 1
- **WHEN** the wearer deals ordinary Psyche damage followed by Mental damage
- **THEN** each hit gains its matching 16% damage bonus once and only the Mental hit activates 48% CRIT DMG after settlement
- **AND** subsequent Mental damage by that wearer refreshes the single 25 World second effect while an ally's damage leaves it unchanged
