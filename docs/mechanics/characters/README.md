# Character mechanics

Use the character name for the combat reference and the timing links for input windows, cancel rules or delivery times. Character cards link to the typed rows for exact packet values; see [native damage coefficients](../shared/native-damage-values.md) for how to look up a talent coordinate. The element comes from the [character registry](../../../crates/data/src/constants/character/definitions.rs). Individual packets can use a different element, as in Linko's Synced Strikes.

[Character progression](../shared/character-progression.md) covers base stats, talent purchases and how selected awakenings affect the build. Chaos uses `GA_Chaos071_*` and Baicang uses `GA_Cang_*`.

## Released owners

| Character | ID | Element | Mechanics | Inputs |
| --- | --- | --- | --- | --- |
| [Adler](adler/action-damage.md) | 1033 | Incantation | [Blessing shields and Scorch](adler/action-damage.md#effects-and-passives-specification) | [Timing](adler/action-damage.md#timing) |
| [Akane Rin](akane/action-damage.md) | 1057 | Lakshana | [Rhythm Wave and the two stages of Sonic Boom](akane/action-damage.md#5-mechanics-state-machine-and-confirmed-behavioral-choices) | [Timing](akane/action-damage.md#4-montage-timing-projectile-delivery-hitpause-and-cancelswitch-gates) |
| [Aurelia](aurelia/action-damage.md) | 1070 | Psyche | [Legato, Cadenza Aria and Dissonance](aurelia/action-damage.md#passives-and-progression) | [Timing](aurelia/action-damage.md#public-timing) |
| [Baicang](baicang/action-damage.md) | 1023 | Incantation | [Power Words and domain](baicang/action-damage.md#power-words-and-domain) | [Timing](baicang/action-damage.md#actions-and-timing) |
| [Blackbird](blackbird/action-damage.md) | 1042 | Psyche | [Transformation, Malice and B2 reactions](blackbird/action-damage.md#alternate-actions-and-forms) | [Timing](blackbird/action-damage.md#native-source-input-windows) |
| [Chaos](chaos/action-damage.md) | 1071 | Lakshana | [Crime, Dread Echo and Final Verdict](chaos/action-damage.md#crime-dread-echo-and-final-verdict) | [Timing](chaos/action-damage.md#action-timings) |
| [Chiz](chiz/action-damage.md) | 1073 | Cosmos | [Grain, loans and the market](chiz/grain-and-market-source-findings.md) | [Timing](chiz/action-damage.md#actions-and-timing) |
| [Daffodil](daffodil/action-damage.md) | 1054 | Chaos | [Phantom Step, Insight and Break](daffodil/effects.md) | [Timing](daffodil/action-damage.md#action-timing) |
| [Edgar](edgar/action-damage.md) | 1021 | Cosmos | [Keys and Wake healing](edgar/action-damage.md#healing-passives-and-upgrades) | [Timing](edgar/action-damage.md#action-timing) |
| [Elyms](elyms/action-damage.md) | 1090 | Cosmos | [Crosstalk and Connection Strength](elyms/action-damage.md#5-core-state-machine-buffs-passives-and-awakenings) | [Timing](elyms/action-damage.md#4-montage-timing-timer-pauses-htgacomponent_abilitygamepaused-hitpause-and-ranges) |
| [Exe](exe/action-damage.md) | 1074 | Chaos | [Frames, Echoes and Rating](exe/action-damage.md#selected-combat-model) | [Timing](exe/action-damage.md#montage-and-trigger-actor-evidence) |
| [Fadia](fadia/action-damage.md) | 1039 | Psyche | [Lilith and damage sharing](fadia/action-damage.md#destructive-threshold-and-lilith) | [Timing](fadia/action-damage.md#action-timing) |
| [Haniel](haniel/action-damage.md) | 1020 | Psyche | [Hootie and Paranormal Ace](haniel/action-damage.md#hootie-and-paranormal-ace) | [Timing](haniel/action-damage.md#action-timing-and-targeting) |
| [Hathor](hathor/action-damage.md) | 1025 | Lakshana | [Gaze, Power and Cyclone](hathor/action-damage.md#combat-effects) | [Timing](hathor/action-damage.md#action-timing) |
| [Hotori](hotori/action-damage.md) | 1052 | Cosmos | [Present Replay and Time Stop](hotori/time-stop-resource-and-cooldown.md) | [Timing](hotori/action-damage.md#action-timing-and-targeting) |
| [Iroi](iroi/action-damage.md) | 1075 | Anima | [Summons, healing and assists](iroi/action-damage.md#combat-state-and-effects) | [Timing](iroi/action-damage.md#action-timing) |
| [Jiuyuan](jiuyuan/action-damage.md) | 1055 | Anima | [Rose Pact and follow-up damage](jiuyuan/action-damage.md#rose-pact) | [Timing](jiuyuan/action-damage.md#relative-combat-timer-binding) |
| [Lacrimosa](lacrimosa/action-damage.md) | 1004 | Chaos | [Devilish Gift and Nightmare](lacrimosa/action-damage.md#devilish-gift) | [Timing](lacrimosa/action-damage.md#actions) |
| [Linko](linko/action-damage.md) | 1072 | Anima | [Synced Strikes and Oversync](linko/action-damage.md#resources-and-progression) | [Timing](linko/action-damage.md#inputs-and-timing) |
| [Mint](mint/action-damage.md) | 1019 | Anima | [Wind, stamina and held attacks](mint/action-damage.md#damage-energy-and-break) | [Timing](mint/action-damage.md#action-timing) |
| [Nanally](nanally/action-damage.md) | 1010 | Anima | [Underboss and follow-up hits](nanally/action-damage.md#skill-and-underboss) | [Timing](nanally/action-damage.md#timing-and-limits) |
| [Nitsa](nitsa/action-damage.md) | 1078 | Psyche | [Hyperempathy and Condensed Emotion](nitsa/action-damage.md#build-and-spend) | [Timing](nitsa/action-damage.md#timing) |
| [Sakiri](sakiri/action-damage.md) | 1003 | Incantation | [Impish Trick and automatic Support](sakiri/action-damage.md#ultimate-control-and-impish-trick-executable-model) | [Timing](sakiri/action-damage.md#action-timing) |
| [Shinku](shinku/action-damage.md) | 1076 | Cosmos | [Rage and Surging Crimson](shinku/action-damage.md#combat-state-and-effects) | [Timing](shinku/action-damage.md#action-timing) |
| [Skia](skia/action-damage.md) | 1008 | Lakshana | [Fang Thrust, Tailed and Gnaw](skia/action-damage.md#actions-and-clocks) | [Timing](skia/action-damage.md#actions-and-clocks) |
| [Zankou](zankou/action-damage.md) | 1036 | Incantation | [Vile Ash and Delusion](zankou/action-damage.md#managed-hunt-delusion-and-self-ci) | [Timing](zankou/action-damage.md#current-action-timing-contract) |
| [Zero](zero/action-damage.md) | 1046 | Cosmos | [Extra hits and automatic Support](zero/action-damage.md#energy-esper-cycle-and-break) | [Timing](zero/action-damage.md#action-delivery) |
