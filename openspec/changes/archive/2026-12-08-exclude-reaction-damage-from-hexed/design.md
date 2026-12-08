# Design

## Context

The shared Hexed damage handler receives both ordinary hits and reaction hits. Reaction packets already carry the semantic tag `State.Damage.Reaction` independently of their damage element.

## Decisions

Use the incoming packet's reaction-damage tag at the shared Hexed eligibility check. The active client configuration binds `Con_Reaction2_new` to the Hexed damage copy and that predicate rejects this tag before checking the execution damage type. A Blossom-specific guard would duplicate part of that rule and leave other tagged reaction packets eligible.

The existing Blossom test distinguishes Cosmos and Anima resistance with both owners. Update it to inspect every pistil for a follow-up child. The existing ordinary-hit and Support tests cover the positive path and parent attribution. The CLI and WASM share the Rust handler, and the Worker and UI consume the resulting hit receipts through the existing contract.

## Evidence limits

The client evidence comes from Global PC 1.4 and establishes the base pistil's tag and the configured filter. Iroi's simulated copies share the base pistil's packet metadata, so that model applies the same eligibility rule. The live Iroi copy route still needs separate evidence.
