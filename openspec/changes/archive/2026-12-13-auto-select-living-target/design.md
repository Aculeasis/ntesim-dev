## Context

The live Rust runner resolves repeated commands, implicit switches and delayed inputs separately. The replay format already binds a target by command index and uses zero for absent entries.

## Goals / Non-Goals

Resolve omitted aim from settled state in the shared CLI and WASM runner. Keep explicit identifiers, the fixed first-dummy HP query, incoming observations and native owner recipient policies intact. Worker and UI formats stay unchanged.

## Decisions

Choose the first living index before resolving each descriptor. A compile-time choice cannot observe deaths during a delay. Use the same state lookup for Support readiness. Record nonzero selections in the existing aim map so callbacks and replay see the original target even after later deaths.

Retain the schedule of locked single-target contacts. The delivery guard discards hits against defeated recipients before damage or resources. Choosing a replacement at delivery would redirect already committed hits.

## Risks / Trade-offs

A stale selection can disagree with Support eligibility or a repeated action. Exercise both in Rust and compare native replay. Independent trial execution already takes over when grouped damage can change target survival.
