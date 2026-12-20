# Design

## Context

Shinku already uses World events and invalidates pending grants on exit without A3. The next scheduled tick disappears at the cap, so it cannot identify the original phase.

## Goals / Non-Goals

Preserve idle progress in Rust for both native and WASM runs. Keep existing attack, dodge, defeat and A3 rules, with no changes to transport, Worker or UI.

## Decisions

Remember the World time of the last qualifying cast, initially zero. On entry use elapsed World time to schedule any remaining activation delay or activate immediately and schedule the next strictly future tick. This skips earlier ticks without running a recurring event off field. Reuse the generation guard to discard old events.

## Risks / Trade-offs

Recordings do not establish the phase or whether early grants are intentional. Document this assumption and test entry exactly on a tick, where crediting the current boundary could look like a guaranteed switch grant.
