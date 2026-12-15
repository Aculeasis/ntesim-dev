# Devil's Blood: Curse

`set:Suit3`

## Set bonuses

> Epic (2): Psyche DMG +10%.

> Legendary (4): Increases wearer's DMG by 18%. The bonus becomes 36% against units affected by Nova or Stain.

## Simulator behavior

`sets.devils_blood_v1` adds the first 18% to every eligible wearer packet. At delivery, any live status on that packet's selected target carrying either native tag adds the second 18% once. This follows the tooltip's target condition and the serialized tag container. Status source and stacks do not multiply the bonus; simultaneous Nova and Stain still give 36% total.

Unrelated tags, statuses on another dummy and statuses expiring at the packet timestamp do not qualify. Switching preserves the wearer's pending packets and never lends the set bonus to the new active actor. The passive creates no timer or ICD; it observes the status lifecycle already managed by the engine.

## Open questions

The source reaction getter can also satisfy the condition. Its native lifetime and evaluation timing remain unknown, so the simulator uses the tooltip’s target condition alone.

## Client evidence

### Two pieces

- Modifier pack `DT_EquipmentModifyData` → `Psyche_2`.
- Static contribution `DamageUpPsycheBase=10.0%`.

### Four pieces

- Buff class `BlueprintGeneratedClass'Buff_Equipment_Psyche_4_C'`.
- **Curve Parameters from `CT_Equipmentbuff`**:
  - `Psyche_2` = `[0.1]`
  - `Psyche_4_1` = `[0.18]`
  - `Psyche_4_2` = `[0.18]`

`Buff_Equipment_Psyche_4` `/1/Properties` has an infinite additive `DamageUpGeneralBase` modifier using `CT_Equipmentbuff:Psyche_4_1`, plus one conditional additive modifier using `Psyche_4_2` and `Con_Equipment_Psyche_4`. The condition's `/1/Properties/Tag Container` contains `Ability.Player.Buff.Reaction.HunXiang` and `Ability.Player.Buff.Reaction.AnHun`.

Either target tag qualifies. Without either tag, the condition also accepts reaction result 4 or 5 from a player source. These correspond to Nova and Stain in the [reaction classification](../../shared/cycle-source-findings.md#reaction-result-classification). A trace with an untagged target during reaction delivery could distinguish the fallback from the modeled tag check.

[Rust implementation](../../../../crates/content/src/sets/devils_blood)

## Checks and calculations

Both 18% terms join the ordinary damage-bonus zone, alongside static damage/element bonuses. ATK 1000, coefficient 1, DEF factor 1/2, RES factor 4/5 and another 25% damage bonus give `400*(1+.25+.18)=572`, or `400*(1+.25+.18+.18)=644` while affected. Multiplying `400*1.25*1.18` would incorrectly give 590. Native two-piece Psyche10% remains static and is not re-added by this adapter. Existing True-damage bonus bypass remains intact.

Native and Studio/source four-piece builds record both curves. Two-piece builds retain only the static Psyche bonus. Qualified Cycle switches apply Nova or Stain to the target. Stain's separate multiplier and Twinflight's live CI are independent of this bonus.

For [Mint](../../../../crates/content/src/simulation/tests/devils_blood.rs), the ordinary damage ratio is `1.43/1.25 = 143/125`. Either tag qualifies regardless of teammate ownership. Both together grant only one conditional bonus. Delayed off-field hits use the individual target's status at delivery, excluding expiry.
