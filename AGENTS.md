# ntesim agent guide

Follow human instructions first. Ask only about material ambiguity or required permissions. Write source and docs in English. Read `.local/AGENTS.md` if present. Keep private settings and grants [local](docs/DEVELOPMENT.md#local-configuration).

## Workflow

- Author [Studio UI](docs/WEB_ARCHITECTURE.md#studio-localization) and DSL help in English. Only refresh translations and run localization checks on request via [update-localization](.agents/skills/update-localization/SKILL.md).
- Use [Direct](docs/DEVELOPMENT.md#direct-workflow) for maintenance and local fixes, including corrections to known mechanics within an established contract. Track material findings separately and continue independent cleanup.
- Use [OpenSpec](docs/DEVELOPMENT.md#openspec-workflow) for selected changes, new capabilities or mechanics, unresolved modeling choices and material changes to behavior, contracts, architecture or tooling. Resume the selected change. Run skill commands via `python tools/openspec.py` with the same arguments. Use `view` for progress and `tasks.md` as the only checklist. Archive after checks.

## Documentation

Read only relevant sections. Change a document when a claim becomes wrong or a new decision, contract, assumption or source needs recording. A code fix can leave docs untouched. Keep each fact with [one owner](openspec/README.md) and link to it. Skip implementation summaries, test inventories, catalog counts and generated results. Leave archived changes, decision history and review receipts alone unless investigating or correcting history.

## Product boundaries

[Rust](docs/ARCHITECTURE.md#content-ownership) owns CLI and WASM behavior. Keep core independent of content. [TypeScript](docs/WEB_ARCHITECTURE.md) owns presentation and integration. Update contracts, consumers and tests together without compatibility shims.

One shareable script defines builds, options, actions and anonymous stationary dummies. All eligible targets are in range, subject to owner rules and caps. Exclude enemy catalogs, AI and geometry. Author console stats via `add stats`. Only declared set effects apply automatically.

Use consumed typed Rust constants and exact units. Reserve JSON for transport and export. Never run game code or untrusted acquisition scripts. Record evidence, assumptions, uncertainty and independent calculations in the [mechanics card](docs/mechanics/README.md). For new or revised kits, source each [follow-up gate](docs/mechanics/shared/action-timing.md#follow-up-inputs) by outgoing action, next input and owner state. Document uncertain fallbacks.

Preserve real combat time, deterministic causality and RNG, continuing state and explicit admission. Execute supported rules and report reached unsupported dependencies. Exclude unsupported damage and incomplete runs from successful comparisons.

## Checks and delivery

- Preserve unrelated edits. Use bounded excerpts and `git grep` on tracked paths. Never search the full workspace. Keep raw inputs, scratch and receipts in `cache/` and builds in `target/`.
- [Choose focused checks](docs/DEVELOPMENT.md#choosing-checks). Run one validator at a time via `tools/cargo.py`, `tools/web.mjs`, `tools/openspec.py` or `python tools/check.py -- COMMAND ARGS`. Share at most four logical CPUs across children via `tools/cpu_limit.py`. Preserve smaller limits. Only [Pages deployment](docs/BROWSER_DISTRIBUTION.md#github-pages-deployment) may use runner CPUs.
- Inspect coverage first. Extend Rust mechanics tests. Add integration checks for distinct transport, package, replay or UI risks. Avoid copied suites, quotas and new `tools/verify_*.py` scripts.
- Delete obsolete docs and fix inbound links. Reuse valid receipts and rerun affected checks after fixes. Review the stable diff and run `python tools/checkpoint.py run` before committing. Report behavior, checks and limits. Publication and deployment require explicit authorization.
- For explicitly requested subagents use the latest available Luna model with `reasoning_effort="xhigh"`.
