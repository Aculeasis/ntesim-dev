# e8=Q# — Lone Pawn

Any Solid wearer can equip this S-rank Arc with `weapon=fork_nitsa`. The exclusive character entry for Nitsa (1078) changes the weapon skin. It does not restrict combat use.

The wearer gains CRIT Rate and two additive damage bonuses. Ordinary Mental damage uses `DamageUpPsychicallyBase`. Psyche uses `DamageUpPsycheBase`. Each hit gets only its matching bonus. See [damage zones](../../shared/damage-and-stat-zones.md) and [refinement values](../../shared/weapon-refinement-values.md).

## Game Changer

Only the wearer's Mental damage grants CRIT DMG. The triggering hit and simultaneous hits settle with the previous bonus. A later trigger resets the single effect to 25 World seconds. The effect ends at the deadline or on defeat. Switching preserves it. It applies to all of the wearer's subsequent crit-eligible damage.

The five refinement effects grant the three permanent attributes and activate the same cue. Its attack callback checks `GetGEDamageType` against `DAMAGE_TYPE_PSYCHICALLY` (7) and applies `Buff_Fork_Nitsa_CritDmg` with a stack limit of one. Its calculation selects `buff_Nitsa_StackCritDmgMax`. The active path has no Ascension stack or Ultimate requirement.

The simulator assumes positive damage before rounding, normal proc ordering and World clock pauses. A [Nova](../../shared/cycles-and-break.md) owned by a living wearer can trigger Game Changer even off field. Nova keeps its own fixed damage rules. The reaction callback and timing assumptions await live confirmation.

At T1 and level 80/80 the Arc supplies 24% + 10% = 34% CRIT Rate. For a 1,000 damage basis with no other damage bonuses and 50% initial CRIT DMG, a first critical Mental hit deals 1,000 × 1.16 × 1.50 = 1,740. A subsequent critical Psyche hit during Game Changer deals 1,000 × 1.16 × 1.98 = 2,296.8 before rounding.
