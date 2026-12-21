# ntesim — Neverness to Everness Simulator

ntesim is an open-source combat simulator for **Neverness to Everness (NTE)**. You can compare team DPS across builds and rotations and replay individual trials to see when each hit lands.

**[Open the simulator in your browser](https://aculeasis.github.io/ntesim-dev/)**

The browser app (Studio) and the native CLI use the same Rust engine. Studio runs simulations locally via WebAssembly in a Web Worker. Neither requires the game client.

## What you can simulate

One shareable `.nte` script defines the team, equipment, targets, simulation settings and rotation. Studio includes complete team scripts such as [Nanally Blossom](presets/studio/nanally-blossom.nte). The [Team list notes](presets/studio/teams.md) explain the builds, rotations and assumptions behind each preset.

- **Rotations** can follow a fixed sequence or adapt as energy builds up and skills become available. Resources and cooldowns carry over between rounds. By default, a blocked action stops the trial. [Relaxed mode](docs/NTE_DSL.md#when-an-input-fails) can wait or skip the action and record a warning.
- **Studio** compares runs with matching conditions and random seeds. It shows how much each character and ability contributed to the change in DPS. You can share editable scripts by link or export reports for later review.
- **The CLI** runs individual trials, [compares batches across seeds](docs/RUNBOOK.md#batches-and-comparisons) and [ranks candidate scripts](docs/RUNBOOK.md#search-and-checkpoints). It can also turn a conditional rotation into a [compact action sequence](docs/RUNBOOK.md#concrete-rotation-scripts) for a specific seed.

Targets are stationary training dummies with scripted stats and encounter conditions. The simulator assumes all eligible targets are in range. The [mechanics references](docs/mechanics/README.md) cover the evidence, assumptions and limits of each model.

**Script reference** · [English](docs/NTE_DSL.md) · [Русский](docs/ru.NTE_DSL.md) · [日本語](docs/ja.NTE_DSL.md) · [简体中文](docs/zh-CN.NTE_DSL.md)

## Getting started

To build from source, run commands from the repository root with Python 3.11+ and rustup on PATH. On Linux and WSL, install a C linker and libc development files (`build-essential` on Ubuntu). The Rust version is pinned in [rust-toolchain.toml](rust-toolchain.toml). Local Studio development also requires Node.js 24 and npm.

### Native CLI

```sh
python tools/cargo.py run -p ntesim-cli --locked -- run-script presets/native/live-control.nte
```

This builds the CLI, runs one trial with the script's seed and writes a JSON report to stdout. Use `validate-script` in place of `run-script` to check a script before running it.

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

## Development

- [Development guide](docs/DEVELOPMENT.md) · [Commands and checks](docs/RUNBOOK.md) · [Agent instructions](AGENTS.md)
- [Requirements](openspec/README.md) · [Rust architecture](docs/ARCHITECTURE.md) · [Studio architecture](docs/WEB_ARCHITECTURE.md) · [Design decisions](docs/decisions/README.md)
- [Performance](docs/THROUGHPUT.md) · [Native ZIP](docs/NATIVE_DISTRIBUTION.md) · [Studio ZIP and Pages](docs/BROWSER_DISTRIBUTION.md)

## License

Original simulator code is licensed under the [MIT License](LICENSE). Third-party attributions and dependency notices are listed in [NOTICE](NOTICE).

*Neverness to Everness* game assets, character designs, and mechanics data remain the property of their respective copyright holders.
