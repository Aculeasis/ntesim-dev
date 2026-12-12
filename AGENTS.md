# ntesim agent guide

Human instructions take precedence. Keep source and documentation in English. Read `.local/AGENTS.md` when present. Keep it a short optional supplement. Use ignored `.local/` files or environment variables for private settings and grants. Keep tracked paths portable. See [local configuration](docs/DEVELOPMENT.md#local-configuration).

## Workflow

Use the [direct workflow](docs/DEVELOPMENT.md#direct-workflow) for requested audits, documentation maintenance, behavior-preserving refactors and local fixes. Correct confirmed inaccuracies in the owning spec or reference. Track any material change separately and continue unrelated maintenance.

Use the [OpenSpec workflow](docs/DEVELOPMENT.md#openspec-workflow) for selected tracked work, new capabilities, simulation mechanics and material changes to behavior, contracts, architecture or tooling. Run generated skill commands via `python tools/openspec.py` with the same arguments. Use `python tools/openspec.py view` for progress. Resume the selected change after interruptions. Ask only about material ambiguity or an actual permission boundary.

[Accepted requirements](openspec/README.md) live in `openspec/specs/`. Keep the selected proposal, design, deltas and verifiable tasks current under `openspec/changes/<name>/`. Use `skip_specs: true` for tracked work without behavior changes. Keep progress in tasks.md alone.

## Product boundaries

Follow the [Rust and content examples](docs/ARCHITECTURE.md#content-ownership) and [Studio boundaries](docs/WEB_ARCHITECTURE.md). Rust owns domain logic for CLI and WASM. Core stays independent of content. TypeScript owns presentation and integration. Update contracts, consumers and tests together without obsolete-input shims.

Keep one shareable script for builds, targets, options and actions. Use anonymous stationary dummies, all eligible targets in range, with owner-specific recipients and caps. Exclude enemy catalogs, AI and geometry. Console stats come from `add stats`. Only declared set effects apply automatically.

Use consumed typed Rust constants and exact units. Keep JSON for transport/export. Keep raw inputs and generated receipts in `cache/`. Never run game code or untrusted acquisition scripts. Record evidence, assumptions, uncertainty and independent calculations in the [owning mechanics card](docs/mechanics/README.md). For new or revised kits, source each follow-up gate by outgoing action, next input and owner state. Record uncertainty and fallback with the [timing model](docs/mechanics/shared/action-timing.md#follow-up-inputs).

Preserve real combat time, deterministic causality and RNG, continuing state and explicit admission. Execute supported rules directly and report unsupported reached dependencies. Unsupported damage and incomplete runs cannot yield successful comparisons.

## Checks and delivery

Preserve unrelated edits. Use bounded excerpts and `git grep` on tracked paths. Never search the full workspace. Keep scratch in `cache/` and builds in `target/`. Run one validator at a time through `tools/cargo.py`, `tools/web.mjs`, `tools/openspec.py` or `python tools/check.py -- COMMAND ARGS`. Local tools and children share at most four logical CPUs via `tools/cpu_limit.py`. Preserve smaller caller limits. Only the Pages deployment build opts into runner CPUs with both `GITHUB_ACTIONS=true` and `NTESIM_BUILD_CPUS=all`.

Inspect coverage and extend existing Rust mechanics tests. Integration checks need a distinct transport, package, replay or UI risk. Avoid copied kit suites, test or line quotas and new `tools/verify_*.py` scripts. [Choose focused checks](docs/DEVELOPMENT.md#choosing-checks), reuse valid receipts and rerun affected checks after fixes. Review the stable diff and run `python tools/checkpoint.py run` before any requested commit.

Archive completed changes after checks. Remove obsolete documentation and repair inbound links. Report behavior, checks and material limits. Publication or deployment requires explicit authorization.

When merging a completed branch into `main`, if the branch has only a single commit with a proper message, fast-forward merge it (`--ff-only`). If the branch has multiple commits, use squash merge and create one descriptive commit unless the user explicitly requests another strategy.

For explicitly requested subagents, use the latest available Luna model with `reasoning_effort="xhigh"`.
