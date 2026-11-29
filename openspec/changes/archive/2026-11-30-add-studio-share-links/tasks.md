# Tasks

## 1. Share URL and script transport

- [x] 1.1 Implement share URL construction, fragment parsing and selectable team ID resolution. Check the URL at the site root and on a custom origin under a subpath, and verify that ordinary anchors and unknown team IDs are handled separately.
- [x] 1.2 Add bounded Zstandard script payloads using the existing codec Worker and shared frame preflight. Extend the web codec coverage for exact UTF-8 round-trips, empty source, both size boundaries, invalid UTF-8, corrupted or unsupported payloads, and oversized frame metadata rejected before codec allocation. Run the existing compressed-report round-trip and failure checks against the extracted preflight.

## 2. Studio copy and open flows

- [x] 2.1 Add the Team List icon and `Copy script link` beneath `Export script`. Extend the existing Team List and Tools checks to verify keyboard and pointer activation, independent row selection, success feedback, and manual copying after clipboard failure.
- [x] 2.2 Open both share links as temporary drafts through Studio startup and fragment navigation. Verify exact source, preserved local drafts until explicit adoption, normal diagnostics, explicit Run, unchanged prior result identity, active-execution protection, and rejection of stale or invalid navigation.

## 3. Integration checks

- [x] 3.1 Run the production browser acceptance boundary documented in `docs/BROWSER_PERFORMANCE.md`. Extend its subpath flow to check copy, direct open and reload in a fresh browser context and verify the Team List control at 390 px.
- [x] 3.2 Review the stable diff, run the focused web tests and strict OpenSpec validation, then run `python tools/checkpoint.py run` before committing the implementation.
