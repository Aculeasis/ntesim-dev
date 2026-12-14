# Design

## Context

Studio folds events in absolute order. The clock index already merges combat clock pauses and tracks cumulative paused microseconds.

## Goals / Non-Goals

Keep one absolute cursor and event limit across clock changes. Rust, CLI, WASM, Worker and stored reports stay unchanged.

## Decisions

- Map each requested relative instant to the latest corresponding absolute instant. Binary search the merged pause boundaries using cumulative durations. Landing at the start of a pause would leave its damage pending until the next frame.
- Advance by the scaled frame duration on the selected axis. Share the inverse mapping with slider and lane navigation. Keep exact event seeks and restart on the absolute cursor so events at one relative instant remain distinguishable.

## Risks / Trade-offs

- A pause can cover the entire sample. Play must reach the final frame even at zero relative duration. Restart still restores the initial state.
- Skipped hits can be hard to see. Preserve the log and event steps for individual inspection.
