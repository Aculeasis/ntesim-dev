# Devil's Blood: Curse

`set:Suit3`

## Set bonuses

> Epic (2): Psyche DMG +10%.

> Legendary (4): Increases wearer's DMG by 18%. The bonus becomes 36% against units affected by Nova or Stain.

## Simulator behavior

`sets.devils_blood_v1` adds the first 18% to every eligible wearer packet. At delivery, any live status on that packet's selected target carrying either native tag adds the second 18% once. This follows the tooltip's target condition and the serialized tag container. Status source and stacks do not multiply the bonus; simultaneous Nova and Stain still give 36% total.

Unrelated tags, statuses on another dummy and statuses expiring at the packet timestamp do not qualify. Switching preserves the wearer's pending packets and never lends the set bonus to the new active actor. The passive creates no timer or ICD; it observes the status lifecycle already managed by the engine.

## Open questions

The target-tag check is an inference. The time at which the native reaction-result getter captures and evaluates the tags remains unverified.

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

`Buff_Equipment_Psyche_4` `/1/Properties` has an infinite additive `DamageUpGeneralBase` modifier using `CT_Equipmentbuff:Psyche_4_1`, plus one conditional additive modifier using `Psyche_4_2` and `Con_Equipment_Psyche_4`. The condition's `/1/Properties/Tag Container` contains `Ability.Player.Buff.Reaction.HunXiang` and `Ability.Player.Buff.Reaction.AnHun`. These exact fields are retained in effect parameters (effect_parameters.jsonl). The recovered function also calls native `GetReactionResultType`; [reaction classification](../../shared/cycle-source-findings.md#reaction-result-classification) owns that mapping, without proving its native capture/evaluation timing.

[Rust implementation](../../../../crates/content/src/sets/devils_blood)

## Checks and calculations

Both 18% terms join the ordinary damage-bonus zone, alongside static damage/element bonuses. ATK 1000, coefficient 1, DEF factor 1/2, RES factor 4/5 and another 25% damage bonus give `400*(1+.25+.18)=572`, or `400*(1+.25+.18+.18)=644` while affected. Multiplying `400*1.25*1.18` would incorrectly give 590. Native two-piece Psyche10% remains static and is not re-added by this adapter. Existing True-damage bonus bypass remains intact.

Native equipped builds and Studio/source declarations bind both curves and preserve parameter receipts; two-piece-only builds do not install the four-piece adapter. Qualified Cycle switches now automatically produce Nova/Stain target tags. Rust reaction tests exercise both automatic branches, including Stain's separate multiplier and Twinflight's live CI, while full native/WASM/Worker source fixtures cover continuing applications and expiry.

`crates/content/src/simulation/tests/devils_blood.rs` runs full packet settlement with the independent 572/644 oracles, teammate-owned statuses, either/both tags, target isolation, half-open expiry and delayed off-field delivery. It also checks source curve receipts, parameter-unit failures, invalid/duplicate equipment binding and the ordinary Mint source-build ratio `1.43/1.25=143/125`. The native build suite checks declared set counts and static two-piece preservation. `web/tests/weapon_worker_parity.test.mjs` compares full native/WASM/Worker reports, aggregation and replay for two/four-piece source builds; mechanics arithmetic remains exclusively in Rust.
