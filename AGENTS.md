# ntesim agent guide

ntesim simulates combat in Neverness to Everness so players can reproduce and compare team DPS from shared scripts.

Follow human instructions first. Ask only about material ambiguity or required permissions. Write source and docs in English. Read `.local/AGENTS.md` if present. Keep private settings and grants [local](docs/DEVELOPMENT.md#local-configuration).

## Project map

```text
crates/
  contracts/       Shared types and wire formats
  core/            Combat clock, event queue and common combat rules
  data/            Typed tables and stat projection
  content/         Builds, DSL execution, characters and equipment
  research/        Trials, comparisons, search and profiling
  cli/             Native commands
  wasm/            Browser bindings
web/src/           Studio UI, Worker and WASM integration
web/tests/         Studio and browser integration tests
presets/           Studio, native and research presets
examples/          Sample scripts, requests and baselines
docs/              Architecture, development and user guides
docs/mechanics/    Sources, assumptions and independent calculations
openspec/specs/    Accepted requirements and scenarios
openspec/changes/  Active changes and their archive
.agents/skills/    Project workflows and specialist guidance
tools/             Build, validation and development commands
tests/             Repository and tooling tests
cache/             Local inputs, scratch files and receipts
target/            Build artifacts
```

## Workflow

- Author [Studio UI](docs/WEB_ARCHITECTURE.md#studio-localization) and DSL help in English. Only refresh translations and run localization checks on request via [update-localization](.agents/skills/update-localization/SKILL.md).
- Use [Direct](docs/DEVELOPMENT.md#direct-workflow) for maintenance and fixes within an established contract. Track material findings separately and continue independent cleanup.
- Use [lightweight OpenSpec](docs/DEVELOPMENT.md#lightweight-openspec) for a settled local change to an existing requirement outside any active change. Check pending deltas first. Update the spec and scenarios in place, verify test coverage and validate strictly. Skip planning and archive.
- Use [full OpenSpec](docs/DEVELOPMENT.md#openspec-workflow) for selected changes, new capabilities or mechanics, unresolved modeling choices, shared contracts across subsystems and material changes to behavior, architecture or tooling. Refine the selected change in place. Use `python tools/openspec.py view` for progress and `tasks.md` as the only checklist. Archive after checks.
- When adding or completing a playable character's full combat kit, use [ntesim-character-kit](.agents/skills/ntesim-character-kit/SKILL.md) alongside the requested OpenSpec stage.

## Documentation

Read only relevant sections. Change a document when a claim becomes wrong or a new decision, contract, assumption or [source](openspec/specs/product-scope/reference.md#rolling-data-policy) needs recording. A code fix can leave docs untouched. Keep each fact with [one owner](openspec/README.md) and link to it. Skip implementation summaries, test inventories, catalog counts and generated results. Leave archived changes, decision history and review receipts alone unless investigating or correcting history.

Keep [mechanics cards](docs/mechanics/README.md#responsibility-and-authority) focused on rotation rules, evidence and assumptions. Link to Rust for full stat tables, coefficient curves and timing profiles.

## Product boundaries

[Rust](docs/ARCHITECTURE.md#content-ownership) owns CLI and WASM behavior. Keep core independent of content. [TypeScript](docs/WEB_ARCHITECTURE.md) owns presentation and integration. Update contracts, consumers and tests together without compatibility shims.

One shareable `.nte` script defines builds, options, actions and anonymous stationary dummies. All eligible targets are in range, subject to owner rules and caps. Exclude enemy catalogs, AI and geometry. Author console stats via `add stats`. Only declared set effects apply automatically.

Store mechanics data in typed Rust constants used by the simulator. Keep units exact. Reserve JSON for transport and export. Never run game code or untrusted acquisition scripts. For new or revised kits, establish each [follow-up gate](docs/mechanics/shared/action-timing.md#follow-up-inputs) by outgoing action, next input and owner state. Document uncertain fallbacks.

Preserve real combat time and causality. Keep event order and RNG deterministic. Carry state across actions and check input admission explicitly. Execute supported rules and report unsupported dependencies when execution reaches them. Exclude unsupported damage and incomplete runs from successful comparisons.

## Checks and delivery

- Preserve unrelated edits. Use bounded excerpts and `git grep` on tracked paths. Never search the full workspace. Keep raw inputs, scratch and receipts in `cache/` and builds in `target/`.
- [Choose focused checks](docs/DEVELOPMENT.md#choosing-checks). Run one validator at a time via `tools/cargo.py`, `tools/web.mjs`, `tools/openspec.py` or `python tools/check.py -- COMMAND ARGS`. Share at most four logical CPUs across children via `tools/cpu_limit.py`. Preserve smaller limits. Only [Pages deployment](docs/BROWSER_DISTRIBUTION.md#github-pages-deployment) and the [WASM regression skill](.agents/skills/ntesim-wasm-regression/SKILL.md) measurement phase may use all available CPUs.
- Inspect coverage first. Extend Rust mechanics tests. Add integration checks for distinct transport, package, replay or UI risks. Avoid copied suites, quotas and new `tools/verify_*.py` scripts.
- Delete obsolete docs and fix inbound links. Reuse valid receipts and rerun affected checks after fixes. Review the stable diff and run `python tools/checkpoint.py run` before committing. Report behavior, checks and limits. Publication and deployment require explicit authorization.
- For [full character kits](.agents/skills/ntesim-character-kit/SKILL.md#independent-review), choose subagent models by task. Otherwise use the latest available Luna model with `reasoning_effort="xhigh"` for explicitly requested subagents.
