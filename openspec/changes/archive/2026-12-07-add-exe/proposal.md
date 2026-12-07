# Proposal

## Why

Global 1.5 released Exe, an on-field Chaos damage dealer whose rotation depends on converting Frames into Digital Echoes and using their hits to bring back his Redirect Skill. The simulator already has his signature Arc, Dotted Horizon, and his portrait. Adding Exe makes his solo and team rotations available for reproducible simulation. [Global release notice](https://nte.perfectworld.com/en/article/news/gamenews/20261201/265321.html) · [Exe team guide](https://www.icy-veins.com/neverness-to-everness/exe-teams)

## What Changes

- Register Exe (`character:1074`, `exe`, `Exe`), his Chaos element and Plasma Arc compatibility, progression, talent and awakening selection, action metadata, and the existing portrait in the shared catalog. A script can equip Dotted Horizon and run the same rotation in native CLI and Studio.
- Model all five Brute-Force Hacking stages, Vertical Breach, the held Network Penetration branch, Zero-Latency Response, Data Exfiltration, Mesh Collision, and Remote Control. Include linked hit trains, resource and cooldown admission, field-entry behavior, cinematic release, and the Shader Compile execute and duration extension on authored dummies.
- Model Quantization Algorithm, Frames, Rating, Digital Echo creation and lifetime, and the Summon DMG classification of Exe's own combat damage. Include both passives, Extra Score and Burst Overclock, with Nova, Echo hit and allied summon interactions.
- Cover all six independently selectable awakenings and the separate resonance bonuses at three and six selected awakenings.
- Bind follow-up input and animation cancel windows to the outgoing action, next input and Exe's current state. Preserve the time taken and hits already delivered when a legal input cuts an animation tail, and account for pending damage, independently deployed Echoes, recovery, switch locks and cinematic release.
- Verify a continuing Nova team rotation with a Psyche partner and allied summon damage, plus an A0 path that builds Rating without Nova. Use authored dummy scenarios for HP, Boss status, target count and incoming actions. Record the source evidence, model decisions and unresolved timings in Exe's mechanics reference.

## Capabilities

### New Capabilities

- `characters/exe` covers Exe's combat actions, timing, resources, summons, passives, awakenings and resonance milestones.

### Modified Capabilities

- `runtime-content` includes Exe and his existing Arc in the shared catalog, exposes the current 26-character roster and 14,950 four-member combinations, and retains the existing Akane Rin and Elyms requirements against that roster.

## Impact

- Rust data and content own progression, equipment compatibility, input admission, packet projection, state and damage. Shared report contracts, native CLI, WASM and Worker consumers carry Exe's catalog, state and combat receipts through their normal interfaces.
- Studio uses its existing portrait asset and generated catalog and localization bundles. Research enumeration and roster-dependent fixtures follow the expanded registry.
- Exe's mechanics reference and the existing runtime, script and equipment references record the combat model and its evidence. Fast Track screen travel, Signal Jam out of combat and city life skills fall outside the combat scope.
