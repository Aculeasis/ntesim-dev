# Choosing a counterexample

Use the cases that could change this character's rotation. Hold unrelated inputs and the seed fixed. Check what existing tests actually assert. For instance, a test with one target and one with two can both pass when the kit samples the target count too late. Let one dummy die between the scan and the Ultimate. Predict which variant and follow-up packets should land on the survivor.

## Builds and damage

- Compare a node alone, a [nonconsecutive selection](../../../../openspec/specs/runtime-content/spec.md#requirement-character-selection-and-progression-gates) unlocking resonance without it and a selection with both. Check purchased and effective levels, including Support and replaced attacks. Test a passive before the owner's first input.
- Separate caster, stat source, elemental source and damage owner. Vary one actor's stats or let a buff expire between cast and impact. A second bonus can distinguish a change to the coefficient, the additive damage zone or final damage.
- Put the lowest absolute HP and lowest HP percentage on different dummies. Does the effect select then test eligibility, or filter then select? Compare damage recipients with resource recipients and per-target stacks.

## Input and time

- Try the same button on the opener, after a qualifying Support switch and on ordinary re-entry. Check its resolved variant, cooldown start and next legal input. A free recast may still depend on the paid cast's timer.
- Compare automatic timing with an exact press around the relevant marker. Change only the next input or owner state, such as a tap versus a hold after Riposte. Check the destination section as well as the timestamp. A recorded switch bounds a window without proving the earliest press.
- Switch or interrupt just before and after emission. Separate costs, contacts, cooldown markers and launched work. Cross an allied cinematic or Time Stop when the [clocks](../../../../docs/mechanics/shared/clocks-and-action-timing.md) could disagree. Let the last tick settle or assert the cutoff.
- Use a default input followed by a variant to catch a reused [prepared action](../../../../docs/ARCHITECTURE.md#changing-a-scheduled-action). Try an illegal flag and check rejection before payment or cancellation. Where saved commands select packets, check that replay cannot grant a branch the live script could never enter.

## Resources and team effects

- For a multi-hit action, add a second target. Derive damage, Break, Ultimate Energy, Esper Cycle and personal grants independently. Check grouping per cast, contact, target or reaction. Compare a hit with zero HP loss to one with positive loss when the wording matters.
- Follow a grant from attacks, reactions, allied kits or equipment. Try fractional carry, partial overflow and a full gauge. A grant of 20 into 45/60 credits 15 and overflows 5. Which amount triggers a passive? Check the [ledger](../../../../docs/mechanics/shared/energy-accounting.md) and the displayed event.
- Compare a direct action with an automatic follow-up carrying similar tags. Check buff recipients and kill credit. Distinguish triggering a reaction, reapplying its status and spending Cycle.
- For fields, summons and copied casts, track limits and pending callbacks through replacement, defeat or revival. When Hotori can copy the action, separate the original recording from playback. Which variant, source stats and clock apply? Does playback incorrectly charge the original cost again?
