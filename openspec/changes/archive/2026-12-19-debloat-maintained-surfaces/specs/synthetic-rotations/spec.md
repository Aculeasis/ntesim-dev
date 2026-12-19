## REMOVED Requirements

### Requirement: Explicit synthetic timeline
**Reason**: The separate synthetic runtime and timeline language are retired.
**Migration**: Use authored gameplay `.nte` through `run-script` and Studio.

### Requirement: Bounded translation
**Reason**: No synthetic compiler remains.
**Migration**: Retained gameplay source compilation keeps its own limits and diagnostics.
