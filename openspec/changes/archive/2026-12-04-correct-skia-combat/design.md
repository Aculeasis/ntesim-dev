## Context

The installed client's `DT_SkillDamageData`, `DT_SkiaEffectFigure` and `Skia_SkillDes` distinguish direct hits, Fang Thrust and contact damage during Gnaw.

## Decisions

- Use the existing native packet Cycle ledger and exact HeterochromeAdd values. Keep ChargeAdd and Break in the shared settlement path.
- Model the Skill's selected dummy as maintaining contact while Gnaw is active. Each 350 ms opportunity checks the live lock and stops with the control state. The first connected Skill1 contact creates the lock and can trigger Suppression through the shared Remora callback. Keep the lock across contacts. Its modeled duration uses the 6/12 s Tailed window, with three Skill fangs for R6.
- Bind the contact coefficient adjustment to A6. Apply Apprehension and The Pack's configured damage bonuses on the corresponding live post-Ultimate window.
- Use installed-client Burst and QTE montage markers. Burst recovery and its cinematic release use their distinct native notifies. A research Burst may author its spread impact directly and retains the native intervals to its child hits.
- Retain the current aim-based approximation where a native recipient cap or exit route is unresolved. Record remaining ordinary Fang, attachment timing and form gaps in the mechanics reference.

## Verification

The shared Rust model serves native and WASM. Exercise the existing Skia, team entry, resources and source replay coverage.
