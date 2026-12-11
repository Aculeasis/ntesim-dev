# Design

## Context

Gameplay scripts and synthetic rotation fixtures share the `.nte` extension. Only the gameplay language is accepted by the native `validate-script` command.

## Decisions

- Select present gameplay scripts from the checkpoint diff. For full checks and changes to production Rust source in `crates/content/src/dsl/`, enumerate Git's tracked and non-ignored untracked scripts. The `examples/synthetic-*.nte` fixtures use the synthetic rotation language.
- Schedule one direct native command per selected file after the CLI build. A full receipt then contains the same commands as a focused receipt. The file name accompanies its native diagnostics.
- Run these inexpensive validations fresh. Per-file binary fingerprinting would repeatedly hash the same executable. Native build reuse already belongs to checkpoint.

## Verification

Exercise selection and failure propagation through the existing checkpoint suite, run the validator on the maintained corpus and check the final tree.
