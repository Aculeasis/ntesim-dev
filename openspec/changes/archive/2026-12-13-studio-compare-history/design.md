# Design

## Context

The approved Studio mockup is layout 01 with history inside both selectors. Preserve the existing Studio shell, dark plum surfaces, lavender A, teal B, team portraits, three compact cards, paired histogram beside centered character bars and a ranked source table. Stack panels at phone widths. For local visual review use the gallery in cache/compare-gallery, especially site/previews/01.jpg and the closed state of #01.

## Goals / Non-Goals

Compare the delivered relative Studio observations. Retain the executed script for diffing. Full replay restoration and exact experiments keep their existing separate owners.

## Decisions

- Rust reuses the native source comparison context, including starting conditions, and binds engine identity. Equal contiguous observed seed ranges are required. No trials are rerun.
- Store only a small index and separately compressed comparison payloads in IndexedDB. Use the existing Zstandard codec Worker and load only selected payloads. Keep session functionality with a visible storage warning on failure. Limit growth and preserve the pinned baseline.
- Capture eligible completed local simulations once, including successful resumes. Imported files are independent of automatic local history. Protect prior comparisons from later edits, partial updates, storage errors and stale asynchronous reads.
- Render signed differences from native measurements. For Victory emphasize actual relative time. Match ability/effect rows by owner and stable IDs, including sources present on only one side.

## Risks / Trade-offs

Browser data can be cleared or evicted. Entries contain script text and need explicit removal controls. Compact data supports comparison only. Statistical display precision follows Studio samples. Reject incompatible runs and invalid values before presentation.
