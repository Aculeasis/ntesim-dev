# ntesim — Neverness to Everness Simulator

ntesim is an open-source combat and team DPS simulator for **Neverness to Everness (NTE)**. The native CLI and browser Studio run the same Rust engine. In Studio, WebAssembly runs locally in a Web Worker.

[Open Studio on GitHub Pages](https://aculeasis.github.io/ntesim-dev/)

## What you can simulate

- Write a shareable `.nte` script that defines a team, equipment, target stats, simulation options, and combat actions. Start with a preset from Studio's [Team list](presets/studio/README.md) or write your own using the [script reference](docs/NTE_DSL.md).
- Run a team in Studio, inspect DPS and damage by source, and replay an individual trial in Sample. You can export reports and share editable scripts by link.
- Run a single authored trial from the CLI, or use the [Runbook](docs/RUNBOOK.md) for seed batches, paired comparisons, and report export and replay.

The engine advances an event-driven combat clock and keeps state across actions. Targets are stationary training dummies with script-authored stats and encounter conditions. DPS estimates apply to the modeled scenario and its assumptions. The [mechanics references](docs/mechanics/README.md) document evidence and limits for individual mechanics.

## Getting started

Run the commands below from the repository root. Native development requires Python 3.11+ and rustup on PATH. On Linux and WSL, install a C linker and libc development files (`build-essential` on Ubuntu). The Rust version is pinned in [rust-toolchain.toml](rust-toolchain.toml). For local Studio development, use Node.js 24 and npm. The simulator runs without an installed game client.

### Native CLI

```sh
python tools/cargo.py run -p ntesim-cli --locked -- run-script presets/native/live-control.nte
```

This example runs one trial with the script's seed and writes a JSON report to stdout. Use `validate-script` in place of `run-script` to check a script before running it.

```sh
python tools/cargo.py build -p ntesim-cli --locked
```

The resulting binary is `target/debug/ntesim.exe` on Windows and `target/debug/ntesim` on Linux and macOS.

### Local Studio

On a fresh checkout, use the project's Rust cache for both rustup and the Cargo wrapper. From the repository root, set `export RUSTUP_HOME="$PWD/cache/rustup"` in Bash or `$env:RUSTUP_HOME = Join-Path (Get-Location) 'cache/rustup'` in PowerShell. If the wrapper already uses a matching system toolchain, keep that rustup home instead.

Run the following in the same shell. The first build downloads the pinned tools and dependencies.

```sh
python tools/cargo.py install wasm-bindgen-cli --version 0.2.128 --locked --root cache/wasm-bindgen --jobs 4
rustup target add wasm32-unknown-unknown
python tools/cargo.py build -p ntesim-wasm --release --target wasm32-unknown-unknown --locked
node tools/web.mjs install
node tools/web.mjs dev
```

Open [http://127.0.0.1:5173](http://127.0.0.1:5173). Build outputs are under `target/` and reusable dependencies and caches are under `cache/`. The [Runbook](docs/RUNBOOK.md#browser-and-wasm) covers WASM rebuilds, browser checks, and production builds.

## Repository layout

| Path | Responsibility |
| --- | --- |
| `crates/contracts` | Shared types and schemas |
| `crates/core` | Combat timeline, damage, stats, and reactions |
| `crates/content` | Character kits, Arcs, and console set effects |
| `crates/data` | Typed constants, equipment legality and stat projection |
| `crates/research` | Batch execution, comparisons, and research workflows |
| `crates/cli` and `crates/wasm` | Native and browser entry points |
| `web/` | React/TypeScript Studio and Worker integration |
| `examples/` and `presets/` | Example inputs and maintained scripts |
| `tools/` | Build and verification wrappers |
| `openspec/` and `docs/` | Requirements, changes, and documentation |

## Development

Use the [documentation map](docs/README.md) to find the relevant [accepted requirements](openspec/README.md), implementation and tests. Follow the [direct workflow](docs/DEVELOPMENT.md#direct-workflow) for maintenance or the [OpenSpec workflow](docs/DEVELOPMENT.md#openspec-workflow) for tracked changes. [Choose a focused check](docs/DEVELOPMENT.md#choosing-checks), then check the complete change before committing.

```sh
python tools/checkpoint.py run
```

- [Product scope and modeling policy](openspec/specs/product-scope/reference.md)
- [Rust architecture](docs/ARCHITECTURE.md) and [web architecture](docs/WEB_ARCHITECTURE.md)

## License

Original simulator code is licensed under the [MIT License](LICENSE). Third-party attributions and dependency notices are listed in [NOTICE](NOTICE).

*Neverness to Everness* game assets, character designs, and mechanics data remain the property of their respective copyright holders.
