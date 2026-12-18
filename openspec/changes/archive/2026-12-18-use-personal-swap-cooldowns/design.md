## Context

The public swap descriptor supplies 250 ms for both cooldown and scheduled advance. The runtime stores the deadline on exit but checks it on the next exit.

## Goals / Non-Goals

Apply the client re-entry rule to Rust combat shared by native and WASM. Keep input options, Worker and UI contracts, synthetic kernel lifecycle and Team List rotations unchanged.

## Decisions

Set the departing character's deadline from the absolute transfer timestamp and check the destination before committing a transfer. Keep the deadline fixed during pauses. Observed returns after Ultimates and Hotori's Time Stop leave less than 900 ms of World time. Keep the active actor's action lock separate. Preserve caller-supplied cooldown durations in scheduled scenarios. Give public swaps zero scheduled advance so the input scheduler and entry action control timing. Keep Iroi's substitute outside real transfers and align Support readiness with re-entry.

## Risks / Trade-offs

Fast returns can invalidate scripts. Boundary tests must distinguish elapsed input delay from automatic waiting and cover failed switches without changing field ownership.
