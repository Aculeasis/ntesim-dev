# Native source execution

[baicang-words.nte](baicang-words.nte) exercises two continuing A0 Word/domain
periods with native Normal trains, natural energy, individual stored-Word
queries and paid120-energy Bursts. It is a focused unequipped resource fixture.

Run one trial of [live-control.nte](live-control.nte) with the source-declared seed:

```text
python tools/cargo.py run -p ntesim-cli -- run-script presets/native/live-control.nte
```

The unequipped A0 fixture executes two continuing Mint chains and Skills, combining
live conditions, lexical variables, native readiness, the next normal input and
named vitals/energy/field queries with explicit energy waits. An unequipped A0
Hotori, Blackbird and Chaos remain off field with exact authored Timepiece,
Malice and Crime balances; their resource/state/modifier reads exercise the same
native transport path.
`run-script` uses the current typed runtime content and executes one seed; `iteration` is not a batch
request for this command. The exported source, executed request, occurrences,
diagnostics and native report preserve that trial. Failed admissions and
incomplete waits produce a failing CLI exit status. Existing report model-quality
limits remain visible; successful execution does not establish strict readiness.

Native `validate-script` and `compile-script` accept the same live language.
Save the complete compile response as UTF-8 JSON; `run-compiled-script` consumes it
without editing scenario internals. For example, in PowerShell 7:

```powershell
python tools/cargo.py run -p ntesim-cli -- compile-script presets/native/live-control.nte | Set-Content -Encoding utf8NoBOM cache/live-program.json
python tools/cargo.py run -p ntesim-cli -- run-compiled-script cache/live-program.json
```

Loading checks the current engine identity and source-derived configuration,
party and trial metadata; mismatches and failed compilations reject.

## Additional fixtures

| Source | Boundary |
| --- | --- |
| [finance-control.nte](finance-control.nte) | Chiz savings, drawn principal and exact interest |
| [resource-control.nte](resource-control.nte) | Jiuyuan PowerBullets, authored off-field starts and stamina |
| [intensity-control.nte](intensity-control.nte) | Additive Cycle and Break Intensity |
| [nanally-normal-control.nte](nanally-normal-control.nte) | Ordinary Normal chain and readiness |
| [nanally-heavy-control.nte](nanally-heavy-control.nte) | Held Normal |
| [nanally-plunge-control.nte](nanally-plunge-control.nte) | Airborne landing |
| [nanally-full-kit.nte](nanally-full-kit.nte) | Continuing equipped rotations |
| [nanally-authority-control.nte](nanally-authority-control.nte) | Authority state |
| [nanally-burst-control.nte](nanally-burst-control.nte) | Ultimate selection |
| [nanally-cycle-control.nte](nanally-cycle-control.nte) | Qualified Cycle switch |
| [nanally-dodge-control.nte](nanally-dodge-control.nte) | Paid Dodge and Riposte |
| [nanally-reaction-control.nte](nanally-reaction-control.nte) | Reaction-related owner effects |
| [nanally-secondary-control.nte](nanally-secondary-control.nte) | Secondary inputs |
