# Tasks

## 1. Language packs

- [x] 1.1 Resolve client terms by key, keep short forms separate and inspect Russian character, equipment and ability labels.
- [x] 1.2 Implement persistent header selection, English fallback and lazy offline caching. Verify the initial install skips Russian and switching retains workspace state.

## 2. Presentation

- [x] 2.1 Translate controls, accessibility labels, dialogs and display formatting. Inspect Russian desktop and narrow layouts.
- [x] 2.2 Localize game labels, search, charts and replay. Verify a run and a language switch preserve script and results.

## 3. Maintenance and reference

- [x] 3.1 Add the repository skill, independent diff and check tools and workflow guidance. Verify detection of missing, changed and obsolete entries without requiring translations in normal tests.
- [x] 3.2 Support stable help links and translate the DSL guide last. Verify Russian search, links, samples and English fallback with dedicated checks.

## 4. Integration

- [x] 4.1 Review the stable diff and run focused web checks, dedicated localization checks and strict OpenSpec validation.

## Workflow follow-up

- Archive after checks and run `python tools/checkpoint.py run` before delivery.
