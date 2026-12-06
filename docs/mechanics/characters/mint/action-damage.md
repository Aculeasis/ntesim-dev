# Mint

The October `Mint_Melee_001..004` and `Mint_AppearMelee` JumpSections bind Normal continuation at 365930, 198526, 632137 and 199483 µs, and entry continuation at 365931 µs. The clock applies reached source pauses. Approach and terminal restart use ordinary completion. Hold release, paid dodge, redirect and authorized riposte retain their current distinct gates. The relation between live approach geometry and the playable prefix remains unverified.

Mint (`character:1019`) deals ATK-based Anima damage. The [Rust packet table](../../../../crates/data/src/native_damage/mint019.rs) contains the 22 used rows from the Global client's `DT_SkillDamageData` and their full talent curves. `1019AwakenEffect1`, `DT_MintEffectFigure` and the reached ability/effect maps supply the owner effects. The [reviewed A0 build](build-candidate-context.md) records a separate static configuration.

## Damage, energy and Break

Values are per packet, before efficiency, recipient sharing and caps. The multiplier is at talent level 8. Packet names omit `GE_Player_Mint_`.

| Action | Packet suffixes in order | ATK multiplier | Ultimate Charge | Esper Cycle | Break |
| --- | --- | --- | --- | --- | --- |
| Normal 1 | Melee1_Damage_New, Melee2_Damage_New | .178, .396 | .578, 1.283 | .966, 2.142 | .116, .257 |
| Normal 2 | Melee3_Damage_New | .291 | .943 | 1.575 | .189 |
| Normal 3 | Melee4_Damage_New, Melee5_Damage_New | .449, .584 | 1.455, 1.893 | 2.429, 3.161 | .291, .379 |
| Normal 4 | Melee6_Damage_New | .315 | 1.023 | 1.708 | .205 |
| Normal 5 | Melee7_Damage_New, Melee8_Damage_New | .437, .896 | 1.417, 2.907 | 2.366, 4.853 | .283, .581 |
| Hold opener | Evade1_Damage ×3, Evade4_Damage | .485 ×3, .800 | 1.418 ×3, 2.335 | 2.361 ×3, 3.888 | .282 ×3, .465 |
| Hold spin | Evade5_Damage, up to 30 hits | .228 | .667 | 1.111 | .133 |
| Plunge | AirAttack1_Damage | 1.114 | 3.300 | 5.400 | .700 |
| Critical Riposte | PerfectEvadeAttack_Damage | 2.982 | 4.400 | 7.300 | 2.500 |
| Redirect Skill | Skill1_Damage_New ×2 | 1.542 each | 2.450 each | 4.100 each | .500 each |
| Burst | UtraSkill1_Damage_New through UtraSkill7_Damage_New | 2.273, 1.008 ×5, 6.401 | 0 | 0 | .249, .110 ×5, .700 |
| Support | QTE1_Damage | 3.428 | 8.400 | 0 | 2.500 |

- Each packet hits eligible living dummies once. The shared [Ultimate Charge ledger](../../shared/energy-accounting.md) and Cycle ledger count a connected attack group once across dummies. Ultimate Charge uses the owner's and each eligible teammate's own efficiency/carry, with the Anima team-share coefficient .6. Cycle uses Mint's own pool. Break applies to each hit dummy with a [declared Break profile](../../shared/dummy-targets.md#break-and-incoming-damage).
- An uninterrupted five-stage Normal chain supplies 11.499 Charge and 19.200 Cycle, with 2.301 Break per target at unit efficiency. The full hold section supplies 26.599 / 44.301 / 5.301. Skill supplies 4.900 / 8.200 / 1.000. Burst spends 100 Ultimate Charge on admission and contributes 1.499 Break per target.
- Support performs one packet on an engine-qualified switch, using the outgoing participant's shared Cycle payment. Normal stages loop through 1–5. Entry and approach replace stage 1 and advance the chain. An input-start gap over 2s, another ability or field exit resets it.
- Hold spends from the account stamina pool. Its four opener hits have no separate debit. Wind suppresses stamina recovery from montage progress 1.416667s. Each of the 30 spin opportunities costs 2 stamina scaled by use efficiency, including misses. Release or inability to pay enters End before further damage. Natural End starts at progress 5.410s and adds .616639s of recovery. The named tenacity cue can pause the hold-end timer independently of other timers.
- Plunge requires Jump and a declared landing. Its single landing hit scales by `1 + fall_damage_bonus` with bonus in [0, 1]. Critical Dodge arms one Riposte for the next Basic. An explicit successful parry during paid Dodge selects the Back section after 20ms. Back and Front have no damage packet of their own.

## Awakenings and resonances

| Selection | Effect in the simulator |
| --- | --- |
| A1 Task Force Operation | A connected Critical Riposte clears a running Skill cooldown. The first successful reset starts a nonrefreshing 3s guard. |
| A2 Re-examination | Both Redirect Skill hits get +40 percentage points in the general damage bonus zone. |
| A3 Attendance Bonus | Allied Blossom or Hexed activation gives living Mint +15% ATK for 15s, including off field. Reapplication refreshes one instance. |
| A4 Lunch Break | Mint gets +12 percentage points of CRIT Rate while there is at most one living eligible dummy. Re-evaluated for each packet. |
| A5 First Instinct | Redirect Skill's `Display.1` grants +25 percentage points of CRIT DMG for 6s. A new application refreshes the buff. It persists on field exit. |
| A6 Elite Member | Mint's damage gets +15 percentage points in the damage bonus zone against a target at or below 40% HP immediately before the packet. |
| R3 Minty Bubble Tea | Three selected nodes give +1 effective level to Normal, Skill and Burst. Support uses its own level. |
| R6 | Six selected nodes make Redirect Skill's `Display.1` add 2 flat Esper Cycle to Mint once. The effect requires reaching the event and works on a miss. `Cau_Mint019Advance6_AddCharge` calls owner `AddHeterochromeValue(2)`. |

The A3 descriptions specify Blossom or Hexed. The asset parent declares `BUFF_EVENT_QTE_BEGIN_ALL_PLAYER`. The native dispatcher and buff refresh rules remain unverified. A4 models `LockRange_MintPas2` under the all-in-range dummy convention. The native query has radius 500 and a result cap of 10. A6 uses the explicit `LessEqual` asset predicate at 40%, while the description says “below”.

## Passives

- **Blossom Enhancement (breakthrough 2).** `DT_ReactionExtendDataTable/1019` adds 400 units to Vita Pistil damage radius. All eligible dummies are already in range, so the simulator gives it no numeric effect. The source supplies no replacement damage row.
- **Field DEF (breakthrough 4).** Mint gains +20% DEF on initial field assignment and later entries, and loses the buff on exit or defeat. Authored attacks with `basis=before_defense` read the live value. The companion 30% interruption resistance is unmodeled because interruption is an explicit scenario outcome and the game's armor calculation is unverified.

## Skill and Burst timing

The [native clock](../../../../crates/content/src/characters/mint/clock.rs) projects montage offsets at a nominal rate of one source unit per real second and applies actor-local hitstop on contact. Native playback rates and undocumented hitstop defaults lack live measurements.

| Action | Nominal offsets from input (s) | Recovery (s) |
| --- | --- | --- |
| Skill | Cooldown notify .182791, A5/R6 `Display.1` .199568, hits .200178 and .515924 | .868323 |
| Burst | 1.615911, 1.754891, 1.937954, 2.143918, 2.260660, 2.427269, 3.499036 | 3.907992 |
| Support | .739424 | 1.366703 |
| Riposte | .227216 | .443505 |
| Plunge | .064514 after landing | .333451 after landing |

Skill starts its 6s world cooldown at its notify. An explicit interruption before that notify starts a 3s cancel cooldown. Interrupting before `Display.1` cancels A5 and R6. Each connected Skill hit adds .0495s of lost montage progress, so a connected two-hit cast recovers at .967323s. The scheduled packet-only adapter applies the cast effects on admission because that adapter has no montage phase.

Burst starts its 15s cooldown on admission. Its switch gate opens at montage progress 3.792167s. `Mint_UltraSkill/Common.EndAbilitySkill` at 3.903489s supplies the separate [cinematic pause release](../../shared/clocks-and-action-timing.md). Cancellation or defeat clips the remaining pause and pending montage events.

## Limits

- Native stamina settlement is unmeasured. The hold model uses the reached −2 cost calculator for each spin opportunity. The client also has display values of 38 stamina per second and 6s, which do not establish the per-event debit. Account capacity and recovery are scenario inputs.
- The hold-to-Skill cancel is modeled. Native weapon clash recognition and the shared parry carriers' Cycle grants depend on unresolved trigger, target-class and recipient rules. They are outside Mint's explicit Dodge, parry and Riposte outcomes.
- The model uses each damage row's Cycle basis, including 8.2 per Redirect Skill. Its client tooltip curve is 8. Native multi-target grant eligibility and settlement still lack direct meter observations.
