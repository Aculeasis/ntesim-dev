# Research inputs

These files are consumed presets, not a raw acquisition catalog or verified optimal builds.

- `recommended-gear.csv`: `character,kind,name,requested_T,level,catalogue_match,source_url,optimizer_selected`. Rows retain the historical recommendations and their individual source URLs. The gear binder validates canonical identities and explicit assumptions; recommendations do not imply optimizer selection or legal native allocations.

`recommended-gear` consumes the embedded recommendation dataset through `ntesim-data::research_inputs`. Packaged operation needs no checkout or historical package directory. Recommendations do not supply manual character builds or fixed rotations. Author executable experiments in `.nte`. Shared test-only inputs live under `crates/research/tests/fixtures/`; independent numeric and causal expectations remain in their owning tests.
