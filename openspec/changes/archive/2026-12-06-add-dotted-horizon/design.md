# Design

## Context

The native CLI and Studio use the same Rust equipment projection and combat engine. The [Echoes on Hold design](../2026-11-24-add-echoes-on-hold/design.md) provides a precedent for projecting a new Arc and reacting to delivered damage with explicit packet ownership. [Underboss](../../../../docs/mechanics/characters/nanally/action-damage.md#skill-and-underboss) already has an independent lifetime and source identity.

## Decisions

- Confirm release availability from Hotta's [December 2 patch notes](https://nte.perfectworld.com/en/article/news/gamenews/20261201/265321.html). Use matching global-release client data for the native identity, progression and refinement parameters. Resolve tooltip conflicts using the released English text and effect data, with controlled observations for semantics the data leaves ambiguous. Record the source version and findings in the weapon mechanics reference. Keep raw evidence in `cache/`.
- Bind the verified progression and refinement coordinates as typed Rust data and use the shared weapon adapter. Project permanent CRIT DMG and the verified second effect through their actual stat or damage channels. Studio consumes the generated catalog and executes the Rust passive through WASM and the Worker.
- Use explicit summon packet semantics and owner identity for each confirmed recipient. Existing summon lifetime or follow-up classification alone does not establish Ethereal Bond eligibility. Reuse an existing confirmed summon source, such as Underboss if the evidence supports it. An isolated Rust fixture can exercise Chaos triggers with explicit owner, element, and packet identity independently of Exe's playable kit.
- Evaluate qualification when damage settles. Use the existing causal callback and timed-effect machinery to update stacks and read the active bonus during subsequent damage settlement. Verify the unit of counting, same-time ordering, expiry clock, and source lifetime before choosing how to bind them. Preserve deterministic event order and use exact refinement ratios.

## Risks and trade-offs

- The Global client curves and permanent stat bindings resolve the conflicting numeric listings. The release localization and stack effect text both scope the summon bonus to the wearer. The [mechanics reference](../../../../docs/mechanics/weapons/dotted-horizon/passive.md) records the weaker, competing evidence from the static stack calculator and fixes the simulator's recipient rule to the localized release contract.
- The source does not establish every event-order boundary. Use one stack per positive-HP-loss skill hit on a recipient, apply it after all hit deliveries at that timestamp, and use the shared world-time timer. See the mechanics reference for the model limits and the delta for the observable behavior.
