# characters/exe Specification

## Purpose
Defines the observable behavior of Exe's combat kit (`character:1074`) in authored dummy encounters, including his action timing, resources, summons and team effects.

See the [mechanics reference](../../../../docs/mechanics/characters/exe/action-damage.md) for source evidence and modeling limits.

## Requirements

### Requirement: Brute-Force Hacking and combat follow-ups

Exe SHALL support the five-stage Brute-Force Hacking chain, the airborne Vertical Breach plunge, the held Network Penetration branch, and Zero-Latency Response after a successful Critical Dodge. Each action SHALL use its own admission, talent, contact train, target scope and resource effects. The normal finisher and eligible riposte SHALL spend available Frames for Echoes with their documented caps.

#### Scenario: Sequential attacks and the held branch
- **WHEN** Exe performs eligible consecutive Basic Attacks or holds Basic Attack at a valid branch window
- **THEN** the selected normal stage or Network Penetration delivers its own Chaos packets
- **AND** the full chain reaches its fifth-stage Echo spend when enough Frames are available

#### Scenario: Successful Critical Dodge and authored plunge
- **WHEN** Exe follows a successful Critical Dodge with an eligible Basic Attack or performs Vertical Breach from an authored airborne state
- **THEN** the riposte consumes its opportunity and delivers its distinct Break and Frame effects, or the plunge delivers the height-scaled landing hit with the sourced cap
- **AND** insufficient Frames suppress only the optional Echo spend

### Requirement: Data Exfiltration and Remote Control

Data Exfiltration SHALL apply its own Chaos hit train and Redirect cooldown and SHALL spend available Frames to deploy up to five Echoes, or up to ten during Shader Compile. An eligible Remote Control field entry SHALL deliver its Support Skill damage and spend available Frames for up to one Echo, or up to three during Shader Compile, with its documented target effects.

#### Scenario: Spend only available Frames
- **GIVEN** Exe has enough Frames for fewer Echoes than the action cap
- **WHEN** Data Exfiltration or an eligible Remote Control entry reaches its spend event
- **THEN** only the affordable Echoes are deployed and any sub-cost remainder is retained
- **AND** the action retains its own packets and admission rules at zero Frames

### Requirement: Mesh Collision and Shader Compile

Mesh Collision SHALL use its sourced Ultimate Energy cost, cooldown, hit train and cinematic release. It SHALL open Shader Compile for 15 seconds on the documented combat clock and can spend Frames for up to ten Echoes. Shader Compile SHALL apply its interruption resistance and broaden the eligible actions and caps for Echo deployment.

#### Scenario: The burst window remains time-bound
- **WHEN** Exe legally uses Mesh Collision and follows it with an eligible action
- **THEN** the Ultimate delivers its own packets and the follow-up observes the live Shader Compile state at its documented boundary
- **AND** an action reaching the spend gate at or after expiry uses its ordinary eligibility and cap

### Requirement: Network Penetration execute

While Shader Compile is active, Network Penetration SHALL select the eligible non-Boss dummy with the lowest HP under the documented targeting rule and can mark and execute it below 15% HP. A successful execute SHALL settle its remaining HP and extend Shader Compile by 2 seconds. With six selected awakenings, Boss dummies SHALL also be eligible below 5% HP.

#### Scenario: HP thresholds and target selection
- **GIVEN** Shader Compile is active and eligible dummies are present on both sides of the HP threshold
- **WHEN** Network Penetration reaches its execute gate
- **THEN** only the selected low-HP target may be executed under its Boss or non-Boss rule
- **AND** a target at the exact threshold or an ineligible Boss receives no execute or duration extension
- **AND** a successful execute produces a remaining-HP receipt and one extension, with ordinary target defeat settling once

### Requirement: Follow-up inputs and animation cancellation

Exe's next input SHALL use the window for the outgoing action, incoming input and owner state. Legal cancellation SHALL retain committed effects, reconcile uncommitted packets and leave independent Echoes on their own lifecycle. Admission SHALL include cinematic release and use the documented completion fallback for unresolved early transitions.

#### Scenario: Cut an animation tail at a legal window
- **WHEN** a next normal, hold, ability, swap, dodge, jump or other supported follow-up reaches a sourced cancel window before full recovery
- **THEN** it starts at the applicable gate after any cinematic release and applies the outgoing action's cancellation rule to its pending packets
- **AND** the result retains previously delivered hits and the elapsed combat time

#### Scenario: An unresolved or blocked transition uses its full gate
- **WHEN** an input is authored during a live action with a closed window or without an established early-cancel rule
- **THEN** the sequential action waits for the applicable gate or documented completion fallback and is admitted against the state at that time
- **AND** a timestamped early input obeys the normal rejection contract

### Requirement: Quantization Algorithm

Exe SHALL track exact Frames up to 100 and spend 10 Frames per Digital Echo. Rating SHALL start at B, rise through A, S, SS and SSS, and modify Frame gain. Rating SHALL process qualifying attacks, Critical Dodges, Parry Attacks, completed team Esper Cycle reactions, elapsed time and incoming hits through their documented unit, clock and eligibility rules.

#### Scenario: A0 without Nova reaches Rating through play
- **WHEN** Exe lands attacks, performs a successful Critical Dodge or Parry Attack, or the party completes a qualifying Esper Cycle reaction
- **THEN** the applicable Rating changes settle and subsequent Frame gains reflect the reached tier
- **AND** decay and eligible incoming hits can lower Rating under the ordinary rules
- **AND** gains and spends remain bounded and observable across consecutive rotations

### Requirement: Digital Echoes and Summon DMG

Digital Echoes SHALL retain Exe's ownership, use his Basic Attack talent for damage, and execute their documented attack, target, cap and lifetime rules on the shared combat timeline. Exe's combat damage SHALL carry the Summon DMG classification alongside each packet's ordinary role. Summon classification SHALL preserve source identity for Echoes, authored attacks and qualifying allied summons.

#### Scenario: An Echo persists across an action boundary
- **GIVEN** a live Echo has an eligible pending attack
- **WHEN** Exe completes or cancels an action, changes field state, or an applicable world pause begins
- **THEN** the Echo obeys its own pause, off-field and lifetime rules and retains the original owner and talent source
- **AND** expiry, replacement or defeat cancels pending production where the documented lifecycle requires it

### Requirement: Extra Score passive

With Extra Score unlocked, a qualifying Nova triggered by any team member SHALL raise Exe's Rating to SS whenever it is below SS, including while Exe is off field. The passive SHALL preserve a Rating already at or above SS.

#### Scenario: Nova sets up Exe's next entry
- **GIVEN** Exe is below SS and Extra Score is unlocked
- **WHEN** a team member triggers Nova before Exe's next eligible attack
- **THEN** the raised Rating is already available for that attack's Frame gain
- **AND** repeated Nova at a higher Rating leaves that higher Rating intact

### Requirement: Burst Overclock passive

With Burst Overclock unlocked, a qualifying Digital Echo attack dealing damage SHALL reduce Exe's remaining Redirect cooldown by 1 second when at least 2 seconds remain. Allied summon damage SHALL add 2.5 percentage points of damage bonus to Exe per qualifying stack, capped at two per summon and four in total until the end of battle.

#### Scenario: Cooldown and summon stack boundaries
- **WHEN** an Echo deals damage with Redirect on cooldown, including at the 2-second boundary
- **THEN** the one-second reduction uses the cooldown remaining at settlement and a value below 2 seconds grants no reduction
- **AND** an allied summon that fills its two-stack allowance cannot add more, while another qualifying source can fill the four-stack total
- **AND** creation alone grants neither effect and direct allied hits do not count as summon damage

### Requirement: Awakening 1 Chaos damage

With awakening 1 selected, Exe SHALL gain 20 percentage points of Chaos damage bonus at SS Rating or higher.

#### Scenario: Rating crosses SS in either direction
- **WHEN** eligible Chaos attacks settle on either side of the SS boundary
- **THEN** only the attacks at SS or above receive the awakening bonus

### Requirement: Awakening 2 Rating-based ATK

With awakening 2 selected, Exe SHALL receive ATK bonuses of 10%, 12%, 15%, 20% and 30% at B, A, S, SS and SSS respectively. At Omega, the bonus SHALL use the sourced 50% value.

#### Scenario: Attacks use the attained Rating
- **WHEN** Exe's relevant damage settles after Rating transitions between tiers
- **THEN** the applicable ATK contribution follows the tier sampled at the documented snapshot boundary

### Requirement: Awakening 3 Chaos resistance reduction

With awakening 3 selected, Data Exfiltration SHALL apply its sourced control effect and reduce Chaos resistance by 15 percentage points for 12 seconds on its documented recipients. Control SHALL follow the authored dummy rules for immunity and geometry.

#### Scenario: A teammate attacks a debuffed dummy
- **WHEN** eligible Chaos damage from Exe or a teammate reaches a recipient with the active resistance reduction
- **THEN** the damage receives that recipient's reduction and an unselected target receives none
- **AND** the reduction expires at its documented clock boundary

### Requirement: Awakening 4 summon damage

With awakening 4 selected, qualifying summons SHALL receive 10 percentage points of damage bonus and Exe's Digital Echoes SHALL receive an additional 30 percentage points. The effect SHALL preserve summon and owner attribution for each recipient.

#### Scenario: Exe's Echo and an allied summon deal damage
- **WHEN** a Digital Echo, an eligible allied summon and an ordinary allied hit settle
- **THEN** the Echo receives the general and Echo-specific bonuses, the allied summon receives its qualifying general bonus, and the ordinary allied hit receives neither

### Requirement: Awakening 5 Echo shockwaves

With awakening 5 selected, a Digital Echo that vanishes during active Shader Compile SHALL emit its documented Chaos shockwave. The shockwave SHALL scale with Basic Attack talent and preserve the Echo's source and target scope.

#### Scenario: Echoes vanish around Shader Compile expiry
- **WHEN** Echoes reach eligible disappearance events before and after the exclusive Shader Compile deadline
- **THEN** only disappearance during the active window produces a shockwave, once per eligible Echo

### Requirement: Awakening 6 Frame gain and spend

With awakening 6 selected, gaining Frames SHALL heal Exe by 2% of ATK per credited Frame under the documented gain rule. Spending Frames SHALL grant Rating based on the amount spent.

#### Scenario: Resource settlement at the cap
- **WHEN** an Exe close to the Frame cap gains Frames and then spends some on Echoes
- **THEN** healing and Rating are evaluated from the applicable credited gain and spend amounts and settle once per qualifying event

### Requirement: Three-awakening resonance

At three or more selected awakenings, Exe SHALL gain one talent level each in Basic Attack, Redirect Skill and Ultimate and gain 25 percentage points of Charge Efficiency. Rating SHALL stay nondecreasing for the rest of the battle.

#### Scenario: Any valid three awakenings enable the milestone
- **WHEN** a build with three selected awakening indices encounters elapsed decay time or a qualifying incoming hit
- **THEN** the three talent bonuses and Charge Efficiency apply and the Rating does not fall
- **AND** Support Skill uses its ordinary talent level

### Requirement: Six-awakening resonance

At six selected awakenings, Exe SHALL gain 50% more Rating buildup and the documented 50% increase to interruption resistance. He SHALL unlock Omega Rating with faster Frame gain, the Omega ATK value for awakening 2, and the Boss execute eligibility during Shader Compile.

#### Scenario: Omega and the Boss execute become reachable
- **WHEN** fully awakened Exe reaches the Omega threshold and later performs Network Penetration on a qualifying Boss dummy during Shader Compile
- **THEN** his Frame gain and awakening 2 use Omega values and the Boss execute follows its strict HP threshold
- **AND** the three-awakening resonance remains in effect
