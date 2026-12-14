# Portable Studio

## Build and exercise

Complete [Studio setup](../README.md#local-studio) and install [Chrome and Playwright](BROWSER_PERFORMANCE.md#reproduce) for verification. Choose a new ZIP and checksum destination.

```sh
python tools/browser_distribution.py build --output target/distribution/studio.zip
python tools/browser_distribution.py verify target/distribution/studio.zip --current
```

The [builder](../tools/browser_distribution.py) compiles locked WASM and builds the Vite site. Ordinary builds ship the committed [Team list](DEVELOPMENT.md#studio-team-list-generation). Add `--release` to rebuild it with `teams --fresh` for every selectable script. Use `--offline` with cached Cargo inputs.

Keep `.zip.sha256` beside the ZIP. Verify only trusted archives. Verification checks inventory, sizes, hashes, notices and both engine and codec WASM identities. `--current` checks source and locks against the checkout. [Browser checks](BROWSER_PERFORMANCE.md) run on a relocated copy under `/ntesim-dev/`, including Worker execution, export, accessibility and offline upgrades.

## Studio build identity

`build-info.json` records compiler and generator versions, locks, source and WASM hashes, dependencies and `studio_build`. The header links to the repository and a fixed source tree.

| Build | Label | Link target |
| --- | --- | --- |
| Local main or detached HEAD | Short hash | HEAD commit |
| Local branch | `branch/hash` | HEAD commit |
| Explicit deployment tag | Tag | Exact tag ref |

Uncommitted edits keep the HEAD label. Fingerprints bind actual source bytes. Until WASM loads, the header uses the web build instant. It then displays the engine build instant in viewer-local time. ZIP builds pass the same UTC start time to both.

## Artifact review and usage

The site includes runtime license texts for Rust, PCG and locked npm dependencies. Missing notices fail the build. [NOTICE](../NOTICE) distinguishes original SVGs from third-party WebP illustrations. The MIT license excludes third-party artwork. Keep source-site descriptions, acquisition evidence and raw exports out of the package.

Extract the ZIP and run `python -m http.server 8080 --directory site --bind 127.0.0.1`. Open [Studio](http://127.0.0.1:8080/). On HTTPS hosts preserve relative paths and JavaScript/WASM MIME types. `file://` is unsupported.

After initial cache installation Studio works offline in English. Additional languages become available offline once loaded for the current build. Studio checks for updates on tab return, reconnect and every five minutes while visible. **Update & reload** appears after caching the new build and waits for active work. Reload retains saved scripts and preferences but clears in-memory results. Other tabs offer their own reload.

## GitHub Pages deployment

[Publication requires explicit authorization](../openspec/specs/distribution/spec.md). In **Settings → Pages** select **GitHub Actions**. Allow main and intended tag refs in the `github-pages` environment. The [workflow](../.github/workflows/deploy-pages.yml) requires `contents: read`, `pages: write` and `id-token: write`.

- Tag pushes deploy the tagged commit automatically. Branch pushes do not deploy.
- For manual deployment use **Actions → Deploy Studio to Pages → Run workflow** on **main**. Leave `tag` blank for fetched main's tip and short hash or supply an exact tag such as `release/v1.2.3`.
- [Selection](../tools/pages_deploy.py) accepts lightweight or annotated tags resolving to commits in fetched main history. Missing, invalid and unrelated refs fail without fallback.

One job builds the selected commit and publishes `target/web` to [Studio](https://aculeasis.github.io/ntesim-dev/). It runs no tests, checkpoint or DPS refresh. Verify locally before publishing. Only the combination `GITHUB_ACTIONS=true` and `NTESIM_BUILD_CPUS=all` lifts the local four-CPU cap while preserving caller limits.
