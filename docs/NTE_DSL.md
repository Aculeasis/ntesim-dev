# NTE DSL reference

A `.nte` script describes a team, its equipment, the targets and the actions to take in combat. Each trial starts from the same setup and runs the rotation against its own live combat state.

## Quick start

Paste this script into Studio and run it. Shinku uses her Skill whenever it is ready and attacks between casts.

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

`duration=5` stops the run at five combat seconds, even mid-action. To run a fixed sequence instead, change the first line to `options stop=victory iteration=1;` and replace the loop with `shinku attack:5;`. The run can then finish with the target still alive.

| To do this | See |
| --- | --- |
| Set the run length, trials or starting stamina | [Options](#options) |
| Configure a build or starting resources | [Characters and equipment](#characters-and-equipment) · [Additional stats](#additional-stats) |
| Compare stat choices | [CRIT balance](#crit-balance) · [Damage formula](#damage-formula) |
| Add dummies, incoming hits or interruptions | [Targets](#targets) · [Scenario events](#scenario-events) |
| Switch, aim, hold or dodge | [Rotation](#rotation) · [Action parameters](#action-parameters) |
| Time the next input or wait for energy | [Time and waiting](#time-and-waiting) |
| Inspect or change combat state | [Live fields](#live-fields) · [Set statements](#set-statements) |
| Write conditions and loops | [Expressions and control flow](#expressions-and-control-flow) |
| Try a team rotation or check syntax | [Examples](#examples) · [Grammar](#grammar) |

## Script structure

1. Start with one `options` statement. Use literals or arithmetic here. Constants and live fields become available later.
2. Declare one to four distinct characters, at least one target and exactly one `active` character. Declare a character before adding gear or selecting them. Place any scenario events after the characters and targets they reference.
3. Write the rotation. The first action, wait, `let`, control statement or live write ends setup.

Use `const` during setup to share numbers with later declarations and the rotation. For complete scripts, see [Quick start](#quick-start) and [Examples](#examples).

```nte
const extra_atk = 0.1;
mint char lvl=80/80 awakening=[1,3] talent=8;
mint add stats atk%=0.2+extra_atk;  # Adds 30% of base ATK
```

To name the script, put `#@name="Mint"` on its own line before the first statement.

### Names and values

- End each declaration, action list, assignment or standalone call with `;`. Enclose blocks in `{` and `}`. Both `#` and `//` start line comments.
- Names are case-sensitive. Use bare script IDs such as `akane`, `fork_door` and `streetboxer`. Studio's snippet picker supplies the spelling for each character, weapon and set. Quote text selections such as `sync="akane"`.
- Separate fields with spaces in declarations and commas inside brackets. Write each key once per declaration. Unknown names and duplicate keys fail.
- Put `%` on the **key**. Values are fractions. `resist%=0.2` sets 20% resistance, `atk%=0.2` adds 20% of base ATK and `atk=200` adds 200 flat ATK.
- Times use seconds by default. `0.2`, `0.2s`, `200ms` and `200000us` denote the same duration. A time must resolve to a whole number of microseconds.
- Write decimals with a leading digit, as in `0.5`. Arithmetic is exact, so `0.1+0.2 == 0.3` is true. Integer fields reject fractional results. Safe integers have magnitude at most 9,007,199,254,740,991.

## Options

```nte
options duration=120 iteration=1000 seed=42 input_delay=20ms swap_delay=60ms;
```

| Field | Default | Meaning |
| --- | --- | --- |
| `strict` | `true` | Set `false` to [wait for or skip blocked inputs](#when-an-input-fails). |
| `stop` | `time` | In `time` mode, [ending the rotation early](#ending-a-run) fails if targets survive. Use `victory` to finish at target defeat or rotation end. |
| `duration` | Required for `time` | Positive relative combat time. Defeating all targets can end a run earlier. |
| `iteration` | `1000` | Positive whole number of trials in Studio. The CLI command `run-script` runs one trial with the script's seed. |
| `seed` | `42` | Nonnegative safe integer. Trials start with this seed and increment it by one. |
| `puka` | Omitted | Puka Boot Camp level for the whole party, integer 0–20. `0` grants no bonuses. |
| `workers` | Automatic | Studio uses `0` for automatic selection or `1`–`128` workers for a fresh run, including the aggregator. A resumed run uses one worker. |
| `input_delay` | `0` | Nonnegative delay before each ordinary input after the first press. |
| `swap_delay` | `0` | Nonnegative delay before each explicit or implicit switch after the first press. |

See [Time and waiting](#time-and-waiting) for how delays combine and when the run ends.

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

Each spend pauses recovery for two [World seconds](#combat-clocks). Switching preserves the pool and recovery timer. A paid dodge has a 0.9-second cooldown per character. A rejected input spends nothing and leaves the timer unchanged.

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
| Zero | `gender` | `male` (default) or `female`. Both use the ID `zero`. The choice affects Normal and Support hits and input timing for the whole fight. |

### Weapons and cartridges

- `add weapon=...` equips one compatible weapon. Supply `refine=1` through `refine=5`. The optional `lvl=current/cap` defaults to `80/80`.
- For Contemplative Cat (`fork_mamen`), add `fons` to the weapon line. The passive requires a nonnegative safe integer when triggered. Write `fons=0` for zero stacks.
- `add cartridge=... count=...` equips 1–4 pieces from one set. Only declared two- and four-piece effects apply automatically. Supply console and module stats with `add stats`. The script does not model layouts or specialization.

## Additional stats

Enter console, module and permanent combat modifiers with `add stats`. The simulator already includes innate stats, weapon stats and declared set effects. Values must be nonnegative. Repeated lines add together.

Use `party add stats` for permanent bonuses shared by every character, such as real-estate bonuses:

```nte
party add stats cr%=0.04;  # Real estate: +4 percentage points of CRIT Rate
party add stats atk%=0.10 hp=500;
```

Party rows accept personal-row keys and exact expressions, including earlier setup constants. Place them anywhere in setup, before or after characters. Each row applies once to every final party member, on or off field, stacking with other rows, personal additions and Puka. Initial HP fractions use the resulting Max HP. Exclude party bonuses from personal totals; the build editor keeps them separate.

| Keys | Contribution |
| --- | --- |
| `hp`, `atk`, `def` | Flat points. |
| `hp%`, `atk%`, `def%` | Fractions of the base stat. Total = base × (1 + sum of fractions) + flat additions. |
| `cr%`, `cd%` | CRIT Rate and CRIT DMG bonus. `cr%=0.3` adds 30 percentage points. |
| `dmg%` | General damage bonus, including eligible physical and Mental damage. True damage bypasses it. |
| `anima%`, `chaos%`, `cosmos%`, `incantation%`, `lakshana%`, `psyche%`, `mental%` | Damage-type bonus added to `dmg%` on matching hits, including delayed and off-field hits. |
| `ci`, `bi` | Cycle Intensity and Break Intensity in points. `bi` increases Break damage without increasing gauge loss. |
| `ce%` | Charge Efficiency added to the multiplier for eligible energy gains. |
| `heal%` | Outgoing healing bonus, sampled from the healer at each heal. |
| `shield%` | Outgoing shield bonus, sampled when the shield is granted. Existing shields keep their capacity. |

### Combat modifiers

| Keys | Contribution |
| --- | --- |
| `attack_dmg%` | Basic Attack damage bonus, selected by the delivered packet's damage classification, not the input command. |
| `skill_dmg%` | Skill damage bonus. Charged, plunge and Support packets use their own damage classification. |
| `burst_dmg%` | Ultimate damage bonus. An Ultimate-created effect does not automatically deal Ultimate damage. |
| `summon_dmg%` | Damage bonus for packets explicitly tagged as Summon damage. Off-field, delayed and Follow-up damage alone do not qualify. |
| `resist_pen%` | Common resistance penetration, including Mental and ordinary physical damage. |
| `anima_pen%`, `chaos_pen%`, `cosmos_pen%`, `incantation_pen%`, `lakshana_pen%`, `psyche_pen%`, `mental_pen%` | Replace the common authored penetration for that channel. An omitted key inherits `resist_pen%`; explicit zero overrides it. |

Eligible bonuses share the [damage-bonus zone](#damage-factors); Summon can combine with Attack, Skill or Burst. Penetration also applies to reactions and Break.

Party and personal penetration resolve channel overrides independently, then add. For example, `party add stats resist_pen%=0.10;` plus `mint add stats resist_pen%=0.20 mental_pen%=0;` grants Mint 10% Mental penetration and 30% in other channels. The personal zero does not cancel the party bonus.

```nte
mint add stats burst_dmg%=0.30 resist_pen%=0.25 mental_pen%=0;
```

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
| `anima%`, `chaos%`, `cosmos%`, `incantation%`, `lakshana%`, `psyche%`, `mental%` | `resist%` | Replace the common resistance for that damage type. |
| `lvl` | `80` | Whole target level. Must be positive for incoming damage calculated before defense. |
| `original_atk` | Omitted | Nonnegative whole initial ATK. Required when Haniel's Nova extraction uses it. |
| `boss` | `false` | Assume Boss status for effects that check it. |
| `control_immune` | `boss` | Prevent successful control and effects that depend on it. Use `boss=true control_immune=false` for a controllable boss. |

Use `true` or `false` for the two flags. All eligible targets are in range. The selected [aim target](#aim-and-switching) and each ability's target limits determine who gets hit. Giving a target ATK does not schedule incoming hits.

### Break

Omit the Break fields for a dummy without a gauge. To start with a full gauge, provide `break_gauge` and `broken_duration`, for example `break_gauge=30 broken_duration=3s`. `max_break_gauge` defaults to `break_gauge`. Set it explicitly for a partially filled or empty gauge. Gauges accept exact fractions. The maximum and duration must be positive, and the current gauge must be between zero and the maximum, inclusive.

Depleting the gauge triggers Break damage from the party. Broken alone grants no extra vulnerability. `broken_duration` is the [World time](#combat-clocks) to refill the original maximum. If an effect halves the maximum before Break, the refill takes half as long.

If Scorch and Nova trigger Discord on a breakable target, supply `discord_fraction%` greater than 0 and at most 1. Each trigger removes that fraction of the original maximum, scaled by incoming Break efficiency. With 15 of 30 remaining and normal efficiency, `discord_fraction%=0.1` removes 3 and leaves 12.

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

Write the character once and separate inputs with commas. `:N` repeats only the preceding input. Use a positive integer literal such as `:3`. For a variable count, use [`repeat n { mint attack; }`](#loops).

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

In aim mode each `attack` requests one aimed shot. Another `special`, a successful `dash`, `skill`, `burst` or field exit ends aiming. Waiting preserves aim. Lacrimosa starts ranged and keeps her chosen form across switches.

Nanally can leave aim before her last shot fires. With zero input delay, `nanally special, attack:3, special;` lands only two shots. To land all three, use `nanally special, attack:3; wait(0); nanally special;` to let the last shot finish.

### Aim and switching

`active mint;` starts Mint on field without triggering a switch. Requesting an action from an off-field character switches to them first. Use an explicit `swap` to check the new state before choosing an action.

- A character must spend 900 ms of [absolute time](#combat-clocks) off field before returning. Cinematics and Time Stop count. Lacrimosa must also finish any copied transformation.
- The simulator checks both explicit and implicit switches after `swap_delay`. In strict mode, an early return or a redundant `swap` stops the run. Use `delay(...)` to adjust the timing or `if !.mint.onfield { mint swap; }` to avoid a redundant switch.
- The simulator skips the automatic Normal that can occur in game when switching mid-animation. Request it explicitly with `daffodil swap, attack;`.

**Target selection.** By default, each press selects the first living dummy in declaration order after input delay. Repeated inputs select again. Hits already locked to a target keep it.

- `target=t1` locks that input to the second dummy. If it dies, single-target hits can miss. The ID must exist even in an unused branch. Area attacks can still hit other targets.
- `mint attack[target=t1];` aims the attack at `t1`. Any implicit switch still uses the default target.
- `mint swap[target=t1], attack[target=t1];` aims both the switch (including Support and [Esper Cycle](#esper-cycle)) and the attack at `t1`.

### Esper Cycle

A qualifying switch automatically triggers Support and normally spends 100 Cycle from the **outgoing** character. To test an opening Support, give that character `start_cycle=100` and check `.mint.support.ready` before switching to Mint. The reaction triggers when Support hits the selected dummy and the dummy survives. Element order does not matter.

| Elements | Reaction |
| --- | --- |
| Cosmos + Anima | Blossom |
| Anima + Incantation | Hexed |
| Incantation + Chaos | Scorch |
| Chaos + Psyche | Nova |
| Psyche + Lakshana | Stain |
| Lakshana + Cosmos | Remora |

### Action parameters

Put parameters after the action, before any repetition count. Use commas inside the brackets. Flags accept `true`, `false` or an expression evaluating to exactly 0 or 1. Optional flags default to false. Each action accepts only the choices supported by that character and move.

| Parameter | Use |
| --- | --- |
| `target=t1` | Select the [aim target](#aim-and-switching) by bare dummy ID. |
| `after=300ms` | Schedule an [exact press](#exact-presses) 300 ms after the previous player input. |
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

Omit `hold` for an ordinary press. An explicit `hold=0` can select a different move. The next press depends on both the hold duration and the move’s [input windows](#input-windows).

| Character | Example and rule |
| --- | --- |
| Baicang | After a dodge, `attack[hold=200ms,moving=true]` selects the vertical route. |
| Chaos | Use `attack[hold=1s]` for a neutral Verdict. Shorter positive holds require a valid combo or continuation window. |
| Chiz | `attack` is a Normal, `attack[hold=0]` is tap Barren and `attack[hold=200ms]` can continue a Normal into held Barren. `skill[hold=10s,stocks=3]` reserves the third stock for Full. |
| Daffodil | Even `attack[hold=0]` selects the held Normal. A Front Dodge can suspend a Normal, while a Back Dodge cancels it. |
| Exe | `attack[hold=50ms]` during a Normal's hold window can trigger Network Penetration. |
| Haniel | `attack[hold=200ms]` selects Cannon. Shorter holds are taps. |
| Hathor | `attack[hold=1.5s,launchable=false,landing=3s,height_bonus%=0.5]` selects the falling route. Use an explicit stamina profile. |
| Iroi | `skill[hold=400ms]` triggers Regression. Outside Dream, `attack[hold=2s]` falls back to Normal 1 if Iroi lacks Moon for Daydream. |
| Mint | `attack[hold=3s]` requires [shared stamina](#shared-stamina). The spin ends early if the next hit would cost more stamina than remains. |
| Nanally | Outside aim mode, one `attack[hold=3s]` covers the opener and the Heavy stages reached during the hold. |
| Nitsa | At 100 Scattered Thoughts, use `nitsa skill:4, attack[hold=300ms];` to chain all three Dread Manifest attacks into Checkmate. |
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

The simulator takes the earliest supported transition to the next input, accounting for dodge direction and hold duration. For example, `blackbird attack, attack[hold=200ms];` selects a held continuation. With `technique=rider`, `lacrimosa skill, attack;` queues the Rider slam.

Automatic attacks, Skills and Ultimates preserve pending direct hits and effects of the current animation. They can skip recovery after those events. Independent projectiles, fields and damage over time keep their own clocks. Jump and Dodge can cut off hits. An ordinary tap Skill can continue off field after a [switch](#aim-and-switching) unless the character has a switch restriction.

An `if` or `while` that leads straight to an input can run as soon as a transition opens. Intervening hits can change the choice. A wait, variable declaration, assignment, live write or standalone field read lets the action finish normally. Use `wait(0);` to force that recovery without adding idle time. Unrecognized transitions also use normal recovery.

#### Exact presses

`after` measures [absolute time](#combat-clocks) from the previous player press. When the next input is known immediately, the simulator evaluates its parameters at the previous press. Later stages of a held move keep the same starting point and parameter values.

| Rotation | Result |
| --- | --- |
| `nanally skill, burst;` | Let the Skill deliver its hits and effects before the Ultimate. |
| `nanally skill, burst[after=0ms];` | Attempt the Ultimate at the same timestamp, after events already due. |
| `nanally skill, burst[after=300ms];` | Attempt the Ultimate exactly 300 ms after the Skill press. |
| `nanally skill; delay(300ms); nanally burst;` | Add 300 ms to the automatic transition. |
| `nanally skill; wait(0); nanally burst;` | Wait for ordinary Skill recovery. |

An available Ultimate can interrupt the same character's attack or Skill, including Elyms' second and third Skills. The interruption cancels pending hits and effects tied to that animation. Earlier costs and damage stand. If the next input is still blocked at the requested time, the run fails even with `strict=false`.

Use a nonnegative duration with microsecond precision. An exact press replaces `input_delay` or `swap_delay` for that press. For an off-field character the interval applies to the implicit switch and the following ability uses normal timing. An exact press requires a previous press, cannot fall in the past and cannot share a button with `delay()`.

### When an input fails

The simulator checks each press after switches, delays and events due at that instant. **Strict mode** (default) stops at the first blocked input. The error shows the press time on both clocks if they differ, plus any remaining cooldown, recovery time or resource shortfall. Use a [readiness check](#live-fields) to choose another input or [wait](#delays-and-waits) before trying it.

For **Relaxed mode**, add `strict=false` to `options` or choose **Relaxed** under **Blocked actions** in Studio. The simulator warns about blocked inputs and either waits or skips.

| Block | What happens in Relaxed mode |
| --- | --- |
| Cooldown, recovery, timed switch restriction or stock refill | Wait for the restriction to end, then recheck the input. |
| Insufficient stamina or energy | Wait if recovery or pending events can cover the cost. Otherwise skip the input. |
| Redundant swap, expired permission or unavailable move with no known recovery | Skip the input. Any completed switch stays in effect. |

During a retry, combat events continue and input delays apply only once. Skipped inputs spend nothing. Make sure a loop can still advance time if every input is skipped.

[Exact presses](#exact-presses), unsupported actions, invalid parameters, execution limits and [early rotation endings](#ending-a-run) follow the same rules in both modes. Failed or incomplete runs cannot contribute to a successful comparison.

## Time and waiting

### Combat clocks

**Relative time** pauses during ordinary Ultimate cinematics and Hotori's active Time Stop. **World timers** such as ordinary cooldowns and stamina recovery pause with it. **Absolute time** keeps advancing. A hit can briefly slow a character's animation while `.time` and World timers keep advancing.

| Input or value | Clock | What happens during a pause |
| --- | --- | --- |
| `.time`, `duration` with `stop=time` | Relative | The elapsed value and progress toward the limit freeze. |
| `wait`, `wait_until`, `after`, input delays, character return cooldowns | Absolute | Time continues to elapse. |
| `incoming`, `hurt every`, `dummy` | World | The remaining delay is preserved until the world resumes. |
| `interrupt`, `combat` | Absolute | Events keep their scheduled times. |
| `.duration` with `stop=victory` | Absolute | Reports the independent safety limit, even if `duration` was supplied. |

For example, after a two-second cinematic, `wait_until(10s);` can finish at eight seconds on `.time`. Use `.time` for decisions based on combat progress. Studio uses relative time for DPS by default. Choose Absolute in Results to include pauses.

In Replay, Relative skips pauses but counts all hits. Choose Absolute to watch hits during a pause.

### Delays and waits

| Statement | When to use it |
| --- | --- |
| `delay(20ms);` | Press the next button 20 ms after its automatic transition. The previous action can still be in progress. |
| `wait(0.5);` | Allow ordinary action completion and then idle for half a second. |
| `wait_until(10s);` | Wait until the absolute clock reaches 10 seconds. If it has passed, continue immediately. |
| `wait_for_energy(60);` | Wait for the active character to reach at least 60 energy. Use a whole number from zero through the character's energy capacity. |

`wait_for_energy` counts passive recovery and other energy gains. A cooldown can still block the next action. If the threshold cannot be reached before the time limit, the run is incomplete. See [Wait for energy and switch](#wait-for-energy-and-switch) for a complete example.

**Delaying an input vs. waiting.** Here `delay` shifts the second attack by 20 ms. `wait` lets it finish and then adds 500 ms of idle time.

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

### Ending a run

Defeating all targets ends the run in either mode. If any survive, the stop mode determines when the run finishes.

- **`stop=time`** (default) stops at the relative `duration`, even mid-action or mid-wait. Running out of inputs earlier fails the run. To let delayed effects play out until the limit, end with `while .time < .duration { wait(.duration - .time); }`. The loop accounts for pauses during an absolute wait.
- **`stop=victory`** finishes successfully when the rotation ends, even if you supplied `duration`. Effects can resolve through the final action's recovery. Add `wait(2s);` to include two more seconds of delayed hits.

Both modes have an absolute safety limit of 3,600 seconds by default. Pauses count toward it. A run cut short by this limit is incomplete.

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
| `.name.energy`, `.name.energymax` | Current balance and capacity. These track Shinku's Defiant Spirit and Hotori's Timepiece. |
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
| Elyms | `connection`, `optical_illusion`, `consumed_stacks`, `on_the_line` | `aiming`, `power_e1`, `power_e2` | — |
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

Use `let` for a number you can reassign and `const` for a fixed value. Both evaluate the expression once. For example, `let start = .time;` saves the current timestamp. A top-level `const` before the rotation belongs to setup and cannot read live fields.

Each block has its own scope. Assignment updates the nearest binding. Redeclaring a name in the same scope or assigning to a constant fails.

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

wait_for_energy(.hotori.energymax);
hotori burst;
while .hotori.time_stop.active {
    hotori attack;
}
mint swap, skill, attack:3;
```

## Damage formula

The simulator calculates direct damage `D` separately for each hit on each target.

```math
D = B × M × C × F × R × S × Z × X
```

### Damage factors

Use fractions for percentages. `Σ` means the sum of applicable values. Unused multipliers equal 1.

| Symbol | Value |
| --- | --- |
| `B` · Base damage | `Σ(stat × coefficient) + flat damage`, unless the move supplies its own base. |
| `ATK` | `(character base ATK + weapon base ATK) × (1 + Σatk%) + Σflat ATK`. |
| `M` · Damage bonus | `1 + general + matching type + matching packet category + Summon + other bonuses − damage reductions`. Only eligible bonuses apply. For example, 20% general, 30% elemental, 40% Skill and 15% Summon give `2.05×` for a Skill Summon packet. |
| `C` · CRIT | `1` or `1 + CD`, where `CD` is the CRIT DMG bonus. See [CRIT balance](#crit-balance) for the average multiplier. |
| `F` · Defense | `A / (A + effective DEF)` where `A = 600 + 6 × attacker level`. |
| `effective DEF` | `max(0, def − base_def × ΣDEF reduction) × (1 − min(1, ΣDEF ignore))`. |
| `R` · Resistance | `r = matching RES − RES reduction − RES ignore − authored penetration`. Use `max(0, 1 − r)` for `r ≥ 0` and `1 − r / (1 − r)` for `r < 0`. |
| `S` · Stain | `Stain base × E` for affected Psyche and Lakshana hits. The default base is `1.2`. Stain and Hexed use `E = 1 + 0.2 × CI / (CI + 180)` with the damage dealer's live Cycle Intensity (`CI`). |
| `Z` · Final damage | `1 + ΣFinal Damage bonuses`. |
| `X` · Special effects | Product of independent multipliers specific to the hit. |

**Mental damage** uses `F = 1` and Mental RES. **True damage** uses `D = B × X`.

**[Esper Cycle](#esper-cycle) and [Break](#break)** use separate formulas. `L` is the damage source's level, `Q = 1 + CI / 600` and `BI` is Break Intensity.

| Source | Damage before rounding |
| --- | --- |
| Blossom | `Blossom base(L) × Q × F × R`. Copied hits use their own base. |
| Scorch tick | `Scorch base(L) × Q × stacks × C × F × R × Z` with 50% CRIT Rate and zero DEF ignore. |
| Nova | `Nova base(L) × Q × R` using Mental RES |
| Hexed follow-up | `HP lost to the triggering hit × (Hexed base × E − 1) × (1 + follow-up bonus)`. The default base is `1.2`. |
| Break, per contributor | `Break base(L) × (1 + BI / 300 + Break bonus) × (original max_break_gauge / 3) × F × R × X` |

**Total damage** = `Σ round(hit damage)` across all targets, including overkill. Round each hit to the nearest integer, with ties rounded up.

**DPS** = `total damage / elapsed seconds` on the selected [combat clock](#combat-clocks).

### CRIT balance

For a given **Crit Value** (`CV = 2 × CRIT Rate + CRIT DMG` in percentage points), aim for **1:2 CRIT Rate to CRIT DMG** up to 100% CRIT Rate. Compare totals including buffs active during your strongest hits. Enter only the extra stats in `add stats`.

For hits that use the character's CRIT Rate, the average multiplier is `1 + min(CR, 1) × CD`. Use fractions for CRIT Rate (`CR`) and CRIT DMG bonus (`CD`).

| CRIT Rate | CRIT DMG | CV | Average damage multiplier |
| --- | --- | --- | --- |
| 25% | 250% | 300 | `1 + 0.25 × 2.50 = 1.625×` |
| 75% | 150% | 300 | `1 + 0.75 × 1.50 = 2.125×` |

For a hit worth 1,000 damage before the CRIT multiplier, the two builds average **1,625** and **2,125** damage. At the same 300 CV, the balanced build deals **30.77% more damage** on these hits. The gain in team DPS depends on their share of total damage.

## Grammar

This EBNF describes statement structure. The tables above specify valid fields and combinations. Quoted tokens are literal, brackets indicate optional parts and braces indicate repetition.

```ebnf
script       = options { declaration | constant | technique } { statement } ;
options      = "options" pair { pair } ";" ;
declaration  = character | weapon | cartridge | stats | party_stats | target | active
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
party_stats  = "party" "add" "stats" pair { pair } ";" ;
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
