# Design

## Context

The gallery filters use stable catalog keys and combine alternatives within a group.

## Goals / Non-Goals

Keep option availability independent of the query. No changes to Rust, WASM, Worker or the CLI.

## Decisions

- Share the catalog predicate between search and availability. Test each candidate against the other groups so an existing selection cannot hide an incompatible alternative.
- Use native disabled buttons for keyboard and pointer access. Preserve reset and indicate selected values separately.
- Bundle the game client's `YH_UI_icon_` textures for solid, liquid, plasma, gas and boson (Condensate) through the existing artwork map.

## Risks / Trade-offs

Extra icons increase wrapping on phones. Check both panels at narrow widths with the built assets.
