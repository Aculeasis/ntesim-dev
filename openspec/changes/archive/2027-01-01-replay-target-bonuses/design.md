## Context

The [proposal](proposal.md) covers bonuses that can be inspected before choosing an attack. See the [combat](specs/combat-execution/spec.md) and [Studio](specs/studio-application/spec.md) scenarios.

## Goals / Non-Goals

Reuse sparse actor observations and the existing Active effects layout. Leave attack-specific factors in the hit inspector and keep the preview comparison controls out of Studio.

## Decisions

- Add a typed target condition to read-only effect observations. Rust supplies exact modifiers, their channel and deadlines using the character and weapon rules. This preserves idle intervals and avoids rerunning hits or interpreting game mechanics in TypeScript.
- Use the existing native and WASM sample report carried by the Worker. Validate the new condition before folding. Preserve managed instance links for a conditional line under the weapon's general benefit.
- Keep the comparison index in the sample's state panel independently of actor pinning. Filter conditional observations before computing stat contributions. Render their timers on the recorded clocks.

## Risks / Trade-offs

- Multiple targets increase detailed report size. Emit only applicable observations and reuse existing unchanged rows. Compact trials remain untouched.
- A state after a hit can differ from its damage inputs. Preserve event order, isolate the two displays and test both at the same timestamp.
