# Research test inputs

`source-mean-overflow.nte` and `source-mean-overflow.json` reproduce a victory
batch whose six exact relative rates fit individually but whose mean exceeds
`u128`. The research, CLI and WASM tests share these inputs.

`mint-variant.csv` supplies one custom variant for composition enumeration without duplicating the maintained production table in source literals.

The schema is the same six-column schema documented in [maintained research inputs](../../../../presets/research/README.md). These rows are test cases, not claims of current tier placement or executable optimal builds. Tests keep independent expected counts, arithmetic and failure causes at the owning Rust boundary.
