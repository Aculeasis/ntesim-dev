# Design

## Context

The dependency graph at crate level is only part of the picture. Within content, `registry/kits.rs` holds implementations for the entire roster. `registry/dispatch.rs` mixes composition, policy and the roster lookup. `characters/state.rs` repeats that lookup for construction. Follow Exe registration in `8e685e0` if available. The same question applies to equipment, data and build services, research, Studio features and automation.

## Goals / Non-Goals

A maintainer changing an existing rule should find its behavior, state and tests at its owner. Adding another ordinary participant should require a local implementation and explicit registration without editing unrelated policies. Keep one Rust engine, typed data, domain-neutral core, explicit causal composition and the existing public API.

## Decisions

Construct a map of responsibilities and edges, including re-exports, string IDs, feature gates, callback registration, shared mutable contexts and cross-language consumers. For each area trace a routine extension and an exception using current callers and recent history. Identify where edits cross an ownership boundary, where an adapter contains policy, and where a service can write unrelated state.

Move character implementations into their actual owner modules, keeping lookup and shared defaults separate. Bind typed initial state to the same executable registration where the mappings agree. Verify every ID, boxed variant and unknown fallback. Keep historical descriptors independent. Route owner-specific selection, held inputs, cooldowns, switching, callbacks, resources and settlement through appropriate capabilities. Preserve explicit opt-in and negative cases. Review every hook family for callers, real overrides and irrelevant privileges. Group related operations where they change together. Keep ordered multi-owner fanout visible at the composition site.

Apply the same ownership test to data interpretation, equipment and build adapters, research versus execution, CLI and WASM, Studio domain versus UI and infrastructure, and shared tooling versus commands. Move decisions with their implementation and consumers. Give observers read access and mutators only the state and services they need. Check the transitive surface of convenience methods. Reject pass-through interfaces, service locators and automatic registration that obscure ordering.

Use `tests/test_architecture.py`, `tools/content_boundary.py` and `web/tests/architecture.test.mjs` for stable boundaries. Exercise nested modules, aliases and re-exports. Keep behavior checks for order. Avoid freezing the new file layout in string assertions.

## Risks / Trade-offs

A delegated callback can change the first failure or fanout order. Check actual rejected and successful paths, including Iroi provisional state, ordinary entry and gear callbacks. Distinct resource clocks and eligibility remain owner decisions. Check static dispatch and hot-path costs at integration.

## Migration Plan

Use `docs/architecture-audit/README.md` and `docs/architecture-audit/scope.md` from the repository root. Start from the current tree. No prerequisite or prior audit receipt is required. The selected `tasks.md` owns progress across contexts. Examples are probes. Discover, implement and verify every applicable family within this change.

Migrate one responsibility and all its participants together. Preserve a small compiling rollback unit. Compare the before and after extension paths, dependency edges and full controls. Document only the service boundaries and concrete extension examples in the owning architecture guides.

**Luna assignment** — Start the latest available Luna with `fork_turns="none"` and `reasoning_effort="xhigh"`. Trace disjoint owner groups, call direction and mutation rights. For each, where would an ordinary change still require editing unrelated code? Include actual exceptions and the current architecture test that would miss a new edge. Return bounded path and symbol evidence, missed consumers and a counterexample. Research only. The primary agent decides, edits and runs checks.
