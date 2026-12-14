## Context
The existing player has two layouts driven by a stored flag.

## Goals / Non-Goals
Keep all playback actions available at the bottom right. The change is limited to Studio presentation. Rust, CLI, WASM, Worker and report contracts stay unchanged.

## Decisions
Remove the placement state, storage access, icons and inline layout rules. Keep the floating layout, clock toggle and narrow-screen wrapping. Ignore obsolete preference values without modifying other browser data.

## Risks / Trade-offs
Keep the last event reachable by scrolling past the fixed player. Verify that leaving Replay hides the player and returning preserves the cursor.
