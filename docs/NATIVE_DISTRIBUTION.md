# Native CLI ZIP

## Build and verify

After [native setup](../README.md#getting-started), choose a new archive path. Add `--offline` to build with cached dependencies.

```sh
python tools/native_distribution.py build --output target/distribution/ntesim-native.zip
python tools/native_distribution.py verify target/distribution/ntesim-native.zip --current
```

The [builder](../tools/native_distribution.py) targets the host with a locked release build and recorded Rust flags. Windows MSVC uses static CRT and requires Windows 10 or later. Windows x64 has been exercised locally. POSIX binaries depend on the host loader and libc.

## Contents and verification

The ZIP includes the CLI, README, [continuing recipes](NATIVE_BASELINES.md), MIT license, PCG notices, Rust standard library attribution and dependency licenses. Cargo metadata selects normal and build dependencies for the host. Missing locked checksums or license texts fail packaging. Browser artwork, raw exports, research packages and caches stay out.

Keep the adjacent `.zip.sha256`. The manifest binds paths, payload sizes and hashes, compiler, host, flags, engine source, lockfile, packager and dependencies. Identical payloads have deterministic archive order, timestamps and modes. Source line endings affect engine identity. Reconcile reports with the matching executable.

Verify only trusted archives. `--current` also checks engine, lockfile, packager and authored inputs against the checkout. Verification checks inventory and hashes before extraction, runs the relocated CLI and all recipes in a path containing spaces, checks engine identity, compares compiled and source execution and replays an export without its original source. See [release criteria](../openspec/specs/distribution/spec.md#release-criteria).
