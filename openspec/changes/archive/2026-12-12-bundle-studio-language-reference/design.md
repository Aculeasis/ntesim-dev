# Design

## Context

The existing modal renders a separate script and hand-written prose. Studio already resolves shared team IDs in the URL fragment and caches production assets offline.

## Goals / Non-Goals

Keep one authored guide with usable tables, code and links on phones and desktops. Preserve the editor shortcuts as Studio-specific help. Rust, native CLI, WASM and Worker behavior stay unchanged.

## Decisions

Parse the maintained Markdown during the Vite build. Render a constrained document tree with React and reuse the editor highlighter. Include the document in distribution and check fingerprints. Resolve team filenames through the selectable catalog and open relative team fragments in new tabs. Handle cross-references in the dialog because the current fragment belongs to the draft.

## Risks / Trade-offs

Fail the build for unresolved links or unsupported markup to catch documentation drift. Keep wide content inside the reader. Preserve manual copying when clipboard access fails.
