# Proposal

## Why

Studio can restore a three-trial success containing duplicate seeds or a failure from another script. The resulting evidence disagrees with the run shown to the user.

## What Changes

- Validate the identity and order of all restored samples and the provenance of any attached failed trial.
- Reject inconsistent bundles before replacing UI state across JSON, compressed and PNG imports.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `studio-application` will require internally consistent trial evidence during portable report restoration.

## Impact

Studio storage, import diagnostics and round-trip fixtures change. No combat or report-format changes. Requires merged `audit-020-preserve-worker-trial-prefixes` so live partial bundles already satisfy the contiguous order check.
