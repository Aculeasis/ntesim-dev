# Proposal

## Why

Studio users currently have to send a file or paste script text to share a scenario. Team List entries need short links that follow catalog updates, while arbitrary editor scripts need self-contained links that preserve the author's exact text.

## What Changes

- Add an independent copy-link icon in the lower-right corner of each Team List entry. The link opens the corresponding team from the receiving Studio deployment by its existing catalog ID.
- Add `Copy script link` directly below `Export script` in Tools. The link carries a compressed snapshot of the current editor source, including comments and unfinished edits.
- Use `#t/<id>` and `#s/<payload>` on the current Studio origin and installation path. Opening either link loads the scenario in Simulator and requires an explicit Run. Shared source opens as a temporary draft that users can choose to save locally.
- Confirm successful clipboard writes, offer manual copying when the clipboard is unavailable, and explain invalid or oversized links. Keep `.nte` export available for scripts that exceed the sharing limits.

## Capabilities

### New Capabilities

### Modified Capabilities

- `studio-application` gains Team List and script sharing, direct link opening, and bounded validation for shared scripts.

## Impact

- Affects the Team List dialog, Tools menu, editor draft state, and Studio startup and fragment navigation.
- Reuses the bundled Zstandard WASM codec and its Worker infrastructure. Share links are resolved entirely by Studio on the current static host.
