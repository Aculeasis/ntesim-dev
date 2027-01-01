## Context

The [proposal](proposal.md) extends the same generated catalog and share links to single actors. See the [Studio scenarios](specs/studio-application/spec.md).

## Goals / Non-Goals

Cover the playable roster with continuing solo scripts. Keep alternative scores out of Studio and avoid runtime search.

## Decisions

- Identify solo entries by their single actor. Rank within the mode before searching and retain independent search and scroll positions. Use the existing compact character, gear details and link controls.
- Use the native planner to test pairs of required shapes on the actual board. Optimize matching modules subject to full coverage. Keep the four-piece default.
- Screen builds offline with the simulator, then publish only the chosen scripts via the existing WASM calculation. Worker, link and CLI simulation contracts stay unchanged.

## Risks / Trade-offs

Limited search can miss an optimum. Use shared seeds, compare different rotations and enforce the regular 120-second final profile. Preserve unavailable results and the party-only composition checks.
