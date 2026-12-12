# Proposal

## Why

The CLI can silently ignore --resume, --cancel-file and --stop-after-inputs when their values follow an equals sign. An attempted resume can start a fresh run.

## What Changes

- Use parsed control values directly and eliminate the search through raw arguments.
- Keep source identity, interruption boundaries, error reporting and profiling consistent.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `script-execution` will require equivalent handling of both accepted long-option forms.

## Impact

Native argument parsing and checkpoint control change. The simulator and checkpoint format stay intact. No prerequisite change.
