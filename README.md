<h1 align="center">
  <img src="web/brand.svg" width="56" height="56" alt=""><br>
  ntesim
</h1>

<p align="center">
  <strong>Open-source combat simulator for Neverness to Everness</strong><br>
  Compare team DPS across builds and rotations, then replay the fight hit by hit.
</p>

<p align="center">
  <strong><a href="https://aculeasis.github.io/ntesim-dev/">Launch Studio</a></strong> ·
  <a href="#documentation">Documentation</a> ·
  <a href="#native-cli">CLI</a><br>
  Studio runs locally in your browser. No installation or game client required.
</p>

![Studio results for Nanally, Hotori, Zero and Jiuyuan, showing their builds and team DPS across 1,000 trials](docs/images/studio-results.webp)

## Compare builds and rotations

How much does refining Nanally's [Ready-Ready](docs/mechanics/weapons/tiger-tally/passive.md) from T1 to T5 change team DPS? Run both builds with the same rotation, target and random seeds. **Compare** pairs the trials and breaks down the difference by character and ability.

![Studio compares the two refinements across 1,000 paired trials. Nanally accounts for the entire DPS gain in this run.](docs/images/studio-compare.webp)

## Replay a trial

Pick a seed and step through the fight one event at a time. Select an action on the timeline to check who was on the field and how much energy they had. The combat log shows when each hit landed.

![Replay paused during Nanally's turn, with energy, damage and action timelines for all four characters](docs/images/studio-replay.webp)

## Write adaptive rotations

Script a fixed sequence or let the team react to cooldowns, energy and active effects. In this rotation, Hotori uses normal attacks until her Skill is ready.

```nte
while !.hotori.skill.ready { hotori attack; }
hotori skill;
```

Resources and cooldowns carry over between rounds. By default, a blocked action stops the trial. [Relaxed mode](docs/NTE_DSL.md#when-an-input-fails) can wait or skip the action and record a warning.

## Share a run

One `.nte` script defines the team, equipment, targets, rotation and simulation settings. Choose **Menu → Copy script link** in Studio to share an editable setup. Anyone with the link can rerun it, change one detail and compare the results. You can also export a report for later review.

## Simulation model

Studio and the native CLI use the same Rust engine. It tracks input windows, hit timing, buffs and resource changes throughout the fight. Studio runs the engine in a Web Worker via WebAssembly.

Targets are stationary training dummies. You can [script incoming hits and interruptions](docs/NTE_DSL.md#scenario-events). The simulator assumes all eligible targets are in range and does not model movement or enemy AI.

The [mechanics references](docs/mechanics/README.md) document the evidence, assumptions and open questions behind each model.

[Characters](docs/mechanics/characters/README.md) · [Weapons](docs/mechanics/weapons/README.md) · [Equipment sets](docs/mechanics/sets/README.md) · [Shared mechanics](docs/mechanics/shared/README.md)

## Documentation

**Script reference** · [English](docs/NTE_DSL.md) · [Русский](docs/ru.NTE_DSL.md) · [日本語](docs/ja.NTE_DSL.md) · [简体中文](docs/zh-CN.NTE_DSL.md)

[Write your first script](docs/NTE_DSL.md#quick-start) · [Team builds and assumptions](presets/studio/teams.md) · [CLI commands](docs/RUNBOOK.md#current-cli-examples)

## Native CLI

After [setup](#getting-started), run this command from the repository root to simulate one trial and print its JSON report.

```sh
python tools/cargo.py run -p ntesim-cli --locked -- run-script presets/native/live-control.nte
```

The CLI can also [compare batches across seeds](docs/RUNBOOK.md#batches-and-comparisons), [rank candidate scripts](docs/RUNBOOK.md#search-and-checkpoints) and [extract the action sequence for a seed](docs/RUNBOOK.md#concrete-rotation-scripts).

## Development

[Development guide](docs/DEVELOPMENT.md) · [Commands and checks](docs/RUNBOOK.md) · [Rust architecture](docs/ARCHITECTURE.md) · [Studio architecture](docs/WEB_ARCHITECTURE.md)

<details>
<summary>Build requirements and local Studio setup</summary>

### Getting started

Run commands from the repository root with Python 3.11+ and rustup on PATH. On Linux and WSL, install a C linker and libc development files (`build-essential` on Ubuntu). The Rust version is pinned in [rust-toolchain.toml](rust-toolchain.toml).

The [native command](#native-cli) builds `target/debug/ntesim.exe` on Windows and `target/debug/ntesim` on Linux and macOS. Use `validate-script` in place of `run-script` to check a script before running it.

### Local Studio

Install Node.js 24 and npm. On a fresh checkout, use the project's Rust cache for both rustup and the Cargo wrapper. Set `export RUSTUP_HOME="$PWD/cache/rustup"` in Bash or `$env:RUSTUP_HOME = Join-Path (Get-Location) 'cache/rustup'` in PowerShell. If the wrapper already uses a matching system toolchain, keep that rustup home instead.

Run the following in the same shell. The first build downloads the pinned tools and dependencies.

```sh
python tools/cargo.py install wasm-bindgen-cli --version 0.2.128 --locked --root cache/wasm-bindgen --jobs 4
rustup target add wasm32-unknown-unknown
python tools/cargo.py build -p ntesim-wasm --release --target wasm32-unknown-unknown --locked
node tools/web.mjs install
node tools/web.mjs dev
```

Open [http://127.0.0.1:5173](http://127.0.0.1:5173). Build outputs are under `target/` and reusable dependencies and caches are under `cache/`. The [runbook](docs/RUNBOOK.md#browser-and-wasm) covers WASM rebuilds, browser checks and production builds.

</details>

## License

Original simulator code is licensed under the [MIT License](LICENSE). Third-party attributions and dependency notices are listed in [NOTICE](NOTICE).

*Neverness to Everness* game assets, character designs, and mechanics data remain the property of their respective copyright holders.
