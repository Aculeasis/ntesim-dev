# Iroi action and damage model

The October `Oneiroi_Melee1..4` JumpSections contain candidate offsets 466652, 984707, 649691 and 950171 µs, each with a separate 0.01 s trigger delay. The combined rule is unresolved, so the exact ordinary completion boundary remains the chain gate. Adjacent supported inputs use the finite caster clock and retain the existing Moon conditions, Dream release, held branch and bud delivery rules.

Native identity: `character:1075`.

**Responsibility:** Iroi outgoing action packets, modeled action sequencing, and owner-specific damage effects. Global source snapshot: 2026-10-04.

Healing uses Iroi’s live final ATK and the native talent ratio. Outgoing and incoming healing modifiers apply once, including A3’s eligible +36%. The gross amount rounds before the missing-HP cap. Dead sources and recipients produce no heal or equipment trigger. Source timing uses the bound Skill and QTE heal notifies and the Dream carrier. [Healing and equipment rotation](../../../../examples/wrong-gate-healing-cycles.nte)

## Damage packets

**Mixed source/checked inference, October19.** Normative over the historical partial/coincident runtime below. Reuse `DT_SkillDamageData`, `DT_OneiroiEffectFigure`, original/supplement `GA_Oneiroi_*`, `GA_Sheep_*`, `OneiroiLogicObj`, repaired projectiles and damage-trigger maps already investigated in this card, and permanent owner inputs (optional `iroi.json`). Full13-level coefficient arrays are the source rows, effective talent minus one; displayed samples are **levels1 /8 /9**. All selected outgoing damage is **Anima**, ordinary crit/DEF/RES and source category. Actual player attacks and A2 assists use **live Iroi finalATK**. Regression lamb Skill1/2 and lamb Support use **Iroi baseATK** (character+weapon, before ATK%/flat), while inheriting her live crit/bonuses/DEF-ignore/RES policy and source identity; a separate represented ally identity identifies Regression, not that ally's weapon/talent multipliers. This selected stat-inheritance inference follows the explicit current kit's “Base ATK Ratio” and [Regression review](https://neverness.app), superseding the ambiguous “inherit stats” shorthand. The Iroi-leader A4 coefficient helper changes the coefficient, not this base. It does not turn an AI class into an enemy-stat source. Player Support uses its own QTE talent; AI QTE rows have GAName=GA_Oneiroi_Skill and use Iroi Skill talent even though categoryH. Guang/Zhou select switch-element routing; their actual damage row remains Anima, not Cosmos/Incant damage inferred from the suffix.

| Damage suffix after `GE_Player_Oneiroi_` | Full action multiplicity/category | Coefficient1 /8 /9 | Raw energy / Cycle / Break per positive packet |
| --- | --- | --- | --- |
| Melee1_Damage |1 Normal1 /A |.760 /1.303 /1.407 |2.431 /4.048 /.484 |
| Melee2_Damage |3 Normal2 /A |.159 /.272 /.294 |.996 /1.659 /.198 each |
| Melee3_Damage |8 actor ticks Normal3 /A |.103 /.177 /.191 |.642 /1.069 /.128 each |
| Melee4_Damage |1 Normal4 /A |.702 /1.203 /1.299 |5.525 /9.200 /1.100 |
| Melee5_Damage |3 Normal5 /A |.258 /.442 /.478 |1.989 /3.312 /.396 each |
| Branch1_Damage |1 Gun in each Daydream stage /A |.368 /.631 /.681 |.533 /.900 /.100 |
| Branch2_Damage |1 Syringe in Daydream2/3 /A |.884 /1.515 /1.636 |3.300 /2.700 /.700 |
| Branch3_Damage |1 Trumpet in Daydream3 /A |.398 /.682 /.737 |.700 /1.100 /.100 |
| Branch5_Damage |up to35 actual Lucid Dream shots /A |.237 /.406 /.439 |.766 /.200 /.186 each |
| AirAttack_Damage |1 landing /X |.360 /.617 /.666 |2.300 /3.800 /.500 |
| PerfectEvadeAttack_Damage |1 actual Critical Riposte /Z |1.340 /2.297 /2.480 |3.400 /5.600 /2.500 |
| QTE_Damage |1 actual player Support /H |2 /3.428 /3.702 |3.900 /0 /2.500 |
| Skill_Damage |**1 separate small packet** /E |.0001 /.0001 /.0001 |**10 /0 /0** |
| Skill_Gun_Damage |1 /E |1.500 /2.571 /2.776 |.300 /.500 /.100 |
| Skill_Syringe_Damage |7 actor ticks /E |.179 /.307 /.331 |.614 /1.014 /.129 each |
| Skill_Trumpet_Damage |1 /E |1.250 /2.142 /2.314 |.200 /.400 /0 |
| UltraSkill_Damage |1 direct initial **Ivory** Burst /Q |3 /5.141 /5.553 |0 /0 /1.500 |
| UltraSkill1_Damage |1 each admitted dream pulse /Q |.250 /.428 /.463 |0 /0 /.125 each |
| GunAI_Skill1_Damage |1 per Gun Skill1 admission /E |.555 /.951 /1.027 |0 /0 /0 |
| GunAI_Skill2_Damage |**5** per Gun Skill2 admission /E |.416 /.713 /.770 |0 /0 /0 each |
| SyringeAI_Skill1_Damage |1 per Syringe Skill1 admission /E |.892 /1.529 /1.651 |0 /0 /0 |
| SyringeAI_Skill2_Damage |1 per Syringe Skill2 admission /E |1.784 /3.057 /3.302 |0 /0 /0 |
| TrumpetAI_Skill1_Damage |1 per Trumpet Skill1 admission /E |.942 /1.614 /1.744 |0 /0 /0 |
| TrumpetAI_Skill2_Damage |1 per Trumpet Skill2 admission /E |1.884 /3.229 /3.487 |0 /0 /0 |
| GunAI/SyringeAI/TrumpetAI_QTE_Guang_Damage |1 selected lamb's Cosmos-pair Support /H |2 /3.428 /3.702 |3.900 /0 /2.500 |
| GunAI/SyringeAI/TrumpetAI_QTE_Zhou_Damage |1 selected lamb's Incant-pair Support /H |2 /3.428 /3.702 |3.900 /0 /2.500 |

**Normal/Skill corrections:** use original explicitly mapped full Normal16 (1/3/8/1/3), total **6.064ATK /22.047energy /36.713Cycle /4.390Break at8**. Supplemental shorter ordinary montage tails omit2_2/2_3 and have halved end lengths, conflicting with both original full notify train and the existing independent16-packet kit; select original full mapped train, not a merged five-hit Normal2 or a silently truncated chain. Normal3 actor cap8 includes first delayed contact then seven. Direct Skill has **10**, not historical9 packets: one bound `PlayerOneiroiSkill` actor carries `.0001ATK/10energy`, alongside1Gun+7Syringe+1Trumpet. The exact native source mapping at `GA_Oneiroi_Skill#/20..23` is an actual producer, so this small packet cannot be dropped because the tooltip rounds its damage away. At8 total **6.8621ATK /14.798energy /7.998Cycle /1.003Break**. It remains ordinary fractional damage. The native clock selects effect application for its10energy award: at1000ATK/halfDEF its.05 exact damage rounds to0 integer HP loss, so requiring positive integer loss would incorrectly erase the explicitly sourced10Charge. This is a disclosed rounding interpretation of the source carrier, not evidence of a universal zero-damage energy rule. A miss/immune target grants none; area multiplicity never gives10 per dummy. Displayed9-hit tooltip totals remain the large-hit mask6.862ATK, not evidence to disable this separate source resource callback.

**Held action completeness:** Daydream charge stage1 = one Branch1; stage2 = Branch1+Branch2; stage3 = Branch1+Branch2+Branch3. At8 totals **.631 /2.146 /2.828ATK**, raw energy **.533 /3.833 /4.533**, Cycle **.9 /3.6 /4.7**, Break **.1 /.8 /.9**. Different charge stages replace each other rather than emitting1+2+3 trains from one charge. `SkillLambMap`'s one/two/three entries identify the matching Gun/Syringe/Trumpet actors; visual lamb creation and the already bound damage-trigger container are one gameplay delivery, not duplicate same-tag trains. Lucid Dream/Branch5 (and dream-free Branch55) has35 actual source notifications, **14.210ATK /26.810energy /7Cycle /6.510Break** when uninterrupted at8; authored release/cancel/exhaustion keeps only already issued contacts. It is finite source fire, not an infinite .1667 approximation. Dream removes the configured Moon payment, not damage or ordinary packet resources.

**Regression lamb attack multiplicity, selected model:** each admitted AI Skill1/QTE and Syringe/Trumpet Skill2 produces its one mapped packet once; **Gun Skill2 emits five** of its own .713Q8 row, total3.565. This current published five-shot mask independently makes all secondary AI skills grant6Moon (Gun5*1.2, Syringe/Trumpet1*6), whereas primary skills grant3 each; a single Gun2 would contradict both the explicit mask and resource symmetry. The ordinary GunSkill3 actor explicitly aliases Skill1, never adds a third distinct coefficient. Do not substitute the player's nine large Skill hits for an AI attack. Generic AI skill admission/1.5–10s configured cooldowns and Regression lifetime are specified in subsequent blocks; they are separate from packet count. A4 adds **.30 times that AI packet's own native coefficient** via CoefAdd (e.g. Gun1E8 .951+.2853=1.2363), not a general+.30 bonus and not another packet; preserve exact added arrays in the recovered A4 table below. No A4 grant to A2 assists, player's tap Skill or orphan Fantasy rows without their matching consumer.

**A2 assist:** at one selected eligible assist event choose **one** Gun/Syringe/Trumpet candidate with seeded uniform3-way choice (explicit equiprobable inference because the declared random list has no weights). Gun one `GE_Damage_sheep_gun_awaken2` coefficient2, Syringe seven `...syringe_awaken2` coefficient.2857 each (**1.9999**, not rounded2), Trumpet one `...trumpet_awaken2` coefficient2; all categoryE, zero ordinary energy/Cycle/Break. All use live Iroi ATK and A3 healing rules below. Do not add one2.0 hit on top of seven Syringe hits or arbitrarily erase the .0001 source rounding difference. Configured choice-specific first delays1.2/.3/.55 and Syringe.1period preserve a finite train. The associated heal request occurs once at assist actor creation, **1.20 liveATK** per living party member, not per each of seven contacts or on hit success. A2's5s ICD admits at most one selected actor group, even if multiple same-time team casts occur.

**Healing packet formulas, correcting historical MaxHP runtime:** selected native warning-free calculators read **current instigator GetAtk**. Before outgoing/incoming healing modifiers, QTE heal coefficient **.600 /1.029 /1.111**, tapSkill **.943 /1.616 /1.745**, one-time Burst **1.413 /2.422 /2.616**, each periodic Burst heal **.314 /.538 /.581**, A2 **1.20 at every supported skill level**. Source curve identities are the same-named `DT_OneiroiEffectFigure` rows; consumed runtime coordinates live in typed Rust healing parameters. Apply selected A3 **once** as outgoing+.36: its helper-marker multiplication and modeled outgoing stat describe the same grant and cannot both multiply the heal. Round final gross once nearest/ties-up after `(ATK*ratio)*(1+outgoing)*(1+incoming)`; settle each living actual party recipient in stable slot order, cap to missingHP, report overheal, never implicitly revive through a normal heal. Positive gross healing, including overheal, produces one real heal callback per recipient for compatible equipment; one source heal application is one Moon/party-aura opportunity, not four separate16-Moon payments. Explicit temporary-revival actions use the separate Regression rules, not an ordinary heal with a dead recipient. Native QTE.2, Skill.1 and UltraSkill.1 events own these heals; do not force Burst healing after the later direct UltraSkill.2 damage merely to preserve an old oracle.

**Dream pulses:** one `.428ATK` Q8 packet per admitted periodic tick, not DoT classification merely because it repeats. There is no extra initial periodic hit from period1/no-immediate carriers; exact dream/pulse activation and Moon depletion endpoints are in timing/state blocks. Owner live stats/effects are sampled per tick. Pulse Break.125 is not its HP coefficient, and zero conventional energy does not imply missing damage. Damage cap20 is recipient policy, not20 damage packets on one dummy.

**Bounded absence/application:** `GE_Oneiroi_Light_WeaponLv1_Damage` and `GE_TrumpetAI_Skill1_Damage_Fantasy_1..5` (P-category fixed7.5/27.5/1.5/7.5/27.5) belong to separate weapon/test/Fantasy actors; the ordinary Regression spawn list and selected player action maps do not admit them. `FantasySpawnLambClasses` is an alternate environment list, not simultaneous ordinary-party lambs. Preserve those rows for their declared separate scenario, do not append them to this kit's automatic damage. The selected full combat kit uses ordinary `SpawnLambClasses`, explicit A2 actor choices and mapped Daydream lambs. Display, pulling, hit-back and sheep visuals add no unbound second HP packet. This is an explicit source-branch applicability choice, not a zero multiplier on a required current-kit proc.

**Independent arithmetic/causal checks:** at8 Normal =1.303+3*.272+8*.177+1.203+3*.442=6.064; Skill =.0001+2.571+7*.307+2.142=6.8621. At1000ATK, no bonus/crit/RES and halfDEF, their HP totals are3032 /3431.05, with Skill14.798 rawenergy rather than4.798. At1000ATK/20000MaxHP the Skill heal is1616, not32320; A3 gives2197.76 before final rounding2198, not a duplicated1.36²=2988.9536. A7-contact Syringe A2 at1000ATK/halfDEF gives999.95, not1000+999.95. A4's Gun1 example at1000ATK/halfDEF gives618.15; applying general+.30 to an existing general+.20 would incorrectly combine its zone. These checks settle full packet/magnitude interpretation, not native scheduler/body execution.

## Action timing

The model projects `Oneiroi_*` montage notifies at rate one. Positive contacts apply owner pauses once per packet. Overlaps use the lowest active rate. Spawned actors keep their own clocks.

| Contact | Pause duration | Rate | Onset after hit |
| --- | ---: | ---: | ---: |
| Normal 1–2 and bound Branch packets | 33 ms | 0.1 | 0 ms |
| Normal 4–5 | 33 ms | 0.1 | 33 ms |
| Skill Gun, Syringe and Trumpet | 100 ms | 0.1 | 0 ms |
| Riposte | 300 ms | 0.01 | 0 ms |
| QTE | 300 ms | 0.3 | 0 ms |

Normal 3 supplies a rate without a positive duration and adds no owner pause. [Consumed profiles](../../../../crates/content/src/characters/iroi/clock/profile.rs)

| Ordinary action | Local damage or actor-spawn coordinates | Queued next Basic | Any / Skill / Jump / Move windows |
| --- | --- | --- | --- |
| Normal1/Entry | .31666666 (entry.316667) | .166652+18/60+.01 | .83611083 /.50732934 /.33359346 /.83611083 |
| Normal2 | .43333334/.6166667/.8 | .16803992+49/60+.01 |1.6132702 /1.0399694 /.48438618 /1.6132702 |
| Normal3 | actor spawn.26877886; first+.2 then+.1*k k0..7 | .166358+29/60+.01 |1.166324 /.7404267 /.287581 /1.33611 |
| Normal4 | .41666666 | .333504+37/60+.01 |1.276495 /.903427 /.43504694 /1.125417 |
| Normal5 | .5833333/.63353205/.6835176 |1.0510757 thenNormal1 |1.0510757 /.87600696 /.6043447 /1.2340395 |

The queued Basic column records candidate asset coordinates. The interaction between `nFrame`, the 0.01 s trigger delay and input buffering is unresolved. The executable Normal chain uses the queued completion boundary. Normal3’s spawned actor can deliver after the next Normal starts.

**Tap Skill:** TriggerCooldown+.24977745, Skill.1+.49879867 produces team heal, self-excluded flatATK and the small resource-bearing damage actor; Skill.4+.49882668 produces Gun actor with first contact+1.2; Syringe actor Skill.2+.55111504 has first contact immediately and six further world+.1 contacts; Trumpet actor Skill.3+.6017753 contacts immediately. Actor cap includes the first contact, no extra immediate hit. Jump+.51978517, Any+.81990474, Move+1.0003724 are caster-montage coordinates and shift under the actually overlapping source intervals. Gun's late contact can occur after caster recovery/switch, with normal off-field source rules. Normalized cast cannot turn all ten damage packets into one coincident hit or charge all their source pauses sequentially. Team healing and small damage precede the later large Gun hit. Cooldown **12 World seconds from native notify**, continuing off field; cancellation before notify uses cancel-CD3, after notify keeps12; no three-second surcharge on a completed action.

**Held Redirect/Transform:** `Skill` montage has Transform section origin2.833333. Select held Transform after the explicit hold condition.3s rather than also casting the tap packet train; at Transform section admission apply its native **.6s** switch prohibition and Regression transition. The section's local Any+.2508748, Move+.29112, Jump0 cannot bypass this separate .6s switch lock. It still uses the Skill's12s cooldown on actual committed held activation; no free repeated transformation via an omitted tap cooldown notify. Pressing Basic during a tap Skill can take the distinct Daydream shortcut at `.16798003+39/60+.01` (provided its hold.3s condition), not an automatic held Redirect conversion. These two holds must remain distinct input intents; already emitted tap actors/heal are not retroactively erased by a later Basic shortcut.

**Daydream/Lucid Dream:** enter Branch costs at section admission, select one charge result: release before source.6→stage1, [.6,1.2666667)→stage2, >=1.2666667→stage3. At full natural charge sourceAtk starts2.0666666 and Branch.3 tag2.3767512. Early-release result selects BranchAtk1/2/3, whose matching tag is+.3164371/.316437/.316437; Any/Move+.7274019/.727402/.727402, Jump+.33393103/.333931/.333931. At any stage Gun damage is its spawned trigger's **+.25** first delay, plus zero modeled flight; Syringe is+**.42**, Trumpet+**.3** from the corresponding tag. These separate delayed actor contacts survive valid subsequent caster actions. Full Branch Any/Move2.7992926; Jump0. Shortcut Branch33/Branch333 sends stage3 tag+1.113241, Any/Move1.2878278, Jump0; its queued Lucid Dream transition at0+76/60+.01 requires the held condition. Ordinary full Branch queues Branch5 at2.0666666+42/60+.01; BranchAtk routes at0+42/60+.01, all only on explicit renewed Basic hold. Do not emit all charge outcomes from one release or grant free35 shots merely by reaching a third charge.

Lucid Dream finite Branch5/Branch55 shot source offsets are **.66924334,.8344347,1.0041621,1.1686726,1.3344486,1.498395,1.6707207,1.8343519,2.0015106,2.1655326,2.3329568,2.499105,2.6668007,2.8333251,3.0013027,3.168681,3.3337054,3.5011137,3.6656256,3.8329923,4.0017247,4.167952,4.3330874,4.501369,4.669203,4.835725,5.002131,5.16742,5.331114,5.5007176,5.666907,5.8342338,5.9985204,6.169262,6.3331738**, 35 exactly. Each fired projectile has zero modeled flight under the stationary recipient abstraction and its one source pause; next Any/Move is7.104511 source units. Full connected fire therefore adds35*.0297=1.0395 caster-clock loss, recovery **8.144011 real seconds**, last shot7.3429738; held release cancels unissued shots immediately and uses the current legal cancel window, never dumps35 at once. Branch5's10Moon is per section entry, not10 per shot. Branch55 is its Dream-free alternate source section, same damage/recovery; Dream end does not retroactively charge an already admitted free section, but removes permission for future free admissions.

**Burst and Dream clocks:** conventional100-energy payment and **16s cooldown at input commit**. Native UltraSkill.1 at+1.9259555 gives the one-time party heal and installs its periodic heal carrier; direct UltraSkill.2+3.3853889 is one initial damage packet; UltraSkill.3+3.8828354 installs the pulse carrier. Initial switch lock3.764482, common EndAbilitySkill+4.0047474, Any/Jump/Skill/Move recovery4.0158124. No positive source pause is configured on direct Q. The selected native `GAComponent_AbilityGamePaused` ends on Common.EndAbilitySkill, so **only this owner's Dream drain/periodic carrier clocks wait until4.0047474**, retaining full carrier lifetime when installed earlier; cooldowns, ordinary buffs/other casters and the DPS denominator continue. This is an explicit inference reconciling the initial pause component,13s damage/14s heal carriers, no-immediate1s periods and the independently described100/8=12.5s playable Dream maximum. It is not a universal pause of the scene.

Choose Horn/Ivory from Moon at Burst commitment, threshold30 inclusive, freeze that choice until Dream ends; Moon gain is blocked throughout this root Dream including initial setup. **Horn emits healing only; Ivory admits direct damage and pulses plus healing.** At release4.0047474 start continuous Moon drain8/s, first periodic healing and Ivory pulse at release+1, then every1s, no immediate periodic duplicate. Carrier maxima are14s heal/13s damage measured on the released Dream clock; actual earlier Moon0/owner death/replacement ends both and invalidates pending ticks. At100Moon deadline release+12.5 permits12 heal pulses and12 damage pulses, not13; at30Moon release+3.75 permits3 of each. Expiry/zero processing wins over an equal-time tick, so32Moon yields ticks at+1,+2,+3, no+4 tick. The gate is captured once: dropping below30 during an existing Ivory Dream does not switch it to Horn. At0Moon a legal Burst still provides its one-time heal but no continuous lifetime/direct Ivory damage. Cancelling before a source event removes that unissued event; a completed initiated Dream/periodic carrier persists off field, with real remaining lifetime, rather than restarting on field return.

**Other player actions.** Riposte requires declared Critical Dodge success. `GA_Oneiroi_PerfectEvade` selects `Oneiroi_PerfectEvadeAtk` for its `Atk` section. Its start allows Jump and Redirect separately from the later Move/AnySkill window at .69081104. One Z hit is requested at .30159572. A connected hit adds a caster pause of .3 seconds at rate .01, so the late window is .987811 seconds with one hit pause. A voluntary early Jump or Redirect can remove the unissued hit. The effect granted at section start carries damage and animation-state immunity, with removal requested around Common.EndAbilitySkill at .6863942. The immunity is a separate incoming-hit rule. The held shortcut to Branch33 is `.16422595+23/60+.01` with a .3-second hold and Moon eligibility, pending an executable shortcut binding.

Support damage at .78439146 and healing at .78467524 use the same caster clock. A connected hit adds .21 seconds to subsequent notifies, including AnySkill/Move/Jump at 1.1306673 and the direct switch prohibition ending at 1.1341171. The held Branch33 shortcut `.266452+50/60+.01` also uses the caster clock and remains unbound. Authored Plunge uses the reached `GA_Oneiroi_Melee` AirAttack route and `Oneiroi_AirAttackEnd` at landing. Its hit is at .11733504 seconds after landing, with Jump at .13347864, AnySkill at .24987853 and Move at .581056. Landing time uses the declared World airtime. The reached damage effect supplies no positive caster pause. The selected research coefficient of `1 + height_bonus` still needs an executable damage binding. Ordinary Dodge spends 15 stamina and keeps its .9-second cooldown. Critical success remains an explicit scenario outcome.

### Follow-up inputs and direct switching

The retained October montage set binds Normal1–5 and the plain entry Basic to their distinct Jump, Redirect, AnySkill and Move windows above. It retains the existing selected Basic-chain transition and buffering interpretation. The alternate parry entries `Melee11` and `Appear_Parry` use a later Redirect gate and have no corresponding simulated entry state. The native ground `Appear` offers a separate Redirect/queued `AppearMelee` route. The current unqualified switch performs only field entry, so it has no separate Iroi appearance montage to cancel. The saved `GA_Oneiroi_Evade` selects `BackEvade` by default and `FrontEvade` by joystick. The generic Dodge simulation does not bind that selector or the perfect Dodge front/back setup gates.

Tap Redirect admits Jump at .51978517 montage seconds. Its Gun actor has already been created by that point, while unissued Syringe and Trumpet notifies can still cancel. Daydream permits Jump during charge, then uses the selected released section's Jump gate after release. The reached Lucid Dream sections `Branch5` and `Branch55` supply Move/AnySkill at 7.104511, with the modeled completion fallback for Jump where a separate window is missing. The native hold-shortcut conditions and trigger buffering are not separately executable for Iroi.

Direct switch has explicit prohibition state in Support and Burst, and both a montage prohibition and a .6-second World tag in held Transform. Transform admits other abilities at .250875 and movement at .291120 from section origin. Its montage switch prohibition ends at .293747, with the World tag enforced separately. A regular switch also has to clear the shared switch cooldown and any live cinematic release. Iroi's Burst release endpoint is distinct from the earlier serialized end of its switch prohibition. A swap rejected on timing leaves the regressed ally and Ivory revival opportunity intact. Sheep Support is a separate interaction with its own cooldown and Cycle qualification and retains Transform's World tag gate.

The Normal, held attack, Riposte and landing paths use completion or the selected landing recovery. Source timing provisionally uses the tap Redirect Jump opening at 519785 µs on its original caster clock and retains its notifies after the switch. Held Transform keeps its own montage lock and World gate described above. The Riposte protection effects carry immunity tags. The saved headers identify `GA_MeleeBase`, `GA_SkillBase`, `GA_QTEBase`, and `GA_ChangePlayerAppear` as parents, while their full inherited switch implementation is unavailable here. Caster cancellation retains settled contacts and already-created finite sheep actors on their World clocks under the selected lifecycle model. The earliest direct switch for these routes remains unverified.

**Summon timing model:** actual AI source `SkillReleaseCondition.CoolDownTime` values Skill1/Skill2: Gun**1.5/10**, Syringe**2/9**, Trumpet**2.5/8.5**, QTE Gun1 versus Syringe/Trumpet6. These are source timing inputs, not measured AI policy. For finite implementable automatic Regression behavior, initialize each normal skill ready_at=spawn+its configured cooldown; on readiness while that lamb exists and has an eligible enemy, admit its complete attack and set next_ready_at=now+the same cooldown. Both skills retain independent timers; simultaneous callbacks order Skill2 thenSkill1. The unavailable ordinary AI montage contact offset is modeled at that admitted deadline, no added invented travel/windup constant; Gun2's five packets are ordered at that contact. This disclosed inference retains both nonzero sourced attack rates and the full train without fabricating a frame measurement. Source hitpause belongs to that lamb's visual/action context, not Iroi's player montage or a second delay on its next real cooldown. Replacing/reviving a lamb cancels its unissued future admissions; launched contacts retain source rules. QTE is **explicitly requested** by a qualified Iroi↔lamb switch interaction, not an automatic each-second action; it keeps its own real cooldown and cannot fire from a readiness query.

A2 assist ICD5 starts on the qualifying real party cast, source-wide; selected choice delay **1.2/.3/.55** to Gun/Syringe/Trumpet actor creation, no additional first .5 loop wait because FirstExecute=true. One healing application at actor creation regardless of connected damage. Gun/Trumpet damage once at creation, Syringe first at creation then six+.1 contacts. Native target actor1.1/1.5 lifetime contains those trains. Recursion guard excludes AI/proc-created semantic casts from creating another assist. A2 does not pause the current active player's action or refund an interrupted real cast.

**Consistency checks:** actual source.0001 Skill damage is issued at.49879867 rather than copying Gun's1.69882668 delay. Skill Syringe tick7 remains spawn+.6 independent of simultaneous Trumpet source pause. One-bud Dream at100Moon lasts exactly12.5 of its released resource clock while the rotation denominator also includes4.0047474 initial seconds. Direct damage is3.3853889, not the earlier healing1.9259555 or later pulse initialization3.8828354. Twelve periodic packets fit before12.5; an immediate thirteenth would contradict no-immediate. A cancelled Normal3 still retains its already launched eight-cap actor, whereas a cancelled before-spawn stage launches none. All deadlines and pending effects continue through period boundaries.

### Executable native Normal-clock prerequisite

`iroi.action_clock_v1` now executes the five Normal sections and their distinct
queued Basic, Skill, movement and ordinary ability gates. Contact adds its
positive owner pause once per causal projectile across recipients; delayed
stage4/5 onset remains explicit. The durationless stage3 rate adds no invented
pause. At each hit, stages1/2 select one living locked target with deterministic
fallback, while the remaining explosion/actor packets reach all eligible
stationary dummies. Resources remain per causal packet, including after the
locked target dies.

Stage3 launches its actual finite actor at268779us progress. Its first contact
is200000us later, with eight100000us-spaced contacts; already launched contacts
continue through subsequent caster actions and ordinary field exit. Replacement
removes only unborn montage notifications. Death prevents future actor contacts.
The current generic paid Dodge cancels the previous owner override while
retaining its actual shared cost/recovery; native secondary montage integration
remains below. No public source clock is selected before the remaining kit
dependencies are implemented.

Independent `simulation/tests/iroi_clock.rs` checks two exact queued chains:
4379897us each after per-coordinate microsecond rounding,32 packets/6064
noncritical damage on one dummy or80 deliveries/13954 across three, at1000ATK
and halfDEF. Both preserve40.02 Moon with no resource reset. A third-section
actor survives Skill cancellation and retains all eight2058938..2758938us
contacts. Death before its birth produces none; death after three contacts
keeps exactly three. Normal2 retargets1->0->0 after its locked dummy dies,
without becoming AoE. Paid Dodge's own500000us recovery survives removal of
the old Normal gate. Existing native CLI build/aggregation/replay coverage
transports two continuing chains through the same engine.

These slices do not complete the selected kit: A2 assists,
Daydream/Lucid Dream, held Transform, secondary windows and
Regression interactions remain the C-Iroi-native prerequisite for Q4-L3. The
existing Dream reservation and current packet/healing/resource slices retain
their independent checks and narrower clocks.

### Executable native tap Skill prerequisite

The same clock now executes tap Skill cooldown at249777us progress, actual
party healing/tiny carrier at498799us, Gun birth498827us plus1200000us travel,
Syringe birth551115us with seven real100000us-spaced contacts, and Trumpet
birth601775us progress. Positive actor contacts pause the player100000us at
rate.1 once per causal packet; overlapping windows use minimum rate. Already
born actors continue through interruption, replacement and field exit. Their
world contacts can pause a later player montage, without delaying themselves.
Death prevents future contacts. Cooldown runs12 World seconds from its notify;
interruption before that notify installs3 seconds from cancellation instead.

Healing is one actual application, granting16 Moon once outside Dream even
without a damage recipient or effective healing. It refreshes the self-excluded
20s flat-ATK grant `min(baseATK/5,500)` for living allies. Existing actual healing
callbacks supply B4/A5; later recipients sample live stats after earlier callbacks.
A selected A2 build currently diagnoses on a reached native Skill instead of
silently omitting its pending assist. Public source selection remains blocked
on the rest of the kit.

The tiny carrier uses an explicit `EffectApplication` energy policy under this
accepted model. It keeps its actual exact damage and hit identity, uses the
source10Charge row, and settles once per causal group through the shared team,
efficiency, carry and overflow service. Integer HP rounding does not suppress
it; absence of an eligible living target creates no delivery and no grant.
All other packet policies retain positive applied HP loss. This resolves the
source10Charge versus integer-HP rounding boundary as a selected inference.

Independent Rust checks cover two continuing taps at0 and12249777us, with
20 packets per dummy and29.596 raw Charge, unchanged by recipient count.
At1000ATK/halfDEF, retained B4 gives exact two-tap damage7038.05 per dummy.
Syringe contacts551115..1151115us keep their100000us spacing; their overlapping
pauses move Trumpet to1057715us and ordinary recovery to1449905us. Gun still
contacts1698827us and moves the next Normal hit to1856572us. Tests distinguish
zero versus positive integer carrier loss, exact cooldown versus one-microsecond
early rejection, pre/post-notify interruption, retained born actors, healing
without targets and A5 equal-time recipient causality. The existing CLI
build/aggregation/replay boundary also transports two continuing native taps.

### Executable native Burst prerequisite

The accepted native clock now schedules the actual one-time heal1925956us,
Ivory-only initial damage3385389us, pulse-carrier installation3882835us and
Common.EndAbilitySkill4004747us in caster montage progress. Switch3764482us
is separate from ordinary recovery4015812us. The16s cooldown remains real.
Inherited and late Skill contact pauses reproject only this owner's setup,
Dream release and pending periodic/end deadlines; other world clocks continue.
After release, subsequent player pauses do not extend the Dream. Native pulse
packets retain the admitted Burst command/talent, sample live stats and reach
all eligible living stationary dummies without an inferred20-recipient cap.

Cancellation removes unissued setup notifications. **Selected lifecycle
inference:** before any carrier installation, interruption retains reserved,
unspent Moon and ends setup without a continuing Dream. Once a heal or pulse
carrier is installed, cancellation is the actual end of setup and releases only
those installed carriers, with full Moon lifetime from that instant. Thus an
early legal switch may preserve healing while cancelling the unborn pulse
carrier. Conventional energy stays spent and the16s cooldown stays committed.
This reconciles cancellable notifies, Common.EndAbilitySkill pause and persistent
spawned effects; it is not a recovered native interruption body or measured timing.

Independent Rust checks cover Moon0,29.999999,30,32,100, including the inclusive
Ivory threshold, no immediate periodic duplicate and expiry before equal-time
ticks. One-time healing occurs even at0 Moon. At32 Moon there are three periods,
not four;100 Moon gives12. Twenty-five dummies all receive each admitted Ivory
packet. Live B4 supplies the separately checked20/39 DEF factor at halfDEF.
Interruptions before healing, after healing, after direct damage and after pulse
installation distinguish actual born effects. The exact switch boundary rejects
one microsecond early; installed healing continues off field on its released clock.

A legal two-Burst native sequence starts with100 energy/32 Moon, spends at0,
then recharges via four full Normal chains at8.1/12.479897/16.859794/21.239691s
and Skill25.619588. Burst27.069493 spends the replenished100 energy without
resetting pools, fractional carry, buffs or actors. Its96.04 Moon permits12
periods. Late Skill Gun adds90000us player-clock loss, so second release is
31.164240 and its last pulse43.164240. Independent final checks are0 energy
with.986 carry,15530 HP from initial1000 and exact956402/39 total damage at
1000ATK/halfDEF. Its pulses retain the second Burst's command22. Existing CLI
build/aggregation/replay also exercises a native Burst following an earlier input.
Public source clock selection still waits on the held/secondary/A2/Regression
prerequisites below; the current source Dream consumer retains its narrower scope.

## Combat state and effects

**Mixed, native configured values plus checked finite inference, October19.** Earlier native/public approaches already reached their dispatch boundary; the following settles implementation choices rather than requiring another native-body search. Native `OneiroiLogicObj`, figure/GE calculators, charge-section checks, cue/carrier/actor maps and public descriptions are retained below. Use [shared energy/gauges](../../shared/energy-and-gauges.md) for conventional energy/Cycle/stamina, [damage/stat zones](../../shared/damage-and-stat-zones.md) for live source arithmetic and [cycles/Break](../../shared/cycles-and-break.md) for reactions and target gauges. Imagination/Moon is a separate exact rational account, never ordinary Ultimate energy or Cycle.

**Moon account:** cap100, initial0 at A0, initial100 only when A1 selected on actual combat entry. Never reset at a rotation boundary or field switch. Positive source-keyed **applied HP-loss packet**, once independent of target count, gains: Melee1**2**, each Melee2**1**, each Melee3**.375**, Melee4**4**, each Melee5**2.67**, Riposte4, landing2, actual player Support10; AI Gun1/Syringe1/Trumpet1 **3**, Gun2 **1.2 per shot**, Syringe2/Trumpet2 **6**, lamb QTEGuang/Zhou5. Successful `Buff_Oneiroi_Skill_Treat` application gains**16 once per cast** regardless of party size/overheal, not per each recipient or each tiny/large damage packet. Branch/Skill damage, A2 damage/heal and Burst/periodic heal have no other mapped Moon award; don't infer Moon from ChargeAdd. A full16-hit Normal gains**20.01**; full Gun2 gives5*1.2=6. Misses give no packet-based Moon. Exact fractions accumulate then cap; overcap is reported/lost, no delayed awards. Ordinary own packet raw energy and Cycle continue even when Dream blocks Moon gains.

**Spending/admission:** Branch and shortcut Branch33 each cost**20** on that section's successful admission outside Dream; Branch5 Lucid Dream costs**10 once per section**, not per35 projectiles. Equality is accepted, Moon20 admits/0remains, Moon19 follows native fallback **Melee11/ordinary Normal1**, pays0 Moon and reports branch fallback (not a successful Daydream). Native Branch333/Branch55 are Dream routes; do not expose them as cost-free ordinary inputs. If Dream active, native `IsInUltimateState` bypasses these Moon costs; no later deferred debt. A later hold can admit another paid finite Lucid Dream only with enough current Moon and the recorded branch window. No stamina cost is added to Daydream/Lucid Dream; dodge/explicit air mobility use declared account stamina. Held Transform has Skill cooldown12 but no ordinary energy or Moon payment and no automatic tap heal/16Moon: it is the separate non-damaging held action. Actual Q spends conventional100/cooldown16, independent of Moon. No invented initial Moon or disabled Dream required for zero-start rotations.

**Dream state:** on legal Burst capture Moon>=30 as Ivory, otherwise Horn, one source generation replacing a previous Dream; neither threshold30 nor Moon is an extra initial30 cost. Block **all** Moon gains, including A1 off-field, skill-heal/kill entries and AI packet gains, throughout setup and Dream. Resume gains after mode removal, with no queued catch-up. Initial setup pauses only Dream clocks to the native4.0047474 release as selected in timing; then drain8/s continuously, no per-tick deduction in addition. Horn permits one-time/continuous healing only; Ivory permits direct/pulse damage and one explicit Regression revival. Choice remains fixed even as Moon falls below30. At Moon0/expiry/sourceIroi death/replacement end the generation, remove periodic carriers and temporary revival, restore branch cost rules; keep already admitted non-Dream independent actors/pending contacts under their own lifetime. Off-field Iroi's initiated Dream continues and drains; normal switching does not reset/extend it. Initial heal is at1.9259555, direct Ivory damage3.3853889, full Moon100 gives12 periodic heals/pulses then end at Burst+**16.5047474**. No universal cinematic pause or permanent free held-fire mode.

Native source binds `start_moon` to exact0..100 before entry (default0), retaining explicit zero; selected A1 then fills the actual pool to100. `.iroi.res.moon` projects the native Dream reservation on its released clock, including off-field continuation, without mutating it or consuming RNG. The native duration is exact Moon*125000 rounded once to microseconds; setup does not drain Moon. `.dream.active`, `.ivory_dream.active`, `.horn_dream.active` and `.mods.dream` expose the same generation, captured mode and remaining lifetime. Replacement reserves the previous generation's actual remainder; owner death ends active Dream and invalidates its periodic callbacks. `source_moon` independently checks two20.01Moon Normal chains from a fractional preload on one/three dummies; Moon32 has8 left at Burst+7.004747 and expires at8.004747 with three pulses. Threshold30 is inclusive,100 permits12 pulses, and death after the first pulse cancels later ones. Full source/native reports agree. Source Burst selects Dream even without a preload and uses the owner16s cooldown. Primary/recovery/cancel clock integration and held Branch/Regression selections remain source-action work.

**Healing/effects:** every actual QTE/Skill/Burst/A2 healing application uses packet block's liveATK formula and per-recipient modifiers/rounding. Full-health positive gross still counts as healing and reports overheal. No normal heal targets dead/Regression actors, no automatic resurrection from a big heal. Each source heal application triggers B4/A5 party effects once; multiple recipients cannot stack their magnitude. Item callbacks requiring individual positive gross receive each actual recipient settlement in stable slot order. Self healing is eligible. Source-level explicit A3 factor is applied once, not again by a second outgoing multiplier adapter. No incoming healing or damage assumption is fabricated when no scenario supplies it.

Tap Skill's flatATK effect is **min(.20*Iroi live baseATK,500)** per other living actual ally, explicitly excludes Iroi; source base sampled on grant, cap1/source refresh20s, persists off field and snapshot through source death until expiry. It never becomes+.20 of recipient/finalIroiATK. A5's separate healing-triggered grant is **min(.15*Iroi baseATK,500)** to **all** living actual party including Iroi, source-cap1 refresh20s. They add as independent flat grants where both recipient conditions match, not multiplied percentages and not a shared500cap. B4 grants party **DEF ignore+.05 for20s** on positive-gross healing, includes Iroi, cap1/source refresh, half-open expiry. Its configured CheckSourceDeath=false supports keeping an already granted timed buff after source death; permanent passive removal/party removal/combat end removes its owned children via FINISH. New heals require living Iroi. A5 and B4 are distinct from Skill's flatATK; a hold Transform without healing does not trigger them. Wrong Gate may independently react to the same actual heal, never creates another heal/Moon event from its resulting buff.

**Regression provision:** while Iroi remains an equipped party member, every **other** actual ally that suffers a true living→fallen transition enters Regression, with one matching lamb replacing its combat body and **20Moon requested once for that death**, subject to Dream gain suppression/A1 gain multiplier. Multiple corpse callbacks cannot repeatedly award20. Iroi herself does not regress through her own passive. An admitted held Transform instead voluntarily regresses all other configured allies, including already fallen ones; it does **not** invent three death/HP-loss callbacks or three20Moon awards. Snapshot each voluntarily living ally's actual HP/resources/buffs and mark its origin as voluntary; previously fallen allies retain fallen origin. Mapping is deterministic by party-slot order excluding Iroi: firstGun, secondSyringe, thirdTrumpet, fixed for the encounter; not a new random mapping on every admission. This is an explicit inference from the ordered three-class list, preventing changing lamb types just by reordering death events.

One Regression state/lamb per actual ally; reapplication is idempotent, no duplicate AI timer sets. A Regression lamb is untargetable/invulnerable for the declared dummy/incoming scenario and not an additional healable real party HP pool. It has the selected Iroi-baseATK packet model and two automatic native-CD timers in timing block, not the represented ally's normal attacks. Regression suppresses direct authored inputs/switching to the represented body except Ivory revival. The represented member's equipment, stored ordinary energy/Cycle, already active passives/fields and explicit independent clocks remain attached to its original identity; Regression does not mean removal from party. For energy distribution/passive membership, its proxy counts as a functional party member; for normal healing/incomingHP it does not. Thus Hotori Timepiece can still recover and reaction passives still work in Regression, without pretending its real body was revived to fullHP. Iroi-source sheep HP packets grant ordinary resources to **Iroi** and living/functional party shares; raw0 AI packets grant0 conventional energy but can give their explicit Moon. Damage-source identity and represented-ally identity are separate fields.

Regression remains until combat exit or explicit temporary revival, not a13s sheep lifetime inferred from a Dream carrier. Existing lambs continue through Iroi field exit and source death with retained Iroi build/baseATK and current available modifier ledger; Iroi death ends her own Dream/healing and living-source auras, not the stated combat-wide Regression provision. If no real controllable living party actor remains, the authored run fails as a party defeat; surviving invulnerable lambs do not make an incomplete/wiped rotation a successful DPS comparison. Combat exit removes all lambs and restores voluntarily regressed real actors to their retained HP/state; naturally fallen actors return as fallen, no free permanent revive. Explicit party removal cleans this source's lambs/timers/delegates. Death of an already temporarily revived real actor returns it to its existing Regression generation, not another copy of the original corpse or repeated initial death award.

**Temporary revival:** only Ivory Dream permits one explicit `revive_regression(actual ally)` admission, once per source Dream, no extra Moon/Ultimate/Cycle payment. Require that same player's Regression ally; remove that lamb and its pending future AI/QTE admissions, activate its real body with **.10 of recipient own currentMaxHP**, rounded once, retain all ordinary resources/cooldowns/buffs. NativeHPMult.1 is not IroiMaxHP or an unconditional party heal. With selected A6 replace that HP with100% ownMaxHP and grant that actual ally **50 Cycle +50 conventional Ultimate Energy** directly, cap each ledger normally, preserve existing exact carries, ignore Charge Efficiency for these direct logic-object resource grants. Never give50 to Iroi/all party or to the removed sheep. The actual body may be explicitly switched to/used until this Dream ends; source Dream end makes it regress again, retains whatever real resources/actions occurred, cancels unissued real-body montage hits, and creates its one lamb with fresh source-CD spawn deadlines. No second resurrection within the same Dream even if the first re-regresses early; a later legal Burst creates a new opportunity. Temporary revival itself is a status restoration, not a normal TREATMENT callback that recursively triggers A2/B4/Wrong Gate. A6 does not grant a 100% heal to unrelated living allies.

**Qualified sheep Support/reaction:** while Iroi is the actual active player, an authored switch request to an existing Regression ally may instead request that selected lamb's mapped Support, leaving Iroi active. Require Iroi own100Cycle, target lamb QTE cooldown ready, represented ally element **Cosmos or Incant**; pay Iroi100Cycle only, not the represented ally's pool. Native subscription selects Guang/Zhou by that element, stable exact lamb identity; do not fire every lamb's QTE. Payload is Iroi-baseATK/H-category/Anima with Skill talent, ordinary3.9 rawenergy and5Moon when allowed. Apply the Anima↔Cosmos Blossom or Anima↔Incant Hexed shared switch reaction once using Iroi source stats; no real-body field entry/ally actual Support twice. Nonadjacent represented elements cannot produce these missing QTE variants; rejected switch has diagnostic/no payment. A non-Iroi actual active temporarily revived ally cannot independently perform this sheep interaction. Native QTE subscriptions are removed with that exact lamb; readiness queries never call their delegate. This proxy-cycle model is a checked inference consistent with the sourced identity/element lookup and public conservation that sheep do not spend the original ally's Cycle.

The copy has an independent ten-ObjectLifetime-second existence after its actual birth. Parent cleanup does not remove it. At three live copies, a fourth replaces the oldest copy and cancels only that generation's remaining emissions; stale cleanup cannot delete a newer copy. Cinematics freeze copy existence and activity. Active Hotori Time Stop advances existence while activity requires living Hotori B2, with no backlog or additional volleys. Charge energy remains suppressed during active Time Stop.

**B2 Mirror Image:** select the current explicit3s parent-age description over the historical “after original disappears” row text. When an eligible ordinary parent Vita Bud survives to age**3s**, create one nonrecursive copy if living Iroi's B2 is enabled; no copy of a copy. Copy is excluded from normal party Bud cap3, with its own **copy cap3** from AdditionalManagerCanExistNum3 (overlapping conditional extension entries are alternatives, never add to6). On cap, replace oldest copy, stable generation tie. First copied pistil after+.5, then every.5, exactly20 through copy+10 inclusive (parent birth3.5..13). Every packet is **.375 times the original parent pistil offensive damage base/snapshot**, with normal live target DEF/RES/reaction formula and all eligible area targets, not .375 of a previously rounded/final-damage number multiplied by DEF twice. Preserve parent level/CI/source/reaction classification; no crit, ordinary raw energy or Cycle from copied pistil damage. Eligible Charge still triggers once per copied pistil against any Remora target, using the shared actual active-recipient resource rule. Parent removal before3 cancels its pending copy; after creation copy is independent of parent expiry/replacement/source death. Existing copy persists if Iroi leaves/dies; new admission requires B2 source living. Hotori Time Stop pauses copy emission/lifetime exactly as other Buds unless Hotori B2 permits continuation. Jiuyuan multiple original Buds each have their own3s opportunity but share caps; Nanally's parent frequency does not change the copy's fixed20/.5 train. Do not duplicate on natural copy expiry. These cap/endpoint/cleanup choices are explicit native-value/description inferences, checked by20*.375=7.5 parent-pistil units and final absolute tick13 after parent birth.

| Passive/selection | Complete additional combat rule |
| --- | --- |
| B2 | Mirror copy specification above, active off field |
| B4 | Healing grants party ignore.05/20s, full scope/lifecycle above |
| A1 | InitialMoon100 at actual entry; positive packet/death/Skill-heal Moon gains*1.30 before cap. Off-field recovery is the separately stated **3Moon/s final rate**, not additionally3.9; use exact continuous accumulation while living/off-field/not Dream. Initial100 and flat recovery are not multiplied again. Normal chain gives26.013 versus20.01. |
| A2 | Any actual living party caster's Support/Redirect/Burst, including Iroi, admits one uniformly selected assist when5s sourceICD ready; no Normal/dodge/proc/AI recursion. Actor delays/full attack and1.2ATK party heal above. |
| A3 | Outgoing healing+.36 once; no duplicate helper/stat multiplication or assumed lowHP threshold. Native lowHP threshold1.0 includes every valid live recipient. |
| A4 | Each ordinary Regression lamb Skill1/2 coefficient+.30*its native base ratio via CoefAdd; no blanket Skill category+.30 and no A2 bonus |
| A5 | Each actual heal grants all party flatATK min(.15*IroiBaseATK,500)/20s, includes self; separate from Skill self-excluded.20 grant |
| A6 | Selected temporary-revival ally gets fullHP and50Cycle/50Ultimate directly once per successful revive; no generic onBurst grant |
| R3 | Count>=3 selected awakening identities: N/E/Qtalent+1, actual playerQTE unchanged; party DEF%+.30 of each own baseDEF while Iroi living, cap1/no field-entry stacking |
| R6 | Count6: party additionalCD+.25 while Iroi living; additionally **Iroi** general+.15 and CR+.05 per currently regressed other ally, cap3, live count, removed immediately when a lamb is temporarily revived/combat exit. Only Iroi receives these per-sheep grants; no per-sheep multiplicative1.15 zone. |

Awakening identities are independent from selected count: A6 alone gives its revive effect without R3/R6;3 unrelated selections give R3. Regression modifiers may affect Iroi-source lamb damage through inherited crit/general zones, but not parent reaction snapshots/fixed no-crit formulas. City restaurant/traffic/cab/animal collection effects have no combat packet/resource dependency and are outside DPS scope.

**Independent state counterchecks:** all16 Normal hits across50 dummies give20.01Moon, not1000.5; one Skill healing four full allies gives16Moon once and four gross-heal callbacks, not64Moon. Moon20 pays one full charged Daydream20 even if stage3, not20+20+20; a separate Branch33 shortcut is another actual paid section. Dream blocks6Moon from a five-shot Gun2, while its rawenergy remains the independently configured0. Two distinct grants with baseATK3000 give Skill other-ally500 and A5allies450, so other ally gains950 and Iroi450, not one500cap or45% recipientATK. One temporarily revived ally at HPMax30000 starts3000HP or30000 withA6; it is not healed for IroiATK*theSkillratio and does not refillMoon. A6 recipient energy60 becomes100 with10overflow, not110/150, while a separate carried fractional remainder is retained. R6 at3Regression gives general+.45/CR+.15; reviving one immediately changes to.30/.10. A B2 copy born3 has exactly20 ticks3.5..13; waiting for original expiry10 instead would visibly shift all20 and is not the selected model. These assertions validate the chosen implementation model, not recovered C++ execution.

## Recipients

**Mixed native caps/checked source-query inference:** all targets are stationary, with declared eligible in-range sets. Preserve **MaxCount12** on Normal3/4/5, ordinary landing, Riposte and actual player Support range queries; **MaxCount20** on the bound large Skill range for the small resource-bearing Skill_Damage and direct/pulse Burst. Each query uses distinct living eligible enemy identities, stable index order, preferring a valid existing lock as primary before filling remaining slots in index order. Native HitResults are deduplicated per gameplay packet, so multiple body contacts are not multiple full damage/Break callbacks. These source caps are not removed merely because the dummy scenario has no coordinates.

Normal1/2 use passed projectile-contact targets (`TargetType=None` in the actual effect maps), so the selected model hits **one** current locked/lowest-living eligible primary per projectile; no extra AoE is inferred without an explosion query. Their stage1/2 packet multiplicities remain1/3 on that selected primary (retarget subsequent projectiles if it dies). Other resolved explosion/range branches with no configured cap—Daydream Gun/Syringe/Trumpet, Lucid Dream, ordinary Skill's three large lamb attacks, A2, Regression AI attacks/QTEs—hit **all** declared eligible targets once per actual packet at full coefficient. Gun actors' selected range objects include100-unit explosions; zero modeled flight affects their timing only, not the declared eligibility/cap. Target eligibility for each action/range may be explicitly narrowed by a scenario instead of inventing meters or distributing one coefficient over all dummies. Full damage per recipient, no divide-by-count falloff. The distinction between single projectile contact, capped query and unconfigured-cap area is an explicit source-query interpretation, not a claim about physical crowd geometry.

Projectile target initialization retains a valid existing track actor; otherwise first eligible query result becomes primary, represented here by stable living index. Empty results produce no contact, not a successful hit on target0. A dead primary before dispatch reselects lowest living eligible; already launched projectile can retain a living locked target, and cannot hit a removed corpse for resource. All direct/AI effects retain the correct actual damage source(Iroi), represented ally(Regression) and hit target; no unbound `DamageRange_Sheep_FindTarget` function is substituted for the actual `LockRange_Oneiroi_Skill` query. Ordinary AI source/base and category distinctions from packet block survive QTE proxies.

Healing recipient set is **all living actual party bodies**, including Iroi, excluding dead/Regression bodies; each own incoming-healing modifier/MaxHP cap is separate. Temporary revival explicitly restores one Regression body, not a normal heal selected by lowestHP. Skill flatATK excludes Iroi, B4/A5 include her; source death snapshot/refresh follows state block. A4 coefficient addition belongs only to the six ordinary AI Skill rows, R6 per-sheep general/CR only to Iroi; no ghost-source duplicate buff or stack per area target. A2 actor choice is one random type per qualifying team cast, not random damage recipient or one assist per dummy.

Use the [shared reaction/Break rules](../../shared/cycles-and-break.md), [resource ledgers](../../shared/energy-and-gauges.md), [damage zones](../../shared/damage-and-stat-zones.md) and [equipment build policy](../../shared/equipment-builds.md). Moon/ordinary energy/Cycle awards once per positive packet, never per target; each actual target's Break gauge changes once from that packet's ownUnbal. Burst pulses remain Q pulses, not Scorch/DoT or a free Sakiri trigger from visual persistence. Blossom copies use parent source level/CI snapshots and live target reaction defenses, not AI baseATK, .428Q ratio or copied final HP loss. Each copied pistil may produce one shared Charge grant when any actual target carries Remora; do not grant per Remora target, disable it as a “copy”, or copy a copy. The complete B2 policy is [owned here](#combat-state-and-effects); consumers can use it without new research. Sheep cycle support uses Iroi100Cycle and the represented element, not an invented second stored-ally payment; an ordinary actual switch follows the shared actor pools instead.

**Independent caps/source counterchecks:**25 eligible dummies give Normal3's8*12 contacts, not8*25 or96 resource awards; direct Ivory Q gives20 contacts, one1.5Break change on each of those20, zero rawenergy. A small Skill packet across20 targets still grants10 rawenergy once; a cap that excluded the locked target cannot be used to credit it without an actual contact. One four-recipient heal gives one B4 refresh rather than.20 DEF-ignore, and no healing to three Regression bodies. A baseATK1000 lamb Gun2E8 totals5*.713*1000 before defenses, regardless of an unrelated represented ally's ATK5000; Iroi own tap Gun uses her livefinalATK. A copied Pistil through two Remora targets grants active10 rawenergy once (or the declared owner's enhanced Charge grant), not20 and not two repeated copies. These are implementation rules/checks, with geometry/query ordering and proxy settlement labeled as inferences.

### Continuing rotation

The [Skill–Burst rotation](../../../../examples/iroi-skill-burst-continuing-energy.nte) exercises zero-start energy, team DEF ignore and continuing Normal inputs.

## Ordinary Normal chain
The current ordinary Collaboration model advances five admitted input stages with packet multiplicities 1, 3, 8, 1, 3 across Melee1–Melee5 (16 hits), then loops.

The source clock continues at the queued completion boundary and separates direct montage contacts from the Normal 3 actor's ticks. The explicit caller-timed chain uses coincident packets and a two-second input-start gap. [Iroi owner](../../../../crates/content/src/characters/iroi/mod.rs)

## Packet bindings and awakening effects

| Ability | Admitted primary | ATK coefficient at talent 1 / 8 / 9 |
| --- | --- | ---: |
| `GA_Oneiroi_Melee` | `GE_Player_Oneiroi_Melee1_Damage` | 0.760 / 1.303 / 1.407 |
| `GA_Oneiroi_Skill` | `GE_Player_Oneiroi_Skill_Gun_Damage` | 1.500 / 2.571 / 2.776 |
| `GA_Oneiroi_UltraSkill` | `GE_Player_Oneiroi_UltraSkill_Damage` | 3.000 / 5.141 / 5.553 |

The caller-timed `iroi.skill_nine_packet_train_v1` delivers one Gun, seven Syringe and one Trumpet at the caller impact. Source timing schedules the additional small Skill hit and the individual actors. The direct Burst covers all eligible living dummies. The declared Dream and Moon state governs periodic damage and healing.

The [caller-timed energy fixture](../../../../reviews/q10-energy-ledger/iroi-skill-burst-continuing-energy.json) gives 115.033 raw charge before Burst and leaves 22 energy with 0.080 carry after the continuation. Its 32 s damage total is 1,111,315/78 at 1000 ATK and DEF 1080. The active 5% DEF ignore uses the 20/39 factor.

R3 grants +1 Normal, Skill and Burst talent and an alive-source +30% team base DEF aura. R6 grants an alive-source +25% team Crit DMG aura and gives Iroi and the regressed lambs +15% damage and +5% Crit Rate per regressed ally (cap three). A4 adds 30% base ratio to Regression lamb Skill1 and Skill2, excluding tap Skill, A2 assists and lamb QTE.

## Individual awakening selection

`[5]` enables the team ATK effect without A2 assist. `[6]` enables 100% Max HP, 50 Cycle and 50 Ultimate Energy on a valid Ivory Dream revival. R6 team Crit DMG requires six selected awakenings.

Scenario initialization records enabled R3 DEF, R6 CRIT DMG and Effect3 outgoing-healing IDs in `resolved_model_assumption_ids`, including runs with no actions. Strict mode requires explicit acceptance of each enabled declaration before grants are initialized; unselected effects add no hypothesis. The registry initializes the same owner grants tested directly in [awakening checks](../../../../crates/content/src/simulation/tests/iroi_awakenings.rs). This provenance binding does not change buff amounts, recipients or source lifetimes.

## Provenance

- Model and checks: [`reviews/q10-game-action-binding/iroi-action-binding-model.json`](../../../../reviews/q10-game-action-binding/iroi-action-binding-model.json).
- Owner supplements: [`iroi-child-coefficients.json`](../../../../reviews/q10-game-action-binding/iroi-child-coefficients.json), [owning Rust checks](../../../../crates/content/src/simulation/tests/iroi_actions.rs), [`iroi-skill-nine-hits.json`](../../../../reviews/q10-game-action-binding/iroi-skill-nine-hits.json).
- Frozen inputs: `data/extracted/guide_iroi.json`, `data/extracted/neverness_oneiroi.json`, [consumed Iroi damage rows](../../../../crates/data/src/native_damage/oneiroi.rs), `1075AwakenEffect` (cache-only awakening source), `DT_GameplayAbilityTipsData` (cache-only source; [consumed action titles](../../../../crates/data/src/ability_titles.rs)), [typed Rust healing parameters](../../../../crates/content/src/characters/iroi/parameters.rs) (original curve identity: `DT_OneiroiEffectFigure`).

## Additional client source bindings

Source notation below names an asset stem and JSON export ordinal (`#/N/Properties` or a named Function's `ScriptBytecode`). Installed source reports PC_140 / logic 566459. Description references: [Reference guide](https://neverness.app) and [Neverness](https://neverness.app/characters/iroi). Specific current-page comparisons are identified in the findings below.

### Alternate actions and packet inputs

The existing `DT_SkillDamageData` rows establish native coefficients at talent levels 1 / 8 / 9, categories, and resource channels for Iroi (`GA_Oneiroi_*`):

| Action / damage row (`GE_` prefix) | Native category | Coefficient at levels 1 / 8 / 9 | ChargeAdd / HeterochromeAdd / UnbalValue |
| --- | --- | --- | --- |
| Normal chain `Player_Oneiroi_Melee1` .. `Melee5_Damage` | A | 0.103–0.760 / 0.177–1.303 / 0.191–1.407 | 0.642–5.525 / 1.069–9.200 / 0.128–1.100 per hit |
| Branch attacks `Player_Oneiroi_Branch1..5_Damage` | A | 0.237–0.884 / 0.406–1.515 / 0.439–1.636 | 0.533–3.300 / 0.200–2.700 / 0.100–0.700 per hit |
| Plunge `Player_Oneiroi_AirAttack_Damage` | X | 0.360 / 0.617 / 0.666 | 2.300 / 3.800 / 0.500 |
| Critical Riposte `Player_Oneiroi_PerfectEvadeAttack_Damage` | Z | 1.340 / 2.297 / 2.480 | 3.400 / 5.600 / 2.500 |
| Support `Player_Oneiroi_QTE_Damage` | H | 2.000 / 3.428 / 3.702 | 3.900 / 0.000 / 2.500 |
| Skill `Player_Oneiroi_Skill_Gun_Damage` | E | 1.500 / 2.571 / 2.776 | 0.300 / 0.500 / 0.100 |
| Skill `Player_Oneiroi_Skill_Syringe_Damage` | E | 0.179 / 0.307 / 0.331 | 0.614 / 1.014 / 0.129 |
| Skill `Player_Oneiroi_Skill_Trumpet_Damage` | E | 1.250 / 2.142 / 2.314 | 0.200 / 0.400 / 0.000 |
| Lamb AI Skills (`GunAI/SyringeAI/TrumpetAI_Skill1/2`) | E | 0.416–1.884 / 0.713–3.229 / 0.770–3.487 | 0.000 / 0.000 / 0.000 |
| Lamb AI QTEs (`GunAI/SyringeAI/TrumpetAI_QTE`) | H | 2.000 / 3.428 / 3.702 | 3.900 / 0.000 / 2.500 |
| A2 Lamb Assists (`sheep_gun/syringe/trumpet_awaken2`) | E | 0.286–2.000 / 0.286–2.000 / 0.286–2.000 | 0.000 / 0.000 / 0.000 |
| Burst direct `Player_Oneiroi_UltraSkill_Damage` | Q | 3.000 / 5.141 / 5.553 | 0.000 / 0.000 / 1.500 |
| Burst periodic `Player_Oneiroi_UltraSkill1_Damage` | Q | 0.250 / 0.428 / 0.463 | 0.000 / 0.000 / 0.125 |

Critical Riposte uses GAName `GA_Oneiroi_PerfectEvade`, Support QTE uses `GA_Oneiroi_QTE`. The listed direct damage rows use NATURE (Anima). Skill executes a 9-packet train (1x Gun, 7x Syringe, 1x Trumpet), heals the team once, and grants 5% team DEF ignore for 20s and Base ATK-scaled team ATK (cap 500, self-excluded). Burst delivers direct `UltraSkill_Damage` and settles post-cast party heal (`Oneiroi_UltraSkill_Treat`).

### Passives and reaction enhancements

- **Passive 1 (Breakthrough 2):** `GA_Oneiroi_Passive_1` binds `Buff_Oneiroi075_Passive1`. `DT_ReactionExtendDataTable` row 1075 binds two entries with `AdditionalManagerCanExistNum=3`, one requiring this carrier and one additionally requiring `Buff_Kuhara055_Passive1`. Its Chinese description concerns a Vita Bud copy after the original expires, with no recursive copies: **Blossom**, not a "Cosmos reaction 7" inferred from legacy names. Whether overlapping entries select, replace or add their fields remains a native manager question; do not sum them to six or equate the value three to guaranteed simultaneous spawns.
- **Passive 2 (Breakthrough 4):** `GA_Oneiroi_Passive_2` binds `Buff_Oneiroi075_Passive2`.

### Awakenings

Source descriptions and selected IDs: `1075AwakenEffect#/rows/1075/AwakenEffectStructList`. These summaries describe configured effects; delivered trigger, recipient and clock rules require the consumers identified below.

- **A1:** Restores 3 Imagination per second while Iroi is off-field. Increases Imagination gain by +30% and grants Iroi maximum Imagination upon entering battle.
- **A2:** Summons Morpheus, Icelos, or Phantasos at random when any ally casts a skill, performing 1 assist attack that deals DMG equal to 200% of Iroi's ATK, and restores all team members' HP by 120% of Iroi's ATK (CD: 5s).
- **A3:** Increases Iroi's healing effects by +36%.
- **A4:** Increases the ATK Ratio of lambs that replace allies in the Regression state by +30% (Sweet Dreams, Deep Slumber, Little Prick, Double Dose, Lullaby Time, Off-Key).
- **A5:** Additional Sympathetic Nerves Effect: Increases all team members' ATK by +15% of Iroi's Base ATK for 20s.
- **A6:** Grants 100% HP, 50 Cycle Energy, and 50 Ultimate Energy to the character revived after Iroi casts 3.8-Billion-Year Mirage.
- **Resonance 3:** Increases the skill level of Collaboration (Normal), Future Self Continuity (Skill), and 3.8-Billion-Year Mirage (Burst) by +1; increases all team members' DEF by +30% while Iroi is on the team.
- **Resonance 6:** Increases all team members' Crit DMG by +25% while Iroi is on the team. Increases Iroi's DMG dealt by +15% and Crit Rate by +5% for each ally in the Regression state.

### Healing stat ownership and source-path conflict

The initial bundle's `Oneiroi_QTE_Treat`, `Oneiroi_Skill_Treat` and `Oneiroi_UltraSkill_Treat` (`CustomCalculateBaseMagnitude`, `#/1`) read the **instigator's current GetAtk**, not MaxHP or GetAtkBase. Each looks up its matching action level and the same-named `DT_OneiroiEffectFigure` curve, then returns `curve(level) * instigator GetAtk`; the explicit Level3-marker branch multiplies by `1 + TreatUpLv3`. The expansion's `Oneiroi_UltraSkill_TreatPeriod` and `Oneiroi_Awaken2_Treat` use analogous expressions, with the latter using Skill level. Invalid instigator/curve paths do not establish a successful zero heal. These helper functions decode without warnings.

At level 1, GetAtk 1000 gives QTE magnitude **600**, Skill **943**, Burst **1413**, periodic Burst **314**, and awakening-2 **1200** before the selected Level3 factor or native healing settlement. The saved Level3 factor 0.36 would turn QTE 600 into **816** on the admitted marker branch; base ATK is not substituted. `Oneiroi_Level3_HealUP#/1` is a separate HitActor player-HP-ratio predicate with an inclusive comparison to `Oneiroi_Level3_LowHPPer` and returns `Oneiroi_Level3_HealUP` or explicit zero. The saved threshold curve is **1.0**, not an inferred low-health percentage from its field name.

The initial `Buff_Oneiroi_QTE_Treat`, `...Skill_Treat` and `...UltraSkill_Treat` bind their calculators through `/2/Properties/Executions/0` (`CustomReplyHealthExecution`). `Buff_Oneiroi_UltraSkill_RealTreat` binds `Oneiroi_UltraSkill_TreatPeriod`. The simulator uses live final ATK for the selected heal paths.

The separate initial `Buff_Oneiroi_UltraSkill_Treat_Period#/2` declares duration `Oneiroi_UltraSkill_TreatPeriod_Time=14`, period `...TimePeriod=1`, and **bExecutePeriodicEffectOnApplication=false**. It is not itself fourteen settled heals or proof of a fourteen-second dream; the source logic's configured depletion constraint and early-removal path must be reconciled with that carrier.

### Imagination and lamb configuration

The expansion's **Player_075_Oneiroi#/19/Properties**, `OneiroiLogicObj`, explicitly sets **MoonThresholdValue=30**, **MaxMoonValue=100**, **AddMoonByCharacterDead=20**, and **DrainMoonSpeedInDream=8**. Its `GEMoonMap` is a separate resource channel: ordinary Melee1/2/3/4/5 map to **2/1/0.375/4/2.67**, `Buff_Oneiroi_Skill_Treat` to **16**, Riposte **4**, AirAttack **2**, QTE **10**, and separate AI lamb packet IDs to their listed values. These are per-key configured inputs, not automatic grants per admitted player input or per dummy recipient. Preserve fractional 0.375 and native dispatch/duplicate suppression as dependencies.

The object names three ordinary AI lamb classes (gun, syringe, trumpet) separately from three Fantasy classes. `SkillLambMap` requests one/two/three Branch lamb entries at Branch.1/.2/.3; ordinary Skill.1/.2/.3 select gun/syringe/trumpet respectively. Awaken2 lists three candidate spawn classes; array length/order does not establish uniform RNG or three simultaneous attacks. It also configures **Awaken2CD=5**, **HPMult=0.1**, **Awaken1MoonMult=0.3**, **Awaken6Mul=1**, **Awaken6HeterochromeValue=50**, and **Awaken6ChargeValue=50**. Native admission/mutation/capture and revival handling remain open.

The player export has three parser warnings; these are scoped observed logic fields, not a complete actor decode. At nominal full resource and uninterrupted configured drain, **100/8=12.5** provides a useful depletion constraint, not proof of the real clock, initial spend, threshold comparison or paused recovery. The [current guide](https://neverness.app), checked October 18, independently describes that maximum window and ATK-based awakening-2 healing, and distinguishes Ultimate pulses from DoT; use it as a description-level cross-check while retaining native dispatch and timing limits.

### Flat ATK grants and caps

The initial bundle's `Buff_Oneiroi_Skill_AtkUP#/1` binds additive **AtkAdd** to `Calc_Oneiroi_Skill_AtkAdd`. Its warning-free function (`#/2`) returns zero for OwnerActor==HitActor; otherwise it reads **owner GetAtkBase**, multiplies `Oneiroi_Skill_AtkAdd=0.2` and takes min with `Oneiroi_Skill_AtkAddMax=500` (`DT_OneiroiEffectFigure#/rows`, coordinate 0). These are flat recipient ATK points, not 20% of recipient or final source ATK. Source base ATK 1000/3000 gives 200/500 to a distinct recipient. The carrier's bound duration row is 20.

`Buff_Oneiroi075_Passive2_LV4_DamUP#/1` separately binds additive AtkAdd to `Calc_Oneiroi_Passive2_AtkAddLV4` and duration `Calc_Oneiroi_Passive2_Time=20`; `/2` requires `Con_1075_LV5`. The calculator (`#/2`) tests instigator `Buff_Oneiroi075_Level5`, explicitly returns zero without it, and otherwise returns `min(instigator GetAtkBase * 0.15,500)` using `Calc_Oneiroi_Passive2_AtkAdd_LV4`/`AtkAddMax_LV4`. A5 identity follows the actual Level5 marker, despite the asset's LV4 suffix. Base ATK 1000/4000 gives 150/500; unrelated CDO Chiz variables and ClampValue=(0,5,0) are unused. Source-recipient callbacks, refresh/stack interaction between the two carriers and effective clock remain open; these magnitudes do not prove their simultaneous uptime.

### Passive description coverage, reviewed October 18

Saved description source: `guide_iroi.json`, `skills[4..5]` (the saved extractor labels these passive records as Support Skill). These are description-level constraints, not recovered native callbacks.

Mirror Image describes one nonrecursive Vita Bud copy after three seconds, excluded from the normal Bud limit, firing 20 copied Pistils at 0.5-second intervals for 37.5% of the original Pistil damage. This conflicts with the saved extension-table description of copying after the original disappears; do not silently choose both triggers. Sympathetic Nerves describes healing granting the team 5% DEF Ignore for 20s. The native manager must settle copy admission/limits/cadence and the healing callback must settle recipients/refresh; the separately recovered A5 flat-ATK carrier does not replace this base passive.

### Healing-to-team passive source chain

`Buff_Oneiroi075_Passive2#/1/Properties/BuffEventEffectData/0` requests both `Buff_Oneiroi075_Passive2_DamUP` (one stack) and its separate LV4-named A5 ATK child on **TREATMENT**, with TriggerStackCount=1, BySelf=true and TargetTrigger=false. Its FINISH entry requests removal of both. The base child (`#/1`) binds additive **DefIgnore** to `Calc_Oneiroi_Passive2_DefIgnore`, duration `Calc_Oneiroi_Passive2_Time=20`; `/2` has CheckSourceDeath=false. The warning-free calculator (`#/2`) validates instigator ASC and returns **0.05** from the bound coordinate-zero figure row. It does not use the copied Chiz CDO curve or ClampValue vector.

This resolves the healing event request, separate DEF Ignore/flat-ATK children, stat and amount. Native TREATMENT semantics for overheal/zero healing, TriggerStackCount admission, recipient delivery and refresh/finish propagation remain open. Neither this selected parent nor the base child explicitly filters recipient identity in its function; do not add the Skill ATK helper's OwnerActor==HitActor exclusion here.

### A4 lamb coefficient additions

All six expansion `Calc_{Gun,Syringe,Trumpet}AISheep_Skill{1,2}_AtkPerUP:CustomCalculateBaseMagnitude` functions (`#/2`, warning-free) cast **InstigatorActor to AICharacter**, obtain its **GetLeader()** as a player, require the leader's `Buff_Oneiroi075_Level4`, and evaluate the same-named curve at that leader's **GA_Oneiroi_Skill level**. Without A4 they explicitly return zero. CDO ClampValue vectors are not return clamps. Their matching `GE_Player_Oneiroi_{GunAI,SyringeAI,TrumpetAI}_Skill{1,2}_Damage#/3/Properties/CustomApplicationModifierInfos` bind them with multiplier 1 to **CoefAdd**, not a general damage-bonus zone.

At levels **1 / 8 / 9**, the located added coefficients are:

| Lamb / packet | Added ATK coefficient |
| --- | --- |
| Gun Skill1 | 0.1665 / 0.2853 / 0.3081 |
| Gun Skill2 | 0.1248 / 0.2139 / 0.2310 |
| Syringe Skill1 | 0.2676 / 0.4587 / 0.4953 |
| Syringe Skill2 | 0.5352 / 0.9171 / 0.9906 |
| Trumpet Skill1 | 0.2826 / 0.4842 / 0.5232 |
| Trumpet Skill2 | 0.5652 / 0.9687 / 1.0461 |

Each matches 30% of the corresponding saved base row, e.g. level-eight Gun Skill1 **0.951 * 0.3 = 0.2853**, conditionally giving coefficient 1.2363 after addition. This resolves A4's coefficient magnitude, source level and modifier identity; native leader stat inheritance, AI attack cadence/selection, summon lifetime and delivered CoefAdd composition remain separate. It does not grant the bonus to the distinct Fantasy/Awaken2 packets without a matching consumer.

### Sheep-count-named helpers do not recover summon counts

Initial `Calc_Oneiroi_Skill_SheepCount_{Gun,Syringe,Trumpet}`, each warning-free `CustomCalculateBaseMagnitude#/2`, contains only a return of ReturnValue and EndOfScript, with no count read, summoning request or assignment. They are bound to **CoefAdd** on `GE_Player_Oneiroi_Skill_{Gun,Syringe,Trumpet}_Damage#/2/Properties/CustomApplicationModifierInfos`, not the separate AI packet classes used by A4 above. Their names are not evidence of one/three simultaneous lambs, a native count function or exclusion of alternate dispatch. Preserve the reached native player logic and concrete spawn arrays instead of treating an unassigned Blueprint return as the whole summon mechanic.

### Summoned Gun projectile packet identity

The ProjectileBase/PrimitiveComponent repairs re-read nine saved Oneiroi actor exports, all now without object-read warnings and with raw identities unchanged. Source/file pairs are in ; exports are in that cache's `projectile-components/data/local_assets/`. Repaired CDO `/2/ProjectileFuncArray` binds these active ProjectileHitExplodeEffect containers:

| Actor | Container ordinal | Selected damage class (`GE_Player_Oneiroi_` prefix) |
| --- | ---: | --- |
| AISheep_Gun_QTE_Guang (`462eb05597aa9284.json`) | 8 | GunAI_QTE_Guang_Damage |
| AISheep_Gun_QTE_Zhou (`853d279e8211dc4d.json`) | 8 | GunAI_QTE_Zhou_Damage |
| AISheep_Gun_Skill1 (`a55062f26bd3bc5e.json`) | 7 | GunAI_Skill1_Damage |
| SheepAI_GunSkill2 (`1679eff4505c555f.json`) | 12 | GunAI_Skill2_Damage |
| SheepAI_GunSkill3 (`1f9097f44de95bcc.json`) | 12 | **GunAI_Skill1_Damage** |
| SheepBranch (`18fed640ec318f5e.json`) | 12 | Branch1_Damage |
| Oneiroi_Branch5 (`e0da48d8fa093ffa.json`) | 12 | Branch5_Damage |

GunSkill3 explicitly reuses Skill1's packet and range rather than a similarly named Skill3 damage row. Each listed container also includes a separate hit-back effect. QTE_Guang and QTE_Zhou share DamageRange_SheepAI_Gun_QTE_Guang but select different damage classes; a shared range does not merge those packets. DefaultDisappearTime is 2 for the three AISheep entries, 0.5 for GunSkill2/3 and 0.75 for the two Branch entries. These fields do not establish summon attack cadence or real projectile lifetime. The other two reached actors, OneiroiMelee1/2, omit an explicit damage-function array; caller-supplied/inherited containers remain possible. Native leader/source attribution, summon dispatch, recipient deduplication, destruction and pending-delivery rules remain open.

### Branch Moon spending and lamb-event caller

Initial warning-free **GA_Oneiroi_Melee#/27/Properties/ConsumeSections** maps **Branch=20, Branch33=20, Branch5=10**. Its **TriggerJumpSectionImpl** (`#/26` → `/24`, 38..1161; ) sends unlisted sections directly to the montage parent. For a listed section it obtains the owning player's active OneiroiLogicObj. **IsInUltimateState()** bypasses this particular Moon check/write and requests the selected section; otherwise **MoonValue >= mapped cost** is required, then **AddMoonValue(-cost)** is requested before the parent jump. Insufficient Moon or failed logic lookup requests **Melee11** instead. A failed owning-player cast returns without that fallback. Exact equality is accepted: outside Ultimate, supplied Moon 20 admits Branch and requests -20, while 19 falls back; Branch5 with 10 requests -10. This resolves a per-section source request, separate from the 30-point Dream threshold, passive Moon gains and continuing Dream drain. Native setter/clamp, mutation success, section reentry and Ultimate clock remain open; a bypass here is not proof of globally cost-free Ultimate actions.

Its **OnReceiveEvent** (`#/25`) calls the montage parent, obtains the same active logic object from the owning player, converts ContainerTag to its name and calls **SpawnLambTriggerSkill(tag name,true)** on every reached valid path, without a Blueprint whitelist. This locates an actual lamb trigger caller; it is not a spawn on every admitted Normal input or proof that all tag names select an AI attack. Native tag routing, duplicate suppression, summon availability/attack cadence and recipient attribution remain with that named method.

The separate warning-free **GA_Oneiroi_Skill:TriggerJumpSectionImpl** (`#/18` → `/14`) first calls its montage parent, obtains the owning player's active OneiroiLogicObj, and only for exact section **Transform** requests **Buff_Oneiroi_Skill_CantChangePlayer** followed by **TransformPlayerIntoLamb()**. That carrier's `/1` is HasDuration **0.6**, target-aggregated, limit one, granting **State.Property.CantChangePlayer**. Skill OnReceiveEvent (`#/17`) has the same tag-name-to-SpawnLambTriggerSkill caller as Melee above. The reached Skill end only calls the parent; no explicit inverse transformation/removal is supplied by that override. This locates a transition and switch-lock request, not a measured 0.6-second lock or complete lamb restoration policy. Native transformation, tag enforcement/clock, parent cleanup and queued attacks remain open. 
### Damage-trigger caller joins

The [shared actor-table investigation](../../shared/action-timing.md#damage-trigger-actor-configuration-recovered-october-18) joins the saved ability/projectile subobject to its **DamageTriggerActorDataTable** row and its actual effect container. Below, tuple order is **(DelaySpawnTime, DelayTriggerTime, Period, duration, MaxTriggerCount, TriggerOnSpawn)**. These are serialized scheduler inputs, not measured hit times/counts. source ordinals below refer to the saved original bundle objects. Control/support effects are discussed separately from the damage projection.

| Caller subobject / event suffix | DamageTriggerConfigID | Configuration tuple | Selected damage effect class(es) |
| --- | --- | --- | --- |
| GA_Oneiroi_Melee#/28; Branch.3 | PlayerOneiroiBranchSyringe | (0.0, 0.42, 0.0, 1.1, 1, true) | GE_Player_Oneiroi_Branch2_Damage |
| GA_Oneiroi_Melee#/28; Branch.3 | PlayerOneiroiBranchTrumpet | (0.0, 0.3, 0.0, 1.1, 1, true) | GE_Player_Oneiroi_Branch3_Damage |
| GA_Oneiroi_Melee#/29; Melee.3 | PlayerOneiroiMelee3 | (0.0, 0.2, 0.1, 1.1, 8, true) | GE_Player_Oneiroi_Melee3_Damage |
| GA_Oneiroi_Melee#/30; Branch.2 | PlayerOneiroiBranchSyringe | (0.0, 0.42, 0.0, 1.1, 1, true) | GE_Player_Oneiroi_Branch2_Damage |
| GA_Oneiroi_Skill#/20; Skill.1 | PlayerOneiroiSkill | (0.0, 0.0, 0.0, 1.0, 1, true) | GE_Player_Oneiroi_Skill_Damage |
| GA_Oneiroi_Skill#/21; Skill.4 | PlayerOneiroiSkillGunNew | (0.0, 1.2, 0.0, 1.5, 1, true) | GE_Player_Oneiroi_Skill_Gun_Damage |
| GA_Oneiroi_Skill#/22; Skill.2 | PlayerOneiroiSkillSyringe | (0.0, 0.0, 0.1, 1.1, 7, true) | GE_Player_Oneiroi_Skill_Syringe_Damage |
| GA_Oneiroi_Skill#/23; Skill.3 | PlayerOneiroiSkillTrumpet | (0.0, 0.0, 0.0, 1.1, 1, true) | GE_Player_Oneiroi_Skill_Trumpet_Damage |
| GA_TriggerSheep_Gun_Awaken2#/7; Branch.1 | PlayerOneiroiSkillGun | (0.0, 0.0, 0.0, 1.5, 1, true) | GE_Damage_sheep_gun_awaken2 |
| GA_TriggerSheep_Syringe_Awaken2#/7; Branch.1 | PlayerOneiroiSkillSyringe | (0.0, 0.0, 0.1, 1.1, 7, true) | GE_Damage_sheep_syringe_awaken2 |
| GA_TriggerSheep_Trumpet_Awaken2#/7; Branch.1 | PlayerOneiroiSkillTrumpet | (0.0, 0.0, 0.0, 1.1, 1, true) | GE_Damage_sheep_trumpet_awaken2 |

Branch.3 contains separate Syringe/Trumpet entries with delays 0.42/0.3; do not select both without the caller predicates. Skill Gun uses delay 1.2 with Skill_Gun_Damage and an Adler_Skill_Float control class. Syringe has period 0.1/cap 7. The three Awaken2 trigger abilities instead select GE_Damage_sheep_*_awaken2, so they must not be substituted for ordinary Skill packets merely because their actor configurations are shared.

### Lamb QTE subscription and extra-sheep carrier lifecycle

Saved expansion **BP_sheep_gun/syringe/trumpet** each has complete functions **#/3..6**. On BeginPlay they call Actor's parent, get a player leader and its active **OneiroiLogicObj**, and under **IsAuthorityRole(sheep)** subscribe their AutoGenFunc to **OnTriggerQTEAbility**. The callback checks **AICharacter == self**, looks up **QTEAbilities[ReactionCharacterElementType]**, and only on a successful lookup requests **self ASC.K2_GiveAbilityAndActivateOnce(selected class,0,-1)**. Located CDO prefixes map **COSMOS → GA_Sheep_{Gun,Syringe,Trumpet}_QTE_Guang** and **INCANTATION → ..._QTE_Zhou**. These are source enum identities, not a new mapping of legacy reaction names. The native event producer, element selection, effective granted level and actual attack/reaction admission remain open. All three actor files retain five unrelated object-read warnings; their inherited CDO tails are not accepted AI defaults.

BeginPlay separately checks the leader's **Buff_Oneiroi075_Level6_extra** and calls **leader.K2_ActivateGameEffectsWithClass(self, Buff_Oneiroi075_Level6_extra_sheep, BufferData(...))**. EndPlay calls **leader.K2_RemoveGameEffectsWithClass(extra_sheep,1,null)** and unregisters the QTE delegate from that leader's logic. There is no explicit authority predicate on these carrier add/remove branches. Preserve the receiver and self argument: the native activation API's recipient/source interpretation and whether that removal reverses the same grant are not recovered by assuming both calls act on one ASC.

The warning-free **extra_sheep#/1** is **Infinite**, AggregateByTarget, cap **3**, NeverRefresh/NeverReset, adding **DamageUpGeneralBase=0.15** and **CritBase=0.05** per the two matching figure rows, multiplier 1. The distinct **Level6_extra#/2** adds **CritDamageBase=0.25**, Infinite/target-cap1, and on FINISH requests removal of extra_sheep with stack argument -1. These names concern the R6/Regression enhancement chain; they are not the separate ordinary A6 revival resource grant. Supplied one/three admitted stacks contribute **0.15/0.45** damage bonus and **0.05/0.15** crit chance within their respective additive zones, not a 1.15-per-stack independent multiplier. The three-stack cap does not prove three live lambs or a completed Regression lifecycle. Sources: `sheep-lifecycle-config.txt` and `DT_OneiroiEffectFigure`'s same-named rows.

### Lamb projectile target initialization and owner rewrite

The saved **BulletActor_AISheep_Gun_QTE_Guang/Zhou, BulletActor_SheepAI_GunSkill2/3, BulletActor_SheepBranch** and **BulletActor_Oneiroi_Branch5** each route **K2_CustomInitSpawnTrackActor#/4 → ExecuteUbergraph#/3**. An already valid GetTrackActor is retained. Otherwise they query **GetTargetsByTargetType(GetOwner(), Target Type, HitResults)** and, if the array is nonempty, select **HitResults[0].HitActor** for SetProjectileTrackActor. They do not explicitly choose nearest, randomize among targets or revalidate that selected actor. The event's supplied LockTarget, TrackTargetType and random/lock booleans are stored but are not used by this override's selection. CDO Target Type resolves **LockRange_Oneiroi_Skill** in the repaired exports; its warning-free range object supplies dimensions but no Blueprint recipient-selection implementation. The native query's ordering and fallback/empty behavior remain open.

For **GunSkill2/3, SheepBranch and Oneiroi_Branch5**, BeginPlay calls Actor's parent and tries GetOwner as an ability character. If that fails, it tries **GetOwner().GetOwner()**, and on success explicitly **SetOwner(that ability character)**. The reached path then assigns **ProjectileMovement.MaxSpeed=RandomFloatInRange(1200,2400)** and **InitialSpeed=MaxSpeed**. This recovers one owner rewrite and speed input, not guaranteed leader/instigator/stat inheritance or a travel duration. The [earlier projectile repair](#summoned-gun-projectile-packet-identity) left these function streams unchanged and resolved their original read errors. Recipient, source attribution and pending-delivery policy still require native consumers.

The warning-free **DamageRange_Sheep_FindTarget:K2_CheckCanSelectTarget#/2** is a separate, **unbound** candidate in the selected bundles: with a valid monster owner/player leader, an existing leader attack target restricts TargetingActor to that object; no valid attack target returns true. Failed casts leave its unassigned return path. No external caller was found, so this function is not substituted for LockRange_Oneiroi_Skill or treated as a proven rule for every lamb. Likewise **Con_Oneiroi_KillSelf#/2**, bound by **Buff_Oneiroi_KillSelf#/3**, explicitly accepts TargetActor cast to player, not every sheep by name; its copied Mint curve literal is unused. The carrier names **CurrentHPDamageExecution** with additive Source/snapshot SkillCoefficientMult=10. Its native execution, effective duration/default and actual producer remain unresolved; this does not prove a lamb death timer or revive rule.

### Branch/Awaken2 pre-delay and healing request

Warning-free **GA_Oneiroi_TriggerGEBase#/1..3** waits **FirstDelay > 0** before invoking the [shared trigger dispatcher](../../shared/action-timing.md#reached-trigger-ability-dispatcher-recovered-october-18); nonpositive FirstDelay invokes it directly. Actual children configure **Branch=0.25**, **Gun_Awaken2=1.2**, **Syringe_Awaken2=0.3**, **Trumpet_Awaken2=0.55**, with each separately declaring DelayExecContainer=0.5 and DelayEndAbility=0.1. They inherit the parent's explicit FirstExecute=true: the 0.5 loop wait is not another automatic pre-delay on the first tag. Native task clocks/admission and cancellation remain separate, so these sums are not measured combat timestamps.

Each Awaken2 child's **#/7** spawns **DamageActor_OneiroiAwaken2** with its own already joined Gun/Syringe/Trumpet damage container. That actor's **ReceiveBeginPlay#/3 → ExecuteUbergraph#/2**, 10..263, gets its owner as player and requests **owner.K2_ActivateGameEffectsWithClass(self, Buff_Oneiroi_Skill_Awaken2, BufferData(...))**. The warning-free carrier (`#/2`) binds **CustomReplyHealthExecution**, additive Source/snapshot **SkillCoefficient**, to the already recovered **Oneiroi_Awaken2_Treat** helper (current instigator ATK × Skill-level curve, with its Level3 branch). It has HasDuration=0.1, Period=1 and target-cap1. This locates a spawn-triggered healing request alongside the attack, not a successful-hit requirement, guaranteed same-recipient heal or a one-second healing cadence. Native executor/recipient propagation and immediate-period ordering remain open. The actor has one inherited read warning; the reached function is complete. Sources: `remaining-action-target-config.txt` and `remaining-action-target-callers.txt`.

### Dream periodic damage, healing and A1 cue consumers

Warning-free **Buff_Oneiroi_UltraSkill_Damage#/2** declares HasDuration **13**, period **1**, no immediate periodic execution, and **GameplayCue.Display.Oneiroi.UltraSkillDamage**. Newly read **GC_Oneiroi_UltraSkill_Damage:OnWhileActiveEvent#/5 → ExecuteUbergraph#/1** requires MyTarget player, **IsMMO_Server OR IsHybridMode_Client**, active OneiroiLogicObj and **IsInDreamState**; it binds **OnEndDreamState** and caches that player. **OnExecuteEvent#/3** repeats the target/mode/logic/Dream checks, then with valid cached player/mode calls GetTargetsByTargetType using **Target Type** and iterates its **HitResults**, not OutActors. For each HitActor castable to AbilityCharacter it queries the cached player's **GA_Oneiroi_UltraSkill** level and requests **GE_Player_Oneiroi_UltraSkill1_Damage on that actor attributed to the cached player**, stack0/strength1. The derived CDO **#/6** supplies **DamageRange_Oneiroi_UltraSkill**, whose independently warning-free CDO **#/1** is SphereRadius 2000/MaxCount 20. No deduplication appears in the loop; a HitResults limit is not proof of twenty unique or actually hit targets. The native cue registration and periodic OnExecute dispatch still own actual ticks/clock, so duration13/period1 is not a confirmed thirteen-hit train.

OnExecute with a reached non-Dream state instead requests removal of all **UltraSkill_Damage** from MyTarget. The bound **GC_Oneiroi_UltraSkill_Damage_AutoGenFunc#/2** acts only when callback **bInDream=false**: it obtains the cached player's active logic, requests the same removal and unsubscribes from OnEndDreamState. **OnRemoveEvent#/4** itself reaches an empty branch; do not invent unconditional delegate cleanup on every removal reason. These located requests narrow Dream-end behavior without recovering native Dream/Moon transitions or pending-tick cancellation.

The already located **UltraSkill_Treat_Period#/2** names **GameplayCue.Display.Oneiroi.SkillTick**. **GC_Oneiroi_SkillTick:OnExecuteEvent#/2 → /1** requires MyTarget player, **IsHybridMode_Client OR IsMMO_Server**, and active logic. With **GetMoonValue()<=0** it requests **UltraSkill_Treat_Period removal twice**; both statements name the same class, not one heal carrier and one damage carrier. With positive Moon it instead requests **Buff_Oneiroi_UltraSkill_RealTreat on that player**, with the cue actor as source object argument. The native healing context/capture/recipient propagation remains separate from the already located current-ATK TreatPeriod calculator. This graph reads Moon without a visible deduction; it does not establish one resource spend per heal or team healing on every tick.

**Buff_Oneiroi075_Level1#/1** names GameplayCue.Display.Oneiroi.Level1. **GC_Oneiroi_Level1:OnExecuteEvent#/2 → /1** requires a player MyTarget with **GetMainCharacterID()==1075 AND NOT GetIsControlledCharacter()**, then requests **Buff_Oneiroi075_Level1_Moon** on that same player. The graph has no numeric Moon mutation or additional marker test. The selected Moon carrier **#/2** is OnlyServer, HasDuration **0.45**, target-cap1, NeverRefresh/NeverReset, with an GlobalGameplayEffectComponent, CheckSourceDeath=false. This is a located conditional carrier request, not a proved amount/recipient list or 0.45-second regeneration cadence. These cue graphs are complete; the subsequent HaloBuffActor recovery rereads all three CDOs without their initial tail warnings and confirms their exact matching configured cue tags. Sources: `cue-iroi-tag-callers.txt`, `iroi-a1-moon-carrier.txt` and `roster-cue-extraction.json`. Native clocks, live registration, resource settlement and cancellation return conditions remain open.

## Unknown execution policies

Native source-query order, AI contact cadence, proxy settlement and exact clock projection remain unresolved. The simulator uses the stated actor timers and Dream release policy. Geometry is outside the stationary-dummy model.

## Relative combat timer binding

`Oneiroi_UltraSkill` Common.EndAbilitySkill at 4.004747 montage seconds. Retrieved serialized notify; selecting it as the global timer release is a model assumption. The consumed typed binding is `CINEMATIC_RELEASE` in this owner's Rust module. Successful commitment opens a generation-owned cinematic pause; rejection opens none. Cancellation or defeat clips the executed interval. This ends the cinematic pause independently of continuing buffs, fields or summons. Global timer composition and the source/assumption boundary are defined in [shared clocks](../../shared/clocks-and-action-timing.md).

Under the shared paused-world policy, the16-second Burst cooldown freezes during its own cinematic. An unextended12.5-second Dream can therefore expire before that cooldown becomes ready; a later legal Burst does not restore the expired Moon reservation. Dream lifetime and its first pulse phase begin at actual release, preserving full remaining lifetime through earlier setup and cancellation rules. During active Hotori Time Stop its deployed lifetime advances while ordinary pulses pause; other cinematics freeze both. These global clock choices are explicit conservative assumptions, distinct from the sourced release coordinate and Moon rate.
