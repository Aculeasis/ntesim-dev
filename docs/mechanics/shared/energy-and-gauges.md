# Energy, Cycle and stamina

Use [energy accounting](energy-accounting.md) for delivery, carry and overflow. This page covers which events generate resources and separates the applied model from client evidence.

## Energy recipients and packet eligibility

Only living actors that accept shared hit energy participate. The eligible owner gets the full raw `ChargeAdd`. The [`DT_SkillTeamChargeRelationData` matrix](../../../crates/content/src/simulation/energy/relations.rs) gives each eligible teammate 3/5, even for the same element. [Hotori](../characters/hotori/time-stop-resource-and-cooldown.md#energy-and-recording) and [Shinku](../characters/shinku/action-damage.md#ordinary-hit-ultimate-energy) can supply these teammate grants, but their own gauges use separate rules and receive no share from their own or allied hits.

For [Mint](../characters/mint/action-damage.md), an eligible packet must cause positive HP loss and pays once across recipients. [Iroi's tap Skill](../characters/iroi/actions.md#tap-skill) uses effect application instead. Its 10 Charge survives a hit of 0.05 exact damage at 1,000 ATK and half defense that rounds to zero HP loss. This is a modeling inference. No delivery means no grant, and positive HP loss cannot pay twice.

The [published calculation](https://www.reddit.com/r/NevernessToEverness/comments/1tlwa1w/translated_info_from_china_on_damage_formulas/) and source ASC getters and mutations support a separate Cycle pool per owner, capped at 100. Only Ultimate Energy uses the team matrix. For ten dummies, Mint's two Skill packets supply 4.9 raw Ultimate and 8.2 raw Cycle. [Mint R6](../characters/mint/action-damage.md#awakenings-and-resonances) adds 2 Cycle once, giving 10.2. Running a mutating calculator for both prediction and application would double that grant.

### Support switches

For a standard qualified Support switch, the model follows the [cycle guide](https://neverness.app) and requires a living outgoing actor with at least 100 Cycle, a distinct living incoming actor, a living locked target, legal switch timing, and a compatible adjacent element pair. Spend outgoing 100 atomically on admission, retain incoming pool, invoke the incoming Support once and create the pair's reaction on the locked target. Same-element/nonadjacent switches are ordinary switches and do not spend/trigger Support. A failed switch spends nothing; a committed Support miss does not refund. A later third-element switch must satisfy the same live admission and the already active pair-state prerequisite; it is not a free fabricated third reaction. No separate numeric Support cost is inferred from an omitted `AbilityHeterochromeCost` scalar. Countercheck: outgoing 100/incoming 37 becomes 0/37, not outgoing 100/incoming 0 and not both 0. A same-element switch preserves 100/37. [Lacrimosa’s A6 free entry](../characters/lacrimosa/action-damage.md#free-support-entry) takes priority over payment on eligible Nova and Scorch returns. It consumes the permission and preserves both pools even at 100/37.

### Account stamina

The [combat-stamina guide](https://gamewith.net/nte/75694) distinguishes the white combat bar from Pixels/City Stamina and describes a cap that varies with account progression. The simulator therefore uses a [complete declared profile](../../NTE_DSL.md#shared-stamina) or none. Partial profiles fail at compilation even if no action would spend stamina.

Each spend starts or refreshes a two-second recovery delay on the World clock. After the delay, balance becomes `min(cap, previous + rate × eligible elapsed time)`. Switching preserves the shared account. Mint's hold suppresses recovery from spin entry until exit without removing other suppressions. The generic carrier below supports the duration. Its application and refresh behavior are model assumptions. The [default dash recovery](../../../crates/content/src/simulation/inputs.rs) of 0.5 s is a fallback where the owner supplies no override. It is separate from the paid dodge cooldown and has no measured native cancel time.

A paid Dodge spends `15 × use_efficiency` and starts a 0.9 s cooldown. A declared Critical Dodge success then restores 15 flat stamina once, capped at capacity. The spend and recovery delay remain in force. A parry alone gives no restoration. For example, with 20 of 40 stamina and use efficiency 0.5, the spend leaves 12.5 and success brings the account to 27.5. Starting at 40 instead, only 7.5 fits. The restoration cannot fund admission.

Ordinary `GA_*_Evade` routes use `HTAbilityStrengthCost` and require `Buff_ExtremeEvade` for successful jumps. Zero inherits those checks from `GA_Female051_Evade`. The cost comes from `DT_GameplayAbilityCostData.GAStrengthCost` and the cooldown from `GE_CoolDown_Evade`. Blackbird's evolved route shares the ordinary cost by model assumption. Its own cost row is absent. The common buff's self-directed begin event adds `Buff_ExtremeEvade_EnergyAdd`. Its `StrengthExecution` adds 15 to the source snapshot of `SkillCoefficient`. The modifier ignores targets tagged `Ability.Player.Mint.Upgrade.Level1`, granted by the older `Buff_Mint019_Level1`. The current `1019AwakenEffect1` selects `Buff_Mint019_Level1_New`, which does not grant that tag. The model applies the same restoration to current Mint builds. The native server check in `CheckStrengthCostGameplayEffectComponent` and the execution's final settlement remain unverified.

At unit cost, two full [Mint holds](../characters/mint/action-damage.md) consume `2 × 30 × 2 = 120` stamina. For an illustrative cap of 200, balance 198 and recovery 20 per second after a spend at zero, the balance stays 198 through second 2 and reaches 200 at 2.1. Another spend at second 1 postpones recovery until second 3.

## Native packet Cycle ledger

[Packet accrual](../../../crates/content/src/simulation/cycle.rs) requires a living owner, positive HP loss and an eligible bound `HeterochromeAdd`. Count a grouped packet once across recipients. Ungrouped packets require the aimed target. Apply `cycle_gain_efficiency` (default one) separately from Charge Efficiency. Keep exact carry through cap, overflow and spending. Missing rows and explicit zero remain distinct. An activation fill such as [Blackbird's ordinary Skill](../characters/blackbird/action-damage.md#cycle-gain-and-skill-fill) has its own admission rule.

These independent calculations assume unit efficiency and no starting carry.

- [Nanally](../characters/nanally/action-damage.md#damage-energy-esper-cycle-and-break) starts at zero. Four Normal chains give `4 × 27.701 = 110.804`. Spend 100 and add 1.9. The ledger shows 112 whole granted, 10 overflow, 2 remaining and carry `88/125`.
- [Zankou](../characters/zankou/action-damage.md) starts at 100 from the entry passive. After spending it, two Normal chains give `2 × (2.405 + 1.958 + 6.193 + 9.905 + 14.339) = 69.6`. Heartwrench adds `0.833 + 10.491 = 11.324` once across targets. Its periodic packets grant zero.
- [Baicang](../characters/baicang/action-damage.md) gains `4 × 29.4 = 117.6` from four chains starting at zero. Before spending, the pool holds 100 with 17 overflow and 0.6 carry.

## Client evidence and open questions

### Account pool and recovery evidence from October 18

The read-only fields `.team.stamina` and `.team.staminamax` require a profile and preserve exact fractional values.

The [continuing example](../../../examples/stamina-dodge-cycles.nte) starts at 30 of 40 with recovery 5/s and spends 15 at 0, 0.9 and 6 s. The second spend postpones recovery until 2.9 s. The balance just before the third spend is 15.5. At 12 s the balance is 20.5. At the 15 s endpoint recovery totals `(6 − 2.9 + 15 − 8) × 5 = 50.5`, leaving `30 + 50.5 − 45 = 35.5`.

The expansion bundle's `Buff_Player_StrengthDelayRecover#/1/Properties` declares HasDuration with explicit duration scalar **2.0** and owned tag `State.Property.ZeroPauseRecoverStrength`; `/2` grants that same tag. No Blueprint body or resource modifier establishes the tag consumer, application caller, refresh rule or resulting recovery amount. This is a located recovery-pause carrier, not proof that every attack pauses stamina recovery for two real seconds. Mint's hold-specific `StrengthGetEfficiency=0` carrier is a separate path in her owner card. Native stamina settlement/recovery still requires the reached consumer or an attributable independent ledger.

### Support activation metadata

The initial `GA_QTEBase#/9` activation component has **ActivationCondition=20**. Native enum metadata now establishes the activation-condition labels/ordinals, including LockedTarget=2 and QTE=4, but 20 is not an ordinal. A bit-position mask is a candidate interpretation only. The named `GAComponent_CheckActivateCondition` native consumer must establish decoding, AND/OR policy, target availability and QTE readiness. Empty `AbilityHeterochromeCost` Properties in base/Mint QTE still do not supply effective cost, threshold, deduction or refund. The metadata probe resolves labels, not the still-open Support legality/ledger.

### Resource calculators with mutation, October 18

The initial bundle's warning-free `Cau_ParryAddCharge` and `_boss`, both `CustomCalculateBaseMagnitude#/2`, cast **OwnerActor** to a player and directly call that owner's ASC **AddHeterochromeValue(50)** and **(100)** respectively, then explicitly return **0**. `Buff_Parry_CommonPlayerProperty` and `_boss`, both `#/2/Properties/Executions`, select these helpers as Source/snapshot PParameter1 magnitudes for **HeterochromeExecution**. Zero returned magnitude therefore does not mean zero resource request, and calling the calculator twice to predict a result would issue two mutation requests. Native boss/ordinary carrier selection, caller frequency, efficiency/clamp, deduplication and delivery are still unknown; these are not universal rewards for every dodge or an Ultimate Energy grant.

`Cau_Female051SkillAddCharge#/2` reads `DT_Female051EffectFigure:Female051_SkillEnergy` at coordinate 0 (**100**), calls AddHeterochromeValue and returns zero. The initialized local value 50 is unused. Both `Buff_Female051_AddEnergy#/2` and `Buff_BlackBird_AddEnergy#/2` reference the calculator in HeterochromeExecution. Callback multiplicity, effective context and settlement remain open. [Blackbird's carrier](../characters/blackbird/malice-and-coordinated-damage.md#reached-hybrid-server-activation-and-execution-fields), [Mint R6](../characters/mint/action-damage.md#awakenings-and-resonances), [Fadia's curve](../characters/fadia/action-damage.md#damage-and-resources).

### Unresolved resource triggers

Open questions include missing source delivery events, per-cast versus per-connected-hit versus per-recipient scope, miss/death/switch behavior, native duplicate suppression, source-specific efficiency/carry/fill policy, gauge clamping and read-before/after-consumption order. A saved `ChargeAdd`/`HeterochromeAdd` scalar or missing cost row does not supply these policies.

See [energy settlement](energy-accounting.md) for carry and recipients. Treat each owner's direct-packet evidence separately from its dispatch conditions. A missing cost row cannot establish a free action.

The permanent owner tables resolve base-cost and configured-component availability. In particular, [Hotori's native cost/pause consumers](../characters/hotori/time-stop-resource-and-cooldown.md#reached-native-cost-and-pause-boundary) are identified despite omitted cost-subobject Properties; [Blackbird's hybrid-server activation and HeterochromeExecution declaration](../characters/blackbird/malice-and-coordinated-damage.md#reached-hybrid-server-activation-and-execution-fields) are available. Resume at those native consumers, not by searching again for the already-saved cost/gauge scalar rows. A known activation reference is not proof of final resource mutation.

Revisit this rule when evidence includes a compatible reached producer/consumer graph or a reviewed explicit source policy. Verify an empty-energy continuing rotation, independent recipient efficiency/fractional carry, overflow, delayed off-field hits and later Ultimate spending. Fractional timeline/report expansion for already-known rules is implementation work, not research evidence.

### Custom charge mutation parameter boundary

Linko's `ModifyLogicCustomChargeValue(0, Clean)` call belongs to the separate Modulation meter. Its native mutation logic is unresolved. The [Linko model](../characters/linko/action-damage.md#resources-and-progression) spends stored points on Full-Frequency Pulse.
