# Nanally combat model

See [mechanics and sources](../../../../docs/mechanics/characters/nanally/action-damage.md) for packet totals and model limits.

## Ordinary Normal and Aim clock

- The five Normal stages deliver 1/1/3/7/2 damage packets. Direct area packets cap at ten living dummies selected at admission, prioritizing the designated target. A defeated recipient at delivery is skipped. Aim captures only the designated target and skips Underboss.
- Finite rate-one montage progress owns packet and cancel markers. The [clock profile](../../../../crates/content/src/characters/nanally/clock/profile.rs) records next-ability, movement, Jump and switch gates. Positive contact applies each configured pause once per packet group. Pending owner damage and notifications follow projected actor progress.
- When a legal cancel or interruption replaces a sequence, unissued packets and notifications are cancelled. Already settled results and eligible independent effects survive.

## Native Cycle generation

- Normal, heavy, Aim, plunge, Critical Riposte and Skill grant their native HeterochromeAdd once per packet group with positive HP loss. Only the living source actor receives Cycle, through separate gain efficiency, exact carry, a 100-point capacity and overflow. A fatal hit qualifies. Burst, Support, Underboss and both follow-up packets have zero Cycle.
- The reaction-qualified switch requires a living designated target and spends 100 Cycle from the outgoing actor. It can dispatch Support on entry. Carry and overflow continue across spending and switching.
- Ultimate Charge uses separately declared ChargeAdd and party distribution through each recipient's efficiency, carry and capacity. Break applies independently per affected dummy through native UnbalValue and the shared target-gauge rules.

## Held attacks, Dash and plunge

- A held Normal or Riposte is one input with an authored real release. Normal stages 1/2/3/5 and Riposte can branch into Heavy 1 after progress greater than .3/.35/.6/.3/.9 seconds. Held Normal 4 instead advances to Normal 5 after .9 seconds. Heavy 1/2 advance after progress greater than .6/.98 seconds. A release exactly at a transition prevents it. Reached attacks complete unless cancelled.
- Heavy sections issue 2/3/1 owner packets. Heavy 2 allows Skill cancellation from progress zero. The original held input owns each reached section, including any delivered packets from the opener.
- An admitted Dash preserves a fresh Normal/heavy continuation and bases the two-second idle window on the Dash commitment. A new hold consumes 200ms before resuming Heavy 2/3. A short hold or tap uses the Normal route. Jump, aim toggle, another ability, field exit, defeat and interruption clear continuation. Critical Dodge consumes stamina and enables one Riposte with priority over the preserved section.
- Plunge uses authored positive flight time and height bonus in [0, 1]. AirAttack1 lands 50,170µs after touchdown; only its Normal coefficient is multiplied by one plus the height bonus. A connected landing adds a 60ms pause at .01 actor rate.

## Authority and Skill

- Skill starts a 16-second World cooldown at progress 425,571µs. Its five packets start at 429,637µs. Authority begins at 429,917µs and adds 30 percentage points of CRIT DMG. Authority ends on field exit, expiry, defeat or early removal.
- Authority lasts 12 seconds. A6 captures 15 seconds in combat or 20 outside at application. Explicit leave/re-entry changes later applications only.
- Live Authority selects the non-damaging RemoveSkill utility from two World seconds after application. It preserves the ordinary Skill cooldown, A5 and Underboss. Earlier pending owner notifications follow the ordinary cancellation rules.

## Burst and Underboss

- Burst costs 100 Ultimate Energy at admission and starts a 15-second cooldown. Its seven direct packets are followed by the summon notification at progress 3,415,870µs. The summon captures effective Burst talent and lasts six ObjectLifetime seconds, or nine with A2. A new generation replaces an old one at summon application. Expiry is half-open.
- Subsequent eligible Normal, heavy, Skill, Support, Riposte and plunge inputs request one Cat group. At dispatch, Cat area groups select up to ten living dummies and Cat Support selects the first living dummy. Aim, direct Burst packets and summon creation request no Cat damage.
- Cat packets sample live stats at the first parent impact marker under the current coincident-delivery model. Owner defeat, summon expiry or replacement cancels an unfulfilled request. Field exit preserves the summon and eligible already dispatched children.

## Follow-up accounting

- Each performed Cat group counts once for A1 and A5. A surviving dispatch with a living recipient counts under the current model even if integer rounding yields zero HP loss. Connected Fair Duel, A3 and Nanally-owned Hexed follow-ups also request those callbacks.
- A1 grants 2.5 raw self energy through Charge Efficiency, carry and overflow, with a shared one-second guard. A5 grants 2% base ATK per stack up to ten stacks. These stacks persist without a timer on field in combat. Field exit, combat exit or defeat removes them. Off-field and outside-combat follow-ups cannot regrant A5.
- A3 requires selected Effect3 and live Authority. Positive settled owner damage requests one single-target follow-up at effective Normal talent with an independent one-second guard. Own Cycle and connected Fair Duel can trigger A3. The A3 packet cannot recursively trigger itself.
- A4 adds 100 percentage points of damage bonus to Underboss only. Resonance 3 adds one talent level each to Normal, Skill and Burst at three selected effects. Resonance 6 adds 15 percentage points of general damage bonus.

## More Than Passionate

A living Nanally at breakthrough 2 gives newly born party Blossom Buds ten emissions at one-second intervals. Each Bud captures its schedule on creation and retains the actual reaction owner's level and Cycle Intensity. The passive changes neither the Bud cap nor oldest-generation replacement. Effects that independently add Buds compose with the enhanced emission schedule.

## Fair Duel and Cycle callbacks

Breakthrough 4 unlocks a single-target follow-up from positive settled party Cycle damage while Nanally is active under Authority. It uses effective Normal talent and a separate two-second guard. Fair Duel captures the triggering recipient if living, otherwise the first living dummy. The actual damage receipt and Authority command remain its causal parents.

## Public source observations

`.nanally.authority.active`, `.nanally.underboss.active`, `.nanally.mods.authority` and `.nanally.mods.underboss` reflect half-open deadlines. Inactive known modifiers report zero seconds. `.nanally.aiming.active` reads the current aim state.
