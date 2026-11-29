# Design

## Context

Team List and bundled editor presets already share the IDs declared in `presets/studio/index.json`. The build requires URL-safe, unique IDs and checks that selectable presets match their Team List entries. Studio uses relative build assets, a static site entry, and local draft autosave. Compressed report import and export already run `@bokuweb/zstd-wasm` in an isolated Worker and validate the Zstandard frame before decompression. See [the proposal](proposal.md) for the sharing goals.

## Goals / Non-Goals

Keep URL handling in Studio and share the existing codec's Worker and frame-validation machinery. The feature scope is catalog entries and editor source. Simulation reports, execution state, and server-side link storage are outside the scope.

## Decisions

### Build links from the running Studio page

Use the current document URL's origin and pathname, clear its query and fragment, and assign `#t/<id>` or `#s/<payload>`. This carries the actual installation prefix and keeps direct opens and reloads on the static entry document. A server pathname such as `/t/<id>` would require that host to route requests to Studio. Client-side fragments use the existing static asset and offline setup.

Resolve `#t/` by matching the existing ID in the selectable preset catalog and loading its bundled source. A published ID stays with the same team across edits and file renames. The current IDs already match the filename stems, and the manifest gives maintainers a stable key independent of file organization. A content hash would change on each source edit.

### Share the codec and bound script payloads

Encode the editor source as UTF-8 with no line-ending normalization. Use unpadded Base64URL over one format byte (`0x01`), a 32-byte SHA-256 digest of the source bytes, and one ordinary Zstandard frame with a known decoded size. Keeping the version in the payload lets the reader identify the format while the URL retains a single segment after `#s/`. The digest lets Studio identify corrupted content before opening it. Decode UTF-8 strictly and preserve a leading BOM if the editor source contains one. Reject source that cannot round-trip through UTF-8 with a readable error.

Reuse the installed Zstandard package and its lazy WASM initialization and disposable Worker lifecycle. Extract the common frame checks from the report container so both uses can verify the complete frame, declared decoded size and decoder window before allocating output. The decoded length must match the validated size. The script path accepts a valid empty frame and applies its own 262,144-byte bound and script-specific errors. The report path retains its positive declared-size check, container format, size limits and diagnostics. The Rust engine, native CLI and simulation Worker are outside this transport.

Write-path checks bound the source before compression and the full serialized URL before copying. Read-path checks bound the URL before Base64URL decoding, then validate the envelope and bounded frame before decompression. A single frame with a known size works with the current fixed-capacity decoder. Native browser compression was also viable, but would add a second compression format and decoding path to Studio.

### Route shared source through the current editor

Handle recognized fragments when Studio starts and when the browser navigates within the page. Other anchors, including the existing skip link, keep their ordinary behavior. Stage decoded input separately until it has passed transport checks. Cancel or discard obsolete decode results after navigation or a newer source change. Respect the existing source changes blocked during active simulation or sampling when opening a share link.

Load valid linked source into Simulator as an editable temporary draft. Keep local autosave pointed at the user's own draft until `Save as local draft` is selected, and distinguish temporary source from locally saved source in the editor toolbar. Returning to the Studio entry without a share fragment restores the local draft. The shared source uses the existing editor diagnostics and explicit run admission. Previous results retain their executed source.

### Report the copy result where the action started

Give the Team List icon its own button and accessible name, with a distinct event boundary from row selection. Surface copy status and manual fallback within the modal when it is open. For Tools, keep feedback available after the menu dismisses. For asynchronous compression, start the clipboard request during direct activation where the browser supports a promised clipboard item, and keep the completed link available for a second copy attempt or manual selection. Announce success after the browser confirms the write.

## Risks / Trade-offs

- Copying a long URL through a third-party app can truncate it. Studio caps the full URL at 8,192 characters and points oversized shares to the existing `.nte` export. A local measurement with the installed Zstandard codec at level 9 gave 1,250–2,038 payload characters for the 23 selectable bundled scripts, including the format byte and digest.
- Shared source can be recovered by anyone who receives the link. The fragment keeps it out of requests to the Studio host, and the recipient can read or edit the decoded script.
- The current origin and path make links portable across deployments of Studio. Each copied link depends on the deployment where it was created, including its availability to recipients.
