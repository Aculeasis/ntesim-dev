# Design

## Context

The draft holds source and name separately. Rust already skips hash comments and returns the ordered party to Studio. Shared links open isolated drafts and team previews become local scripts on edit.

## Goals / Non-Goals

Support local and portable naming without changing Rust, simulation input, replay identity or the share format.

## Decisions

Use the first valid standalone name comment in the leading comment block with a JSON string value. Normalize names at input and storage boundaries, render through React text and serialize with JSON escaping. Never append a tag implicitly. Persist the distinction between manual and derived names. Preserve catalog labels for previews and derive team names from existing WASM analysis. Treat a whole-document paste as a new naming context. Use the same rename path from the header and library.

Compare draft and run without the recognized name line only for the stale notice. Keep exact source for execution and export.

## Risks / Trade-offs

Temporary syntax errors can leave the party unavailable. Fall back to Untitled when needed. Collision suffixes belong to the local library. A shared rename stays temporary until saved. Exercise these boundaries through focused name tests and the existing browser workflow.
