---
name: update-localization
description: Refresh or add ntesim Studio translations when explicitly asked, including “обнови локализации”. Ordinary English UI, kit and documentation edits do not trigger this workflow.
---

Run from the repository root. Process only the requested languages, defaulting to every locale directory under `web/src/locales`. Replace `CODE` in commands and paths with the exact code of the language under review. For example, `pt-BR` uses `docs/pt-BR.NTE_DSL.md`.

## Review each language

1. Run `python tools/check.py --verbose -- node tools/localization.mjs diff CODE`. Review removed and added English phrases together for rewordings. Check changes under stable game and event IDs. Missing Git history calls for a full review of the indicated sources.
2. Resolve game names first. Use trusted local exports from the same client version, keyed by namespace and key from Game.locres. Run `python tools/check.py --verbose -- python tools/locale_terms.py cache/l10n/exports/en.json cache/l10n/exports/CODE.json` and review the proposed game.json. Keep raw resources in cache. Preserve manual entries and full official names. Use ui.json for compact display wording. If an export is unavailable, keep verified terms, flag unresolved names and continue with independent UI and guide work.
3. Review missing or obsolete replay IDs in `web/src/domain/reports/resource-label.ts`. Check the owner's skill descriptions, register the English term with `msg` and translate it in ui.json. If extraction fails, inspect the reported Rust source and update `tools/locale_resources.py` before trusting the inventory.
4. Translate messages.json and ui.json. Include each category from Intl.PluralRules for the target language in plurals.json. Preserve placeholders, markup, scripts and IDs. Prefer concise, natural player vocabulary. Russian examples include «билд», «крит», «стак» and «ульта». Translate descriptive hit stages where clear. Keep obscure internal names in English when unsure.
5. Update `docs/CODE.NTE_DSL.md` last from the English Git diff, using the reviewed terms. Preserve explicit English anchor IDs, link destinations and code samples. Read the surrounding passage to check meaning.

For a new language, start with the same dictionary shapes and a `locale-CODE.ts` entry following `web/src/locales/ru/locale-ru.ts`. Import the translated guide and export the pack using `satisfies LanguagePack`. In `LanguageSelector.tsx`, import the entry URL with the `.ts?locale-url` suffix and register it alongside the native name and flag. Keep English fallback available. A new locale must require no simulation changes.

## Verify the update

Run the following sequentially. Run the shared tests and build once, and both language-specific commands for each requested code.

1. Run `python tools/check.py -- python tests/locale_resources.py` and `node tools/web.mjs test tests/localization.test.ts`.
2. Run `python tools/check.py --verbose -- node tools/localization.mjs check CODE` per language.
3. Build with `node tools/web.mjs build`.
4. Run `python tools/check.py --verbose -- node tools/locale_browser.mjs CODE` per language with the project's browser prerequisites. Inspect desktop and narrow screenshots in cache/localization, check clipping, fix issues and repeat affected checks. Report unresolved terms.
