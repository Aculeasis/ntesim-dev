# Design

## Context

See [proposal](proposal.md) for scope and the deltas for acceptance scenarios. `add stats` already carries sparse exact additions through shared Rust projection, inspection, source-preserving edits and native/WASM execution. Ordinary stat projection maps keys to evidenced native attributes; authored conditional modifiers must not invent native attributes. Packet metadata already retains damage source categories and owner semantic tags, including Summon. The build dialog currently has Edit build and read-only Stats views.

## Goals / Non-Goals

**Goals:** reuse source-aware declarations and packet metadata, distinguish missing penetration overrides from explicit zero, and keep conditional modifiers outside ordinary stat totals and Added stats.

**Non-Goals:** temporary buffs, new team declarations, new game-specific named effects, localization refresh, changing reaction bonus eligibility, or treating a producing command as a packet damage classification.

## Decisions

- Add a typed defaulted combat-modifier object to projected static build inputs. Keep exact authored keys in the existing additions map for editing/export, but project modifiers separately from native attributes and stat decomposition. This avoids both fabricated acquisition evidence and an additional declaration grammar.
- Resolve Attack/Skill/Burst eligibility from packet semantic damage tags and native packet damage category, never UI/input slots. Use existing Summon tags orthogonally. Reuse the resolver where current equipment needs the same classification.
- Choose the authored channel penetration override first, falling back to common penetration; then add independent existing source and target reductions. A sparse typed channel map preserves explicit zero without filling defaults during serialization.
- Apply authored penetration at direct-hit delivery, reaction settlement and per-owner Break calculation. Reuse the existing shared resistance arithmetic for exact and floating consumers.
- Keep the existing read-only Stats comparison as the default tab. Edit build remains available; Modifiers is adjacent to Stats and opens a separate editor panel. Keep the full form mounted, hiding inactive sections rather than disabling or unmounting their inputs, so one Apply validates/commits the complete draft. Cancel and reopening discard draft state as before.
- TypeScript adds presentation and contract declarations only; all mechanics stay in Rust shared by CLI and WASM. New conditional bonuses are not folded into Studio's unconditional damage totals.

## Risks / Trade-offs

- [Packet tags and source categories can disagree] → prefer explicit damage tags for the ordinary damage category; use native packet categories as fallback, and test owner exceptions such as Linko's charged Skill.
- [A hidden draft field could be lost] → keep form inputs mounted, parse all additions, and test tab switching, zero overrides, apply and cancel.
- [New fields bypass validation or exports] → validate typed modifier values, preserve them in normalized request contracts and flatten/recompile tests, and exercise CLI/WASM parity.
