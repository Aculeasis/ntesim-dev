# Design

## Context
SamplePage owns sample loading and playback. The controls currently span two components.

## Goals / Non-Goals
Keep transport, both clocks and sample selection available in both layouts. Preserve rotation lanes, actor cards and event navigation. Rust, CLI, WASM and Worker contracts stay unchanged.

## Decisions
Place the toggle directly after Load sample in both modes. Render a single control group using the existing playback state. CSS reflows the group on small screens and positions it inside the Replay tab so hiding the tab also hides the player. Keep the display preference in browser storage separately from draft options.

## Risks / Trade-offs
Reserve scroll space for the last events below the floating player. Test mobile widths and blocked storage. The preference remains usable in memory if persistence fails.
