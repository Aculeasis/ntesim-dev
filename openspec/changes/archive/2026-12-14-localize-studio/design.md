# Design

## Context

Studio combines React literals, English presentation helpers and generated event catalogs. Help currently derives section IDs from English headings. The offline worker preloads the entire build.

## Goals / Non-Goals

Allow independent locale packs and preserve live workspace state. Keep CLI, Rust, WASM, Worker transport, storage formats and English engine diagnostics intact.

## Decisions

- Keep English authored with the UI and collect keyed messages for review. Resolve labels at presentation time so stored content remains portable. Use locale-aware formatting only for display.
- Use dynamic language packs with full client terms by ID and separate compact labels. Keep skill stages readable with descriptive translations or the original where uncertain. Use English when a pack or entry is missing.
- Exclude optional packs from service worker installation and cache successful requests. Keep English help bundled. Use stable English anchors across translated headings to preserve deep links.
- Use a repository skill and independent checks. Compare English catalogs and Git history of the guide per language. Keep the Russian guide in docs/ru.NTE_DSL.md and translate it last.

## Risks / Trade-offs

- Long names can crowd small screens. Inspect narrow layouts and expose full names where abbreviated.
- A translation can lag. Preserve English fallback and show diffs even when the key is unchanged.
- Game data may vary by installation. Keep raw resources in cache and review only relevant terms.

## Migration Plan

Ship with no stored preference. Removing an optional pack reverts that selection to English without changing stored runs.
