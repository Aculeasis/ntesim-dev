# Design

## Context

See the [proposal](proposal.md) and [sharing scenarios](specs/studio-application/spec.md). Studio already runs exact version 1 Zstandard snapshots in an isolated Worker, using an unpadded Base64URL fragment.

## Goals / Non-Goals

Keep links offline, portable across catalog changes and safe to open. Make formatting reusable independently of copying. Leave editor commands, combat mechanics and report storage alone.

## Decisions

- Default to Short in the menu and remember the choice across menu openings. Explain comment and title handling in tooltips. Keep Full available for unfinished drafts and exact archival.
- Use the existing script fragment and dispatch by version in the codec Worker. Encode whole tokens with a frozen binary phrase vocabulary for recurring build and rotation syntax. Escape arbitrary literals as UTF-8. Compare packed bytes with their Zstandard frame so short scripts avoid frame overhead and long repeated rotations still compress. Keep Base64URL for safe copying across chat clients.
- Decode to tokens and lay them out separately, respecting strings, compound operators, field paths and loop headers. Check token equality on formatting. Leave validation and diagnostics to the existing Rust parser. A catalog ID or a patch against a changing preset would lose snapshot independence.
- Keep the existing size gates and validate expansion before returning text. Use a short corruption check for the new version. Pin old and new wire examples and compare complete links to exact and ordinary compressed scripts.
- Reject [text comparisons](specs/script-execution/spec.md) in the shared Rust evaluator when reached. This preserves short-circuit evaluation and quoted parameter syntax across native and WASM. No combat field or numeric variable supplies changing text.

## Risks / Trade-offs

- A lexical mismatch could change a script. Exercise real profiles and awkward boundaries, and direct unsafe input to Full.
- A dictionary change could break sent links. Freeze the vocabulary by version and document its owner.
- Older Studios cannot decode the new version. Full remains usable across versions.
