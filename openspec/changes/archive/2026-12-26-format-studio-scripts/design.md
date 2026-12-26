# Design

## Context

See the [proposal](proposal.md) and [formatting scenarios](specs/studio-application/spec.md).

## Goals / Non-Goals

Match Studio rotations without changing the lexer, Full links or saved files on load.

## Decisions

- Pass decoded tokens or tokenized editor text through one bounded TypeScript formatter. Retain the position of line comments in drafts. Regenerating code from a compiled program would lose comments and literal spelling.
- Keep short, flat blocks inline. Use two spaces per level for nested blocks and separate character builds.
- Apply formatting as an explicit editor edit. Automatic changes on paste or while typing would disrupt unfinished drafts and exact snapshots.

## Risks / Trade-offs

Retokenize the result before replacing text. Exercise native undo and selection in a browser.
