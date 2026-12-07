# Nanally combat mechanics

Native owner `character:1010`, Anima. [Execution rules](../../../../openspec/specs/characters/nanally/reference.md) define the dummy model.

## Damage, energy, Esper Cycle and Break

`DT_SkillDamageData` provides the [typed coefficients and packet values](../../../../crates/data/src/native_damage/nanally.rs). Totals below assume every direct packet lands. Charge and Cycle totals are raw values before recipient efficiency. Break is per affected dummy before Break Efficiency.

| Action | Damage instances | Ultimate Charge | Esper Cycle | Break |
| --- | ---: | ---: | ---: | ---: |
| Five Normal stages | 1 + 1 + 3 + 7 + 2 | 16.599 | 27.701 | 3.299 |
| Heavy 1 | 2 | 2.827 | 4.704 | 0.561 |
| Heavy 2 | 3 | 4.163 | 6.928 | 0.826 |
| Heavy 3 | 1 | 6.111 | 10.169 | 1.213 |
| Aim | 1 | 0.7 | 1.1 | 0.1 |
| Plunge | 1 | 2.5 | 4.2 | 0.5 |
| Critical Riposte | 1 | 4.2 | 6.9 | 2.5 |
| Skill | 5 | 6.3 | 10.4 | 1.3 |
| Burst | 7 | 0 | 0 | 1.498 |
| Support | 1 | 7 | 0 | 2.5 |
| Underboss, Fair Duel, A3 | Per attack | 0 | 0 | 0 |

A held opener also contributes any direct Normal or Riposte hits it completes. Plunge height scales only the direct landing damage. A packet with positive settled HP loss grants Ultimate Charge once across recipients. The owner gets the full raw amount and each living ally gets 0.6×, before their own Charge Efficiency. Cycle fills only the source owner's 100-point meter, using separate Cycle Gain Efficiency. Break applies to each hit dummy with an authored gauge. A1 is a separate self-only energy grant.

The frozen dispatch maps bind direct Skill, Burst and Support to spheres with `MaxCount=10`. Normal, heavy, plunge and Riposte use ranges that inherit `MaxCount=10` from `BP_PlayerType_DamageBoxBase`. The simulator treats all living dummies as in range and uses declaration order with the designated player target first.

## Skill and Underboss

Skill deals five hits and grants Authority (+30 percentage points CRIT DMG) after the first hit. Authority lasts 12 seconds at A0 and ends on switching out. A live Authority can be ended via the Skill input after a separate two-second lock. This input selects the montage-free `GA_Nanally_RemoveSkill` utility. The ordinary 16-second cooldown starts at its montage marker and keeps running after removal.

Burst spends 100 energy, starts a 15-second cooldown and deals seven direct hits before summoning Underboss. The summon lasts six seconds, or nine with A2. Its follow-ups use the Burst talent captured at summoning, while ATK and damage modifiers are sampled at impact.

| Coordinating input | Underboss damage packets |
| --- | --- |
| Normal stages | 1 / 1 / 2 / 3 / 2 |
| Heavy sections | 1 / 3 / 3 |
| Skill | 5 |
| Plunge, Critical Riposte, Support | 1 each |

Each row refers to a later qualifying input. The direct Burst and summon creation issue no Cat hit. Coordinated Skill has its own ten-target sphere. The simulator uses a ten-target cap for the other Cat area attacks and one living recipient for Cat Support. Aim creates no Cat attack. Underboss costs no separate resource.

## Passives and awakenings

| Unlock | Combat effect |
| --- | --- |
| Breakthrough 2 · More Than Passionate | New party Blossom Buds capture ten Vita Pistil emissions at 1-second intervals, starting one second after birth. The reaction retains its own level and Cycle Intensity. |
| Breakthrough 4 · Fair Duel | While Nanally is active with Authority, settled party Esper Cycle damage can trigger a single-target follow-up every 2 seconds. It scales with Normal talent (60% ATK at level 1). |
| A1 | A qualifying follow-up grants 2.5 raw Ultimate Charge to Nanally, subject to Charge Efficiency and a shared 1-second cooldown. |
| A2 | Underboss lasts 3 seconds longer. |
| A3 | With Authority, Nanally's damage can trigger a single-target Normal-scaled follow-up (50% ATK at level 1) with a 1-second cooldown. |
| A4 | Underboss packets gain 100 percentage points in the damage-bonus zone. |
| A5 | Follow-ups add 2% base-ATK scaling per stack, up to 20%. The stack effect is infinite and clears on field exit, combat exit or defeat. Its configured 15-second magnitude does not set expiry. |
| A6 | Authority captures a 15-second duration in combat or 20 seconds outside combat. |
| Resonance 3 | Three selected awakenings add one level each to Normal, Skill and Burst. |
| Resonance 6 | Six selected awakenings add 15 percentage points of general damage bonus. |

The passive and awakening bindings come from `DT_CharacterAbilityEffectConfig`, `DT_ReactionExtendDataTable`, `1010AwakenEffect` and `DT_NanallyEffectFigure`. B4 binds `Buff_Nanally010_Level1` and A1 binds `Buff_Nanally010_Passive2`. A5 uses the duration policy and stack limit of `Buff_Nanally010_Lv5_AtkUp`. The model counts one performed Cat group for A1/A5. The native shared `Con_Nanally_Lv5` receives damage events, so the counting unit for multi-hit and multi-target follow-ups remains unverified.

## Timing and limits

- The [action clock](../../../../crates/content/src/characters/nanally/clock/profile.rs) projects montage offsets at rate 1 through actor-local contact pauses. The saved October client and `nanally-current` ability bindings reach separate grounded montages for each stage. The `BP_JumpSection` windows for Normal 1, 3 and 4 open their next grounded Normal at 242827, 633521 and 981498 µs in this model. Normal 2's Melee3 notify requires `Buff_Lacrimosa_GiveMeleeModA` on the montage owner, so Nanally uses her existing 870241 µs completion gate for stage 3. Normal 5 also uses completion to restart. Existing hold checks still apply to buffered or held inputs.
- Ordinary front Dodge opens Skill at progress zero and Jump at 99015 µs. Critical front Dodge opens Skill at 408630 µs and Jump at 99014 µs. These are voluntary `BP_CanBreakSkill` windows in `Nanally_EvadeForward` and `Nanally_PerfectEvadeFront`. Paid Dodge stamina and cooldown still apply. The Dodge-to-Normal and Critical Dodge-to-Riposte notifies carry frame and trigger-delay inputs whose native interaction remains unresolved. Their timing retains the existing fallback, and back Dodge has separate client windows outside the modeled front inputs.
- The held branches use source hold predicates and the authored real release. Heavy 2 and Riposte open Skill at progress zero, and Riposte also opens Jump at zero. The Riposte protection effects and voluntary input windows use separate asset bindings. Heavy 3's restart and Riposte's Melee3 request carry a native trigger delay, so an earlier tap transition remains unverified. Plunge landing starts a separate action clock at authored touchdown.
- QTE and Burst retain their direct `BP_CantChangePlayerNS` locks through 1083416 and 3583025 µs of montage progress. Burst input also waits for cinematic release. Shared switch cooldown and incoming QTE readiness still apply. Direct switch after a grounded Normal, held branch, Aim, Dodge, Riposte, Skill, Plunge or plain entry lacks a confirmed exact opening marker. Current completion or input-lock fallbacks remain model policy. Skill's Jump and completion both resolve at 1164219 µs in the reached profile, so the Jump-based switch assumption supplies no earlier opening. `AnySkill` binds ability recovery and the Move marker is used by the existing movement fallback.
- Aim settles at `Fire_LoopAim`’s projectile request. Flight and native Aim entry/exit remain unresolved, as do the separate `Appear`, `AppearMelee` and parry-entry selectors.
- Cat montages carry independent hit markers. `NanallyCatSkill` starts its first hit at 48.290ms of Cat montage progress, while the simulator settles all five Cat hits at the player's first Skill impact. The mapping from Cat montage progress to combat time, cancellation and some Cat recipient rules still need runtime evidence.
- Settled hits and committed costs survive legal cancellation. Pending owner montage deliveries and unlaunched modeled Cat groups cancel with their action. Underboss itself keeps its clock, generation and Nanally attribution through field exit. Authority and A5 clear on exit. The saved notify data leaves the fate of an independently playing Cat montage after its owner exits unresolved.
- New Buds currently require a living Nanally. Her passive's native global carrier has `CheckSourceDeath=false`, so eligibility for new Buds after her defeat remains uncertain.
- `Buff_Nanally_ExtraAtkTimes` and `GE_Nanally_CallElement` exist in the assets. The inspected combat montages and awakening bindings do not establish an active caller for their counter or projectile routes. The model omits both.
- Wall-running and Underboss's pull require geometry. Plunge uses authored flight time and height bonus. No explicit Parry route or distinct approach/entry Normal is modeled.

## Relative combat timer binding

`Nanally_UltralSkill` releases cinematic pause at its `Common.EndAbilitySkill` marker, 3.584608 montage seconds. Admission opens the pause, and interruption or defeat can end it earlier. Buffs and Underboss follow their respective clocks. See [shared clock composition](../../shared/clocks-and-action-timing.md).
