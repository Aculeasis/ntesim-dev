# Design

## Context

The Rust compiler evaluates all target expressions before building the same resolved request for native and WASM execution.

## Goals / Non-Goals

Keep declarations order independent. Preserve the request schema, Worker transport, replay and Discord rules. Studio only needs updated snippets.

## Decisions

Resolve defaults in the compiler because a resolved request cannot distinguish an omitted flag from an explicit false. Require an authored level for derived DEF before applying the fallback level. Share exact level arithmetic with the combat formula to avoid divergent constants while keeping attacker and target levels separate. The standard follows dummy DEF values of 900, 960, 1020 and 1080 at levels 50, 60, 70 and 80. Copy the exact initial gauge before existing profile validation to retain fractional values and capacity checks.

## Risks / Trade-offs

Boss scripts that rely on control can change DPS. Document the explicit false override. The standard is a dummy assumption and authors can supply custom DEF at any level.
