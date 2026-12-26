# NTE DSL reference

A `.nte` script describes a team, its equipment, the targets and the actions to take in combat. Each trial starts from the same setup and runs the rotation against its own live combat state.

## Quick start

Run this script in Studio to try a five-second rotation. Shinku starts with full energy and no equipment. She uses her Skill whenever it is ready and attacks between casts.

```nte
options duration=5 iteration=1;

shinku char lvl=80/80 awakening=0 talent=8;
shinku add stats atk%=0.2 cr%=0.3;
target hp=10000000 def=1080 resist%=0.2;
active shinku;

while .time < .duration {
    if .shinku.skill.ready { shinku skill; }
    else { shinku attack; }
}
```

With `duration=5`, the simulation ends at five combat seconds even if an action is still in progress. To try exactly five attacks instead, use `options stop=victory iteration=1;` and replace the loop with `shinku attack:5;`.

| To do this | See |
| --- | --- |
| Set the run length, trials or starting stamina | [Options](#options) |
| Configure a build or starting resources | [Characters and equipment](#characters-and-equipment) · [Additional stats](#additional-stats) |
| Add dummies, incoming hits or interruptions | [Targets](#targets) · [Scenario events](#scenario-events) |
| Switch, aim, hold or dodge | [Rotation](#rotation) · [Action parameters](#action-parameters) |
| Time the next input or wait for energy | [Time and waiting](#time-and-waiting) |
| Inspect or change combat state | [Live fields](#live-fields) · [Set statements](#set-statements) |
| Write conditions and loops | [Expressions and control flow](#expressions-and-control-flow) |
| Try a team rotation or check syntax | [Examples](#examples) · [Grammar](#grammar) |

## Script structure

1. Start with one `options` statement. Options can use arithmetic and literals.
2. Declare one to four distinct characters, at least one target and exactly one `active` character. Declare a character before adding gear or selecting them. Place any scenario events after the characters and targets they reference.
3. Write the rotation. The first action, wait, `let`, control statement or live write ends setup. You cannot add declarations inside the rotation.

Use `const` during setup for numbers that later declarations and the rotation can share. The sections below use short fragments. For runnable scripts, see [Quick start](#quick-start) and [Examples](#examples).

```nte
const extra_atk = 0.1;
mint char lvl=80/80 awakening=[1,3] talent=8;
mint add stats atk%=0.2+extra_atk;  # Adds 30% of base ATK
```

To share a title with your script, put `#@name="Akane Rin · Stain / Blackbird / Elyms / Linko"` on its own line before the first statement. Studio reads this optional comment and updates it when you rename the script. Click the title or pencil to rename. Without a name comment, a custom title stays in your browser and a newly pasted script takes its name from the team.

### Names and values

- End declarations, actions, assignments and calls with `;`. Blocks use `{` and `}`. Whitespace and line breaks separate tokens. Both `#` and `//` start line comments.
- Names are case-sensitive. Use bare script IDs such as `akane`, `fork_door` and `streetboxer`. Studio's snippet picker supplies the spelling for each character, weapon and set. Quote text selections such as `sync="akane"`.
- Separate fields with spaces in declarations and commas inside brackets. Write each key once per declaration. Unknown names and duplicate keys fail.
- Put `%` on the **key**. Values are fractions. `resist%=0.2` sets 20% resistance, `atk%=0.2` adds 20% of base ATK and `atk=200` adds 200 flat ATK.
- Times use seconds by default. `0.2`, `0.2s`, `200ms` and `200000us` denote the same duration. A time must resolve to a whole number of microseconds.
- Arithmetic is exact. `0.1+0.2 == 0.3` is true. Integer fields reject fractions even when a floating-point calculation would round them to an integer. Numeric literals allow up to 1,000 digits and reduced fractions up to 4,096 bits per part. Safe integers have magnitude at most 9,007,199,254,740,991.

## Options

```nte
options duration=120 iteration=1000 seed=42 input_delay=20ms swap_delay=60ms;
```

| Field | Default | Meaning |
| --- | --- | --- |
| `strict` | `true` | Set `false` to [wait or skip with warnings](#when-an-input-fails) on supported blocks and allow [excess CRIT Rate](#crit-rate-above-100). |
| `stop` | `time` | In `time` mode, [ending the rotation early](#ending-a-run) fails if targets survive. Use `victory` to finish at target defeat or rotation end. |
| `duration` | Required for `time` | Positive relative combat time. Defeating all targets can end a run earlier. |
| `iteration` | `1000` | Positive whole number of trials in Studio. The CLI command `run-script` runs one trial with the script's seed. |
| `seed` | `42` | Nonnegative safe integer. Trials start with this seed and increment it by one. |
| `puka` | Omitted | Puka Boot Camp level, integer 0–20. Applies to every party member. Leave Settings blank to omit it. Explicit `0` grants no bonuses. |
| `crit` | `random` | `random` rolls eligible action hits. `fixed` makes those hits noncritical. Scorch still rolls at 50% per tick. |
| `workers` | Automatic | Studio uses `0` for automatic selection or `1`–`128` workers for a fresh run, including the aggregator. A resumed run uses one worker. |
| `input_delay` | `0` | Nonnegative delay before each ordinary input after the first press. |
| `swap_delay` | `0` | Nonnegative delay before each explicit or implicit switch after the first press. |

See [Time and waiting](#time-and-waiting) for the two clocks, final effects and how delays combine.

### Shared stamina

Supply all four fields in the same `options` statement to track one stamina pool across switches. Some actions, including paid dodges and their follow-ups, require this setup.

```nte
options duration=10 iteration=1
    stamina_capacity=100 initial_stamina=80
    stamina_use_efficiency%=1 stamina_recovery_rate=10;
```

| Field | Value |
| --- | --- |
| `stamina_capacity` | Positive maximum. |
| `initial_stamina` | Starting amount from zero through capacity. |
| `stamina_use_efficiency%` | Positive cost multiplier. At `1` a dash costs 15 stamina. |
| `stamina_recovery_rate` | Units restored per second of advancing World time. Zero disables recovery. |

Each spend pauses recovery for two World seconds. Recovery continues across switches up to capacity. A paid dodge has a 0.9-second character cooldown. Character effects can change recovery. A rejected input spends nothing and leaves the recovery timer unchanged. Without a profile, only actions that can run without stamina accounting are available.

## Characters and equipment

```nte
mint char lvl=80/80 awakening=[1,3] talent=8
    +params=[start_energy=0,start_hp%=0.75];
mint add weapon=fork_lingganzhongjiezhe refine=1 lvl=80/80;
mint add cartridge=firefliesandtheforest count=4;
mint add stats hp=5600 atk=420 cr%=0.28 cd%=1.16;
```

### Character declaration

Each character needs `lvl`, `awakening` and `talent`. Equipment and additional stats are optional.

| Field | Meaning |
| --- | --- |
| `lvl=80/80` | Current level and level cap at a legal progression step. |
| `awakening=3` | Select the first three effects. Use a rank from 0 to 6. |
| `awakening=[1,3]` | Alternative to a rank. List distinct effects from 1 to 6 in any order. `[]` selects none. |
| `talent=8,8,8,6` | Purchased levels in Normal, Skill, Ultimate and Support Skill order. Each level must be legal for the character's progression. |
| `talent=6` | Sets all four levels to 6, equivalent to `talent=6,6,6,6`. |

`awakening=[1,3]` unlocks effects 1 and 3 at awakening level 2. Resonance bonuses use the number selected and activate at three and six. Enter purchased levels before bonuses.

### Initial parameters

Write optional fields directly on the `char` line or group them in `+params=[...]`. Initial values apply before combat-entry effects. A preload does not count as earning the resource during combat.

| Field | Default | Allowed values |
| --- | --- | --- |
| `start_hp` | Full | Positive whole HP up to effective maximum. |
| `start_hp%` | Full | Fraction greater than zero and at most 1. Choose this or `start_hp`. |
| `start_energy` | Full | Zero through capacity. Use whole units except for Hotori, who accepts fractions. Shinku caps at 60 and Hotori at 120. |
| `start_cycle` | `0` | Whole Esper Cycle from 0 to 100. |

`start_hp%` uses maximum HP after equipment and added stats. The simulator rounds down once and rejects a result of zero HP.

| Character | Additional fields | Values and defaults |
| --- | --- | --- |
| Adler | `start_karma` | 0–20 whole stacks, default 0. |
| Akane Rin | `start_string_energy` | 0–30 whole points, default 0. Three-effect resonance raises the entry minimum to 30. |
| Blackbird | `start_malice` | 0–60, default 0. A living Blackbird gains 20 on entry. |
| Chaos | `start_crime` | 0–1000, default 0. |
| Chiz | `start_grains`, `start_loans` | Savings and drawn principal, each initially 0. Caps depend on level and awakening 1. |
| Chiz | `start_skill_stocks` | 0–3 whole stocks, default 3. |
| Daffodil | `start_resonance` | 0–2 whole points, default 0. Grants neither Eyes nor Phantom Step. |
| Edgar | `start_keys` | 0–3 whole keys, default 0. |
| Haniel | `start_plot` | 0–4 whole points, or up to 6 with awakening 1. Default 0. |
| Hathor | `start_power` | 0–6 whole points, default 0. |
| Iroi | `start_moon` | 0–100, default 0. Awakening 1 fills Moon to 100 on entry. |
| Jiuyuan | `start_bullets` | 0–6 whole bullets, default 0. |
| Lacrimosa | `technique` | `morning` (default), `tomato`, `tome`, `swallow`, `arachne` or `rider` for her ordinary Skill. |
| Zankou | `start_kindling` | 0 or 1, default 0. |
| Zero | `gender` | `male` (default) or `female` for the whole fight. Use `zero char lvl=80/80 gender=female awakening=6 talent=9,10,10,8;` or place `gender=female` in `+params`. Both use the same `zero` commands and party slot. Normal and Support packets and input timing depend on the selection. |

### Weapons and cartridges

- `add weapon=...` equips one compatible weapon. Supply `refine=1` through `refine=5`. The optional `lvl=current/cap` defaults to `80/80`.
- For Contemplative Cat (`fork_mamen`), add `fons` to the weapon line. The passive requires a nonnegative safe integer when triggered. Write `fons=0` for zero stacks.
- `add cartridge=... count=...` equips 1–4 pieces from one set. Only declared two- and four-piece effects apply automatically. Supply console and module stats with `add stats`. The script does not model layouts or specialization.

## Additional stats

Repeated `add stats` lines add together. All values are nonnegative. Omitted keys add zero and leave innate and equipment stats intact.

| Keys | Contribution |
| --- | --- |
| `hp`, `atk`, `def` | Flat points. |
| `hp%`, `atk%`, `def%` | Fractions of the base stat. Total = base × (1 + sum of fractions) + flat additions. |
| `cr%`, `cd%` | Critical rate and critical damage bonus. `cr%=0.3` adds 30 percentage points. |
| `dmg%` | General damage bonus, including eligible physical and Mental damage. True damage bypasses it. |
| `anima%`, `chaos%`, `cosmos%`, `incantation%`, `lakshana%`, `psyche%` | Elemental bonus added to `dmg%` on matching hits, including delayed and off-field hits. |
| `mental%` | Bonus for Mental damage, separate from Psyche. |
| `ci`, `bi` | Flat Cycle Intensity and Break Intensity. Percentage forms are unsupported. |
| `ce%` | Charge Efficiency added to the multiplier for eligible energy gains. |
| `heal%` | Outgoing healing bonus, sampled from the healer at each heal. |
| `shield%` | Outgoing shield bonus, sampled when the shield is granted. Existing shields keep their capacity. |

### CRIT Rate above 100%

With `crit=random`, strict scripts require combined static CRIT Rate at or below 100%. Set `strict=false` to allow a higher value. Combat bonuses can push either mode above 100%. A hit at 100% or higher always crits with the usual critical damage and consumes no random draw.

In relaxed random runs, expand the notification strip below progress to see which characters exceeded 100%. It turns green for information alone and yellow when rotation warnings are present. For each character, Studio pools completed iterations and shows

- Hits above 100% as a count and share of hits that use the character's CRIT Rate. Each target counts separately. Fixed chances and hits that cannot crit are excluded.
- Damage from those hits as a share of the character's total damage.
- Minimum, average and maximum excess over those hits only. A 112% chance contributes 12 percentage points.

## Targets

Targets are stationary dummies. The first is `t0`, the second is `t1` and so on, in declaration order. Each needs `hp`, `resist%` and at least one of `def` or `lvl`. When both are present, `def` sets defense and `lvl` still sets the level.

```nte
target hp=10000000 lvl=80 resist%=0.2 psyche%=0.1 mental%=0.3;
target hp=5000000 def=800 resist%=0 boss=true
    break_gauge=15 max_break_gauge=30 broken_duration=3s discord_fraction%=0.1;
```

| Field | Default | Meaning |
| --- | --- | --- |
| `hp` | Required | Positive whole starting HP. |
| `max_hp` | `hp` | Whole maximum HP, at least `hp`. |
| `def` | `600 + 6 × lvl` | Nonnegative whole current DEF. For example, `lvl=80` gives 1080 DEF. |
| `base_def` | `def` | Nonnegative whole base DEF for effects that scale with it. |
| `resist%` | Required | Common resistance fraction. |
| `anima%`, `chaos%`, `cosmos%`, `incantation%`, `lakshana%`, `psyche%` | `resist%` | Replace the common resistance for that element. |
| `mental%` | `resist%` | Resistance to direct Mental damage and standard Nova, independent of `psyche%`. |
| `lvl` | `80` | Whole target level. Must be positive for incoming damage calculated before defense. |
| `original_atk` | Omitted | Nonnegative whole initial ATK. Required when Haniel's Nova extraction uses it. |
| `boss` | `false` | Assume Boss status for effects that check it. |
| `control_immune` | `boss` | Prevent successful control and effects that depend on it. Use `boss=true control_immune=false` for a controllable boss. |

Use `true` or `false` for the two flags. All eligible targets are in range. The selected [aim target](#aim-and-switching) and each ability's target limits determine who gets hit. Giving a target ATK does not schedule incoming hits.

### Break

Omit the Break fields for a dummy without a gauge. To start with a full gauge, provide `break_gauge` and `broken_duration`, for example `break_gauge=30 broken_duration=3s`. `max_break_gauge` defaults to `break_gauge`. Set it explicitly for a partially filled or empty gauge. Gauges accept exact fractions. The maximum and duration must be positive, and the current gauge must be between zero and the maximum, inclusive.

If Scorch and Nova overlap and trigger Discord on a breakable target, provide `discord_fraction%` in the range `(0, 1]`. There is no universal default. Each trigger removes that fraction of the original maximum gauge, scaled by the target’s incoming Break efficiency. With 15 of 30 remaining and normal efficiency, `discord_fraction%=0.1` removes 3 and leaves 12.

## Scenario events

Schedule events during setup. They can occur while the rotation waits or a character acts. Use nonnegative times and declare the affected characters and targets first. See [Combat clocks](#combat-clocks) for pauses.

### Scenario damage (fixed `incoming` and periodic `hurt every`)

```nte
incoming mint at=250ms damage=500;
incoming mint at=1s damage=1000 source=t0 basis=before_defense;
hurt every interval=2s,3s amount=100,300 actor=active;
```

- `incoming` hits the named character at `at`, even after a switch. Both `at` and `damage` are required. Equal-time fixed hits keep declaration order.
- By default (`basis=externally_mitigated`), `damage` is the amount after defense. Use `source=t0` to identify the dummy responsible. With `basis=before_defense`, a source is required and the simulator applies the recipient's current DEF using the source's level.
- `hurt every` requires `interval` and `amount`. Supply one value or two comma-separated bounds, inclusive. The first hit follows one interval. Each later interval starts at the preceding hit. Ranges are sampled uniformly using the trial seed. Fixed values consume no random draws.
- Intervals must be positive. Damage and amounts must be nonnegative safe integers. Periodic damage uses `actor=active` by default, resolving the recipient at delivery. Use `actor=mint` to keep a fixed recipient.

Shields and other incoming effects can still change HP loss. Taking damage does not declare a successful dodge or parry.

### Dummy events and interruptions

```nte
dummy t0 proximity at=100ms in_proximity=true;
dummy t0 attack_start at=500ms actor=hathor;
interrupt hathor at=1s;
combat hathor at=1500ms leaving=true;
```

| Declaration | Effect |
| --- | --- |
| `dummy … proximity` | Set a proximity condition for effects that check it. Supply `in_proximity=true` or `false`. |
| `dummy … attack_start` | Signal the start of an attack aimed at the named `actor`. Schedule any damage separately. |
| `interrupt name` | Interrupt that character at the scheduled time. The action determines which pending effects survive. |
| `combat name` | Set `leaving=true` to leave combat or `leaving=false` to enter. This is independent of who is on field. |

All four require `at`. The dummy defaults to `t0`. Write the ID after `dummy` or use `target=t1` once. These observations introduce no movement or enemy AI.

## Rotation

Write the character once per action list. Commas sequence inputs for that character from left to right. Append `:N` to repeat just the preceding input. Use [loops](#loops) for computed counts.

```nte
mint attack:3, skill;
sakiri swap;
sakiri attack[target=t1]:2;
```

The last line aims both attacks at the second dummy. Each press evaluates its parameters again and uses the current combo step, form and resources.

### Actions

| Input | Effect |
| --- | --- |
| `attack` | Perform one Normal Attack or its current replacement. |
| `skill` | Use the current Skill, including an earned recast. |
| `burst` | Use the current Ultimate or finisher. |
| `swap` | Switch to the named character. |
| `special` | Toggle aim for Adler, Elyms, Jiuyuan or Nanally. Lacrimosa deals damage and toggles ranged and melee forms. |
| `arc` | Use the equipped weapon's active ability where supported, e.g. Silent Garden, Eclipse, Justice Executioner or Black Tome. |
| `dash` | Dodge. A successful Critical Dodge or parry requires an explicit assumption. |
| `jump` | Jump or cancel an action when the character's current state permits it. |
| `plunge` | Attack on landing using the specified flight time and height bonus. |

In aim mode each `attack` fires one aimed shot. Another `special`, a successful `dash`, `skill`, `burst` or field exit ends aiming. Waiting preserves aim. Lacrimosa starts ranged and keeps her chosen form across switches.

### Aim and switching

- `active mint;` chooses the starting character without triggering a switch. Requesting an action from an off-field character switches to them first.
- A character must spend 900 ms of [absolute time](#combat-clocks) off field before returning. Cinematics and Time Stop count toward this cooldown. Lacrimosa must also finish any copied transformation. Other ready characters can enter as soon as the current action allows switching.
- Both explicit and implicit switches check the incoming character at the press, after `swap_delay`. In strict mode an early return stops the run. Use `delay(...)` before the switch to adjust its timing.
- In strict mode an explicit `swap` to the character already on field stops the run with an error at the attempted press. To switch only when needed, use `if !.mint.onfield { mint swap; }`. To let time pass, use `wait(200ms);` with the desired duration.
- A qualifying switch automatically triggers a Support Skill. Use `.mint.support.ready` to check for it. An explicit `swap` makes it possible to evaluate the new state before choosing the next input.
- The simulator skips the automatic Normal that can occur in game when switching mid-animation. Use `daffodil swap; daffodil attack;` to request a hit during a gap in the rotation.
- `target=t1` takes a bare dummy ID. An explicit ID stays selected and must exist even in an unused branch. Area attacks can still hit other eligible targets.
- Without `target`, each press aims at the first living dummy in declaration order after input delay. Switches and repeated attacks select again each time. Already locked hits keep their target. When no dummy survives, combat ends.
- `mint swap[target=t1];` aims the switch, including eligible Support and Cycle effects. `mint attack[target=t1];` aims the attack following any implicit switch. An aim choice does not change the default for later inputs.

### Action parameters

Put parameters after the action, before any repetition count. Use commas inside the brackets. Flags accept `true`, `false` or an expression evaluating to exactly 0 or 1. Optional flags default to false. Each action accepts only the choices supported by that character and move.

| Parameter | Use |
| --- | --- |
| `target=t1` | Select the [aim target](#aim-and-switching). |
| `after=300ms` | Press this button exactly 300 ms after the preceding [player input](#input-windows). |
| `hold=200ms` | Hold for a nonnegative duration. The character determines the resulting move, cost and timing. |
| `moving=true` | Request movement during an explicit hold, e.g. Baicang's held attack after a dodge. |
| `approach=true` | Replace Mint's first Normal with the approach and advance to step two. |
| `stocks=3` | Reserve two or three existing stocks for Chiz's held Skill. Default 2. |
| `sync="akane"` | Select Linko's partner or ordered team for a Skill or Ultimate. |
| `airtime=500ms` | Positive time from `plunge` to landing. |
| `height_bonus%=0.5` | Fraction from 0 to 1. Required for `plunge`, optional for Hathor's falling route. |
| `launchable=false`, `landing=3s` | Supply both with Hathor's held `attack` or explicit held `swap`. Landing time is positive and measured from that input. |
| `back=true` | Request a Back Dodge on `dash`. The default direction is Front. |
| `critical=true` | Assume a successful Critical Dodge on `dash`. |
| `parry=true` | Assume a successful parry on an eligible dodge or entry. |

### Holds and character choices

Omit `hold` for an ordinary press. A duration is a player choice in seconds. The time to the next input also depends on the move and the current state.

| Character | Example and rule |
| --- | --- |
| Chiz | `attack` is a Normal, `attack[hold=0]` is tap Barren and `attack[hold=200ms]` can continue a Normal into held Barren. `skill[hold=10s,stocks=3]` reserves the third stock for Full. |
| Daffodil | Even `attack[hold=0]` selects the held Normal. A Front Dodge can suspend a Normal, while a Back Dodge cancels it. |
| Chaos | Use `attack[hold=1s]` for a neutral Verdict. Shorter positive holds require a valid combo or continuation window. |
| Haniel | `attack[hold=200ms]` selects Cannon. Shorter holds are taps. |
| Exe | `attack[hold=50ms]` during a Normal's hold window can trigger Network Penetration. |
| Hathor | `attack[hold=1.5s,launchable=false,landing=3s,height_bonus%=0.5]` selects the falling route. Use an explicit stamina profile. |
| Nitsa | At 100 Scattered Thoughts, `skill:4` enters Hyperempathy and uses all three Dread Manifest attacks. Use `attack[hold=200ms]` for Checkmate with any remaining Emotion. |
| Zankou | `zankou attack[hold=200ms], skill;` requests enhanced entry from Reality. Both Ultimate variants use `burst`. |

Linko's Skill accepts one teammate or `"xiaozhen"`. It defaults to the first teammate, then Xiaozhen if alone. Her Ultimate defaults to team order. Select up to three distinct teammates in order or use `sync=""` to skip selections.

```nte
linko skill[sync="akane"];
linko burst[sync="akane,elyms,blackbird"];
```

### Dodges and counters

Use [shared stamina](#shared-stamina) for paid and directional dodges. `critical` and `parry` describe independent successes. Neither flag bypasses costs, cooldowns or input timing.

- `nanally dash[critical=true], attack;` requests a paid dodge and then Critical Riposte. Waiting keeps the opportunity. Another action or field exit clears it. Mint and Exe also use a following `attack` for their response.
- `dash[parry=true]` requires a paid dodge by Blackbird, Hathor, Haniel, Mint or Exe. Each character applies their own response.
- `daffodil swap[parry=true];` requires a switch from another character and an available Phantom Step charge.

There are no separate `qte`, `riposte` or `parry` commands.

### Jumps and plunges

```nte
mint jump, plunge[airtime=500ms,height_bonus%=0.5];
```

Linko, Mint, Zankou and Zero require a new successful `jump` for each `plunge`. Mint needs a landing or interruption before another grounded action. Her optional plunge `hold` starts at the plunge input and must last past landing to continue into a hold.

Other supported plunges use `airtime` to declare airborne entry directly. Hathor requires a stamina profile. Jiuyuan, Lacrimosa, Sakiri, Shinku and Skia have no plunge input.

Jump support is independent of plunge support. Adler, Aurelia, Jiuyuan, Lacrimosa, Sakiri, Shinku and Skia have no `jump` input. Some characters can jump only during an action's cancel window.

### Input windows

Write the buttons in order. The simulator uses the next button's earliest supported transition, including the direction of a Dodge and the duration of a hold. For example, `lacrimosa skill, attack;` queues the Rider slam and `blackbird attack, attack[hold=200ms];` selects a held continuation.

Automatic attacks, Skills and Ultimates preserve pending direct hits and effects of the current animation. They can skip recovery after those events. Independent projectiles, fields and damage over time keep their own clocks. Jump and Dodge can cut off hits. An ordinary tap Skill can continue off field after a [switch](#aim-and-switching) unless the character has a switch restriction.

The simulator checks conditions that select an immediate input at possible transition times. Intervening events can change the choice. An explicit wait, state write (including a variable declaration or assignment) or observation alone uses ordinary completion. Unknown transitions also use ordinary completion.

#### Exact presses

Put `after` on the next button to set the interval from the preceding player press in absolute combat time. An immediately selected exact input evaluates its arguments at that press. For example, Zankou's held Normal has two stages. The second stage does not restart the interval or re-evaluate the selected button.

| Rotation | Result |
| --- | --- |
| `nanally skill, burst;` | Let the Skill deliver its hits and effects before the Ultimate. |
| `nanally skill, burst[after=0ms];` | Attempt the Ultimate at the same timestamp, after events already due. |
| `nanally skill, burst[after=300ms];` | Attempt the Ultimate exactly 300 ms after the Skill press. |
| `nanally skill; delay(300ms); nanally burst;` | Add 300 ms to the automatic transition. |
| `nanally skill; wait(0); nanally burst;` | Wait for ordinary Skill recovery. |

An available Ultimate can interrupt the same character's attack or Skill, including Elyms' second and third Skills. Future contacts and effects tied to the interrupted animation are lost. Already settled costs and damage remain. Other inputs still require their own gates. An early illegal press fails at the requested time.

Use a nonnegative duration with microsecond precision. An exact press replaces `input_delay` or `swap_delay` for that press. For an off-field character the interval applies to the implicit switch and the following ability uses normal timing. An exact press requires a previous press, cannot fall in the past and cannot share a button with `delay()`.

### When an input fails

The simulator checks the actual input after any switch, delay and same-time events. By default, insufficient energy, an active cooldown or a blocked transition stops the run at that input. The diagnostic identifies the attempted input and its absolute combat time. If the relative clock differs, it shows both times. Cooldown and recovery errors show the remaining seconds. Energy and stamina errors show the available amount, cost and shortfall. Strict mode never retries the input automatically. Use a [readiness check](#live-fields) to choose an alternative, or an explicit wait when you know what needs to happen. Unsupported combinations and missing inputs for damage effects also produce diagnostics. Failed or incomplete runs cannot contribute to a successful comparison.

Set **Blocked actions** to **Relaxed** in Studio or write `options duration=120 strict=false;` in the script. The setting travels with the script. For ordinary live presses the simulator records a warning and applies these rules.

- Wait for Skill, Ultimate, dodge and swap cooldowns, known recovery and switch restrictions, timed stock refills and predictable stamina recovery. Recheck the input against live state after waiting. Time, pending hits and effects advance normally. Configured input delays apply once.
- Wait for energy if passive recovery or pending combat events can fund the action. Otherwise skip it. The Ultimate gauge includes Hotori's Timepiece for both Skill and Ultimate and Shinku's Defiant Spirit for her initial Ultimate.
- Skip redundant swaps, unavailable permissions, exhausted stance limits and shortages without a known recovery. Examples include Blackbird's expired Skill permission and Shinku's missing Fading Reason. A rejected press spends nothing. An already completed switch stays in effect.

Exact `after` presses, unsupported actions, invalid parameters, execution limits and [early rotation endings](#ending-a-run) keep their normal error rules. Make sure a loop can still advance time if every attempted action is skipped.

Expand the yellow strip below progress to inspect affected trials, waiting time, skipped inputs and up to five source lines per character and cause. The averages at the top include all completed trials. Each character's wait average covers affected trials only. Replay shows individual attempts in the event log.

## Time and waiting

### Combat clocks

**Relative time** measures combat progress. It pauses during ordinary Ultimate cinematics and Hotori's active Time Stop. **Absolute time** measures elapsed simulation time, including those pauses.

| Input or value | Clock | What happens during a pause |
| --- | --- | --- |
| `.time`, `duration` with `stop=time` | Relative | The elapsed value and progress toward the limit freeze. |
| `wait`, `wait_until`, input delays, character return cooldowns | Absolute | Time continues to elapse. |
| `incoming`, `hurt every`, `dummy` | World | The remaining delay is preserved until the world resumes. |
| `interrupt`, `combat` | Absolute | Events keep their scheduled times. |
| `.duration` with `stop=victory` | Absolute | Reports the independent safety limit, even if `duration` was supplied. |

For example, after a two-second cinematic, `wait_until(10s);` can finish at eight seconds on `.time`. Use `.time` for decisions based on combat progress. Studio uses relative time for DPS by default. Choose Absolute in Results to include pauses.

In Replay, choose Relative to skip pauses during playback and seeking. All hits still count. Switch to Absolute to watch them unfold, or step through individual events on either clock.

### Delays and waits

| Statement | When to use it |
| --- | --- |
| `delay(20ms);` | Press the next button 20 ms after its automatic transition. The previous action can still be in progress. |
| `wait(0.5);` | Allow ordinary action completion and then idle for half a second. |
| `wait_until(10s);` | Wait until the absolute clock reaches 10 seconds. If it has passed, continue immediately. |
| `wait_for_energy(60);` | Wait for the active character to reach at least 60 energy. Supply a whole threshold from zero through capacity. |

```nte
mint attack;
delay(20ms);
mint attack;
wait(500ms);
mint attack;
wait_until(5s);
```

Local delays add together and require a following input. Put them immediately before that input. The first press uses only local delay. Later automatic presses also use `input_delay` or `swap_delay`, including presses inside `attack:3`.

For example, with `swap_delay=60ms input_delay=20ms`, a later off-field `mint skill;` adds 60 ms before the switch and 20 ms before the Skill. A preceding `delay(30ms);` adds 30 ms to the switch. Cooldowns, resources and pending hits can change before either press.

An energy wait follows actual gains, including passive recovery. It checks only the threshold. A cooldown or other requirement can still block the next action. If the threshold cannot be reached before the limit, the run is incomplete.

### Ending a run

- With `stop=time` (the default), cover the full relative `duration` unless all targets die. If the rotation runs out of inputs early, the run fails at that point and reports the time remaining. To let delayed effects settle until the limit, end with `while .time < .duration { wait(.duration - .time); }`. The loop accounts for pauses during an absolute wait. At the limit the simulator stops, including during an action or ordinary wait. Later inputs and hits do not count.
- With `stop=victory`, defeating all targets or finishing the rotation ends the run successfully. Effects can resolve through the last input's completion window or a final wait. Add `wait(2s);` to include two more seconds of delayed hits. An authored `duration` does not set this endpoint.
- An independent absolute safety limit defaults to 3,600 seconds. Pauses consume that budget. A run cut short by a safety limit is incomplete.

## Live fields

Read a field with a leading dot. Each read samples the current state after events already due at that instant. Reads do not change state or draw random numbers. Logical fields return 1 or 0. Cooldowns and timers use seconds.

### Global fields

| Field | Value |
| --- | --- |
| `.time` | Elapsed relative combat seconds. |
| `.duration` | Relative time limit in time mode, absolute safety limit in victory mode. |
| `.target.hp` | Current HP of `t0`, even when an action targets another dummy. |
| `.actor.energy` | Active character's energy, including fractional energy for Hotori. |
| `.team.stamina`, `.team.staminamax` | Current stamina and capacity. Both require the complete [stamina profile](#shared-stamina). |

### Character fields

Replace `name` with the character ID, for example `.mint.skill.ready`. You can read a character's state while they are off field.

| Field | Value |
| --- | --- |
| `.name.onfield` | Whether the character currently controls the field. |
| `.name.hp`, `.name.hpmax`, `.name.hpratio` | Current HP, effective maximum and fraction of that maximum. |
| `.name.energy`, `.name.energymax` | Current balance and capacity. For Shinku these refer to Defiant Spirit. |
| `.name.skill.ready`, `.name.burst.ready` | Cooldown, resource and mode readiness of the current tap. A hold can require additional stocks. |
| `.name.skill.cd`, `.name.burst.cd` | Seconds until the selected variant’s cooldown or timed lock ends, including the next refill when out of stocks. Zero can still mean a resource or mode requirement is unmet. |
| `.name.support.ready` | Support available on the next legal switch against the first living dummy. A targeted switch checks its own target. |
| `.name.arc.ready` | Readiness of the next weapon activation. Zero if the equipment has no supported Arc. |
| `.name.normal` | Next Normal input, starting at 1 for a fresh chain. The current form determines the sequence. |
| `.name.res.cycle` | Whole Esper Cycle. |

Readiness helps choose an input. A switch, recovery window or change before the actual press can still prevent it. For example, a ready Skill while off field does not guarantee an immediate switch.

### Character-specific fields

Append the field pattern to the character ID. For Akane Rin, for example, `.akane.res.string` gives points, `.akane.cadenza.active` tests a state and `.akane.mods.cadenza` gives the remaining time. An absent or expired timed effect returns zero. An unknown field raises an error.

| Character | `.res.<resource>` | `.<state>.active` | `.mods.<timer>` |
| --- | --- | --- | --- |
| Adler | `karma` | `aiming`, `blessing` | `blessing` |
| Akane Rin (`akane`) | `string` | `overtone`, `reverb`, `cadenza`, `anthem`, `perfect_pitch`, `a1`, `a4`, `r6` | `overtone`, `reverb`, `cadenza`, `anthem`, `a1`, `a4`, `r6` |
| Aurelia | `crescendo` | `cadenza`, `crescendo` | `cadenza`, `crescendo` |
| Baicang | `words` | `domain` | `domain` |
| Blackbird | `malice` | `transformed`, `out_of_combat` | `skill_permission` |
| Chaos | `crime` | `dread_echo` | — |
| Chiz | `grains`, `loans`, `skill_stocks` | `debt`, `surplus`, `market`, `hoarding`, `out_of_combat` | `market` |
| Daffodil | `resonance`, `phantom_steps` | `eyes`, `phantom_handle` | `eyes`, `phantom_handle` |
| Edgar | `keys` | `finnegans_wake`, `out_of_combat` | `finnegans_wake` |
| Elyms | `connection`, `optical_illusion`, `consumed_stacks`, `on_the_line` | `power_e1`, `power_e2` | — |
| Exe | `frames`, `rating`, `echoes` | `shader_compile` | `shader_compile` |
| Fadia | — | `lilith`, `out_of_combat` | `lilith` |
| Haniel | `plot`, `harmony` | `hootie`, `paranormal_ace`, `symphony_token`, `out_of_combat` | `hootie`, `paranormal_ace`, `symphony_token` |
| Hathor | `power` | `emergency_delivery`, `out_of_combat` | — |
| Hotori | — | `rewind`, `time_stop` | `momentary_gaze` |
| Iroi | `moon` | `dream`, `ivory_dream`, `horn_dream` | `dream` |
| Jiuyuan | `bullets` | `aiming` | — |
| Lacrimosa | — | `ranged`, `melee` | — |
| Linko | `modulation` | `oversync`, `xiaozhen` | `oversync` |
| Mint | — | `riposte_guard`, `attendance`, `crit_damage` | `riposte_guard`, `attendance`, `crit_damage` |
| Nanally | — | `aiming`, `authority`, `underboss` | `authority`, `underboss` |
| Nitsa | `scattered_thoughts`, `condensed_emotion`, `reforged_self`, `renewed_resolve` | `hyperempathy` | — |
| Sakiri | — | `defeat_bonus`, `team_atk` | `defeat_bonus`, `team_atk` |
| Shinku | `fading_reason`, `crimson_judgment`, `menacing_gaze` | `menacing_gaze`, `surging_crimson` | `surging_crimson` |
| Skia | — | `gnaw` | `gnaw` |
| Zankou | `kindling` | `reality`, `illusion`, `enhanced_entry`, `enhanced_soulcross`, `bloodfeast`, `free_inferno`, `hunt`, `delusion`, `scorch_enhancement` | `illusion`, `free_inferno`, `hunt`, `delusion`, `scorch_enhancement` |
| Zero | — | `support_atk` | `support_atk` |

- Elyms's `connection` is 0 for Weak, 1 for Medium and 2 for Strong. `optical_illusion` and `consumed_stacks` range from 0 to 4, `on_the_line` from 0 to 6.
- Exe's `frames` and `rating` are exact points. `echoes` counts live Digital Echoes.
- Hotori's Katana finisher is Normal input 6. Check `.hotori.time_stop.active` between presses to avoid continuing the chain after Time Stop ends. In strict mode a switch attempted while it is prohibited fails immediately.
- `.mint.riposte_guard.active` tracks the Skill reset timer, separate from the opportunity to perform a Riposte.
- `out_of_combat` tracks combat transitions independently of `onfield`.
- For permanent effects such as Zankou's Hunt with awakening 1, use the state flag to test whether the effect is active.

## Set statements

Use `set` without the leading dot on the destination. Only the paths below are writable. To specify a starting value, prefer [initial parameters](#initial-parameters).

| Statement | Effect and limits |
| --- | --- |
| `set lacrimosa.params.technique = rider;` | Override Lacrimosa's technique after her declaration and before the rotation. |
| `set shinku.res.cycle = 100;` | Set any named party member's Cycle to a whole value from 0 to 100. Works off field and clears fractional carry. |
| `set shinku.res.menacing_gaze = 8;` | Set 0–8 whole stacks, up to 16 with awakening 4. Off-field writes require awakening 3. |
| `set target.t1.break_gauge = 5.5;` | Reduce or keep the current gauge of a living, unbroken target with a complete [Break profile](#break). |
| `set target.t1.break_gauge = 0;` | Trigger Broken, including normal party contributions and subsequent recovery. |

Live writes happen at the current timestamp after already scheduled events. A manual gauge change bypasses Break Efficiency and gives no character credit for dealing gauge damage. It leaves pending attacks intact.

```nte
set shinku.res.cycle = min(100, .shinku.res.cycle + 25);
if .shinku.res.cycle == 100 { shinku attack; }
```

## Expressions and control flow

### Variables and operators

`let` declares a mutable number. `const` fixes a number at declaration. Each block has its own scope. Assignment updates the nearest binding. Redeclaring a name in the same scope or assigning to a constant fails.

```nte
let next_skill = .time;
repeat 3 {
    if .time >= next_skill && .mint.skill.ready {
        mint skill;
        next_skill = .time + 5s;
    }
    mint attack:3;
}
```

Operators in order of decreasing precedence are unary `+`, `-`, `!`, then `* / %`, `+ -`, `< <= > >=`, `== !=`, `&&` and `||`. Binary operators at the same level group left to right. Parentheses override grouping. Division and remainder by zero fail.

Zero is false. Comparisons and logical operators produce 0 or 1. `&&` and `||` skip the right side when the left side decides the result. Boolean literals work in conditions and flag fields. Numeric variables and arithmetic require numbers.

| Function | Result |
| --- | --- |
| `min(a, b, ...)`, `max(a, b, ...)` | Smallest or largest of one or more numbers. |
| `clamp(x, low, high)` | Limit `x` to the inclusive interval. Requires `low <= high`. |
| `abs(x)` | Absolute value. |
| `floor(x)`, `ceil(x)` | Round down or up to the nearest integer in that direction. |

### Conditions

Use `if`, optional `else if` branches and an optional `else`. Only the first matching branch runs. This example prioritizes the Ultimate, then the Skill, then a Normal Attack.

```nte
if .mint.burst.ready { mint burst; }
else if .mint.skill.ready { mint skill; }
else { mint attack; }
```

### Loops

| Form | Behavior |
| --- | --- |
| `repeat 3 { mint attack; }` | Evaluate a nonnegative whole count once. |
| `while .time < .duration { mint attack; }` | Test before each iteration. Use with `stop=time`. |
| `for i in 0..3 { mint attack; }` | Visit 0, 1 and 2. Use `1..=3` to include 3. |
| `for let i=0; i<3; i=i+1 { mint attack; }` | Initialize once, test before each iteration and update after the body. |

Range bounds are signed safe integers evaluated once before introducing the read-only counter. The step is always one. A reversed range is empty.

`break` exits the innermost loop. `continue` skips to its next iteration, including the update in a three-part `for`. Combat state persists across iterations. Ensure that each path through a `while` loop can make progress. A loop that only reads fields cannot advance combat time.

## Examples

### Wait for energy and switch

Hotori starts one point short of her Ultimate. This complete script waits for passive recovery and uses Katana inputs only during Time Stop. Both characters are unequipped.

```nte
options stop=victory iteration=1;
hotori char lvl=80/80 awakening=0 talent=8 start_energy=119;
mint char lvl=80/80 awakening=0 talent=8;
target hp=10000000 def=1080 resist%=0.2;
active hotori;

wait_for_energy(120);
hotori burst;
while .hotori.time_stop.active {
    hotori attack;
}
mint swap, skill, attack:3;
```

### Studio team rotations

These complete scripts are available in Studio's Team list.

- [Akane Rin · Stain](../presets/studio/akane-stain.nte) selects Linko's partners and repeats three Normal chains after each Ultimate.
- [Hotori · Blossom](../presets/studio/hotori-blossom.nte) uses Katana input windows in a repeating team rotation.
- [Chiz · Charge](../presets/studio/chiz-charge.nte) checks Skill stocks and Cycle before switching.
- [Exe · Nova](../presets/studio/exe-nova.nte) chains Normals into a short hold and checks Shader Compile.
- [Zankou · Break](../presets/studio/zankou-break.nte) waits for enhanced Soulcross and checks for a free Ultimate.

## Grammar

This EBNF describes statement structure. The tables above specify valid field names, required values and combinations. Quoted tokens are literal, brackets indicate optional parts and braces indicate repetition.

```ebnf
script       = options { declaration | constant | technique } { statement } ;
options      = "options" pair { pair } ";" ;
declaration  = character | weapon | cartridge | stats | target | active
             | hurt | incoming | dummy | interrupt | combat ;
character    = name "char" character_field { character_field } ";" ;
character_field = "lvl" "=" level | "awakening" "=" awakening
               | "talent" "=" talents
               | "+" "params" "=" "[" [ pairs ] "]" | pair ;
technique    = "set" "lacrimosa.params.technique" "=" ( name | string_literal ) ";" ;
awakening    = integer | "[" [ integer { "," integer } [ "," ] ] "]" ;
weapon       = name "add" "weapon" "=" name weapon_field { weapon_field } ";" ;
weapon_field = "refine" "=" integer | "lvl" "=" level | "fons" "=" expression ;
cartridge    = name "add" "cartridge" "=" name "count" "=" integer ";" ;
stats        = name "add" "stats" pair { pair } ";" ;
target       = "target" pair { pair } ";" ;
active       = "active" name ";" ;
hurt         = "hurt" "every" hurt_pair { hurt_pair } ";" ;
incoming     = "incoming" name pair { pair } ";" ;
dummy        = "dummy" [ target_id ] ( "attack_start" | "proximity" )
               pair { pair } ";" ;
target_id    = "t" integer ;
interrupt    = "interrupt" name pair { pair } ";" ;
combat       = "combat" name pair { pair } ";" ;
pair         = key "=" expression ;
pairs        = pair { "," pair } [ "," ] ;
hurt_pair    = key "=" expression [ "," expression ] ;
key          = identifier [ "%" ] ;
level        = integer "/" integer ;
talents      = expression [ "," expression "," expression "," expression ] ;
boolean      = "true" | "false" ;
statement    = action_list | variable | constant | assignment | setter | expression ";"
             | conditional | while_loop | for_loop | repeat_loop
             | "break" ";" | "continue" ";" ;
action_list  = name action { "," action } ";" ;
action       = ( "attack" | "skill" | "burst" | "swap" | "special"
               | "dash" | "arc" | "plunge" | "jump" )
               [ "[" [ pairs ] "]" ] [ ":" integer ] ;
variable     = "let" identifier "=" expression ";" ;
constant     = "const" identifier "=" expression ";" ;
assignment   = identifier "=" expression ";" ;
setter       = "set" ( name ".res.cycle" | "shinku.res.menacing_gaze"
               | "target." target_id ".break_gauge" ) "=" expression ";" ;
block        = "{" { statement } "}" ;
conditional  = "if" expression block { "else" "if" expression block } [ "else" block ] ;
while_loop   = "while" expression block ;
for_loop     = "for" "let" identifier "=" expression ";" expression ";"
               identifier "=" expression block
             | "for" identifier "in" expression ( ".." | "..=" ) expression block ;
repeat_loop  = "repeat" expression block ;
expression   = logical_or ;
logical_or   = logical_and { "||" logical_and } ;
logical_and  = equality { "&&" equality } ;
equality     = comparison { ( "==" | "!=" ) comparison } ;
comparison   = sum { ( "<" | "<=" | ">" | ">=" ) sum } ;
sum          = product { ( "+" | "-" ) product } ;
product      = unary { ( "*" | "/" | "%" ) unary } ;
unary        = ( "+" | "-" | "!" ) unary | primary ;
primary      = number | time_literal | boolean | string_literal | identifier
             | field | call | "(" expression ")" ;
field        = "." identifier { "." identifier } ;
call         = identifier "(" [ expression { "," expression } [ "," ] ] ")" ;
time_literal = number ( "s" | "ms" | "us" ) ;
number       = integer [ "." digit { digit } ] ;
integer      = digit { digit } ;
identifier   = ( letter | "_" ) { letter | digit | "_" } ;
name         = identifier ;
string_literal = ? single- or double-quoted text with backslash escapes ? ;
letter       = "A".."Z" | "a".."z" ;
digit        = "0".."9" ;
```
