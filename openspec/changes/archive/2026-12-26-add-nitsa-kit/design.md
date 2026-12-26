# Design

## Context

The [proposal](proposal.md) extends the executable roster. The [combat scenarios](specs/combat-execution/spec.md) depend on existing live action selection and per-owner Nova timers. The installed client has separate player logic, effect curves and montage events for the same action.

## Goals / Non-Goals

Keep a single build and rotation portable between native execution and Studio. Stay within stationary dummy combat. Exclude traversal, pulls and purely cosmetic effects.

## Decisions

- Verify progression, player logic, effect bindings, sections and trigger records from one installed build before coding. Resolve conflicts in favor of active bindings and original descriptions over stale row comments. Keep the local reader and exports private.
- Use typed Rust tables for growth, packets and progression. Share owner state between readiness and execution so a switch or interrupted chain changes the next input. Keep hit clocks separate from cast, completion and switch events. Pre-expanding the rotation would spend resources on unearned actions.
- Observe allied casts once and deliver their follow-ups with the correct owner's stats and tags. Select the greatest capped Nova contribution at expiry in the shared reaction path. Independent handlers could duplicate settlement and reapplication.
- Have the Worker relay the same WASM catalog and reports used for Studio inspection. Keep labels and display choices in the UI and avoid a second set of combat rules. No script migration is needed.

## Risks / Trade-offs

- Damage rows can be unreferenced or shared across variants. Compare selected packets, levels and timestamps across single and multiple targets.
- Ambiguous cancellations, overlap and cooldown clocks can change a returning rotation. Record evidence and test the first distinguishing event in each case.
- Matching hosts can share the same arithmetic error. Check independent totals before comparing the continuing script in both hosts.
