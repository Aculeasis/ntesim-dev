# Iroi — Normal, Skill and Burst sequences

[Combat reference](action-damage.md)

[Normal chain and contact pauses](#normal-chain-and-contact-pauses) · [Tap Skill](#tap-skill) · [Burst](#burst)

## Normal chain and contact pauses

`iroi.action_clock_v1` uses the five Normal sections and their distinct
queued Basic, Skill, movement and ordinary ability gates. Contact adds its
positive owner pause once per causal projectile across recipients; delayed
stage 4/5 onset remains explicit. The durationless stage 3 rate adds no invented
pause. At each hit, stages 1/2 select one living locked target with deterministic
fallback. Each remaining packet reaches [up to 12 living dummies](action-damage.md#recipients).
Resources remain per causal packet, including after the locked target dies.

Stage 3 launches its actual finite actor at 268779 µs progress. Its first contact
is 200000 µs later, with eight 100000 µs-spaced contacts; already launched contacts
continue through subsequent caster actions and ordinary field exit. Replacement
removes only unborn montage notifications. Death prevents future actor contacts.
A paid Dodge cancels the previous action override and keeps its own cost and recovery.

Each [queued chain](../../../../crates/content/src/simulation/tests/iroi_clock.rs) takes 4379897 µs after rounding each coordinate. At 1000 ATK and half DEF, two chains give 32 packets for 6064 noncritical damage on one dummy or 80 deliveries for 13954 across three. Both preserve 40.02 Moon with no resource reset. A third-section
actor survives Skill cancellation and retains all eight 2058938..2758938 µs
contacts. Death before its birth produces none; death after three contacts
keeps exactly three. Normal 2 retargets 1 → 0 → 0 after its locked dummy dies,
without becoming AoE. Paid Dodge's own 500000 µs recovery survives removal of
the old Normal gate. See [Iroi's action examples](../../../../crates/content/src/simulation/tests/source_iroi.rs).

## Tap Skill

The [tap Skill schedule](../../../../crates/content/src/characters/iroi/clock/skill.rs) starts cooldown first, then emits the party heal and tiny damage carrier before spawning Gun, Syringe and Trumpet in that order. Gun travels for 1.2 s; Syringe has seven contacts spaced 100 ms apart.

Positive actor contacts pause the player 100000 µs at
rate .1 once per causal packet; overlapping windows use minimum rate. Already
born actors continue through interruption, replacement and field exit. Their
world contacts can pause a later player montage, without delaying themselves.
Death prevents future contacts. Cooldown runs 12 World seconds from its notify;
interruption before that notify installs 3 seconds from cancellation instead.

Healing is one actual application, granting 16 Moon once outside Dream even
without a damage recipient or effective healing. It refreshes the self-excluded
20 s flat-ATK grant `min(baseATK/5,500)` for living allies. At breakthrough 4 or
higher the heal grants DEF ignore and the selected A5 bonus. Later recipients
sample live stats after earlier callbacks.

With A2 selected, a living Iroi can assist a living caster on a qualifying Redirect Skill, Ultimate or QTE. The [assist handler](../../../../crates/content/src/characters/iroi/clock/a2.rs) also accepts the Skill and Ultimate primary slots. Eligible casts share a five-second cooldown. The [Skill tests](../../../../crates/content/src/simulation/tests/iroi_clock/skill.rs) cover an A2 cast and its delivered assist.

The tiny carrier uses an explicit `EffectApplication` energy policy under this
accepted model. It keeps its actual exact damage and hit identity, uses the
source 10 Charge row, and settles once per causal group through the shared team,
efficiency, carry and overflow service. Integer HP rounding does not suppress
it; absence of an eligible living target creates no delivery and no grant.
All other packet policies retain positive applied HP loss. This resolves the
source 10 Charge versus integer-HP rounding boundary as a selected inference.

Two taps at 0 and 12249777 µs give 20 packets per dummy and 29.596 raw Charge regardless of target count. At 1000 ATK and half DEF, B4 gives 7038.05 damage per dummy. Syringe contacts at 551115–1151115 µs keep their 100000 µs spacing. Overlapping pauses shift Trumpet to 1057715 µs and recovery to 1449905 µs. Gun lands at 1698827 µs and delays the next Normal hit to 1856572 µs.

## Burst

The [Burst schedule](../../../../crates/content/src/characters/iroi/clock/burst.rs) heals once, applies the direct hit in either Dream, then installs the pulse carrier. The montage switch restriction ends before carrier installation, but switching waits for `Common.EndAbilitySkill` to release the cinematic. Ordinary recovery follows the release.

The 16 s cooldown follows the [shared pause policy](action-damage.md#relative-combat-timer-binding).
A normal switch must wait for cinematic release at 4,004,747 µs. Subsequent local hitlag does not extend Dream. Each pulse retains the admitted Burst command and talent, samples live stats and follows the [Burst target cap](action-damage.md#recipients).

Cancellation removes unissued setup notifications. **Selected lifecycle
inference:** before any carrier installation, interruption retains reserved,
unspent Moon and ends setup without a continuing Dream. Once a heal or pulse
carrier is installed, cancellation is the actual end of setup and releases only
those installed carriers, with full Moon lifetime from that instant. An interruption between carrier installations can preserve healing while cancelling the pending pulse carrier. Conventional energy stays spent and the 16 s cooldown stays committed.
This reconciles cancellable notifies, Common.EndAbilitySkill pause and persistent
spawned effects; it is not a recovered native interruption body or measured timing.

At 100 Moon with 25 living dummies, one direct hit and twelve pulses each reach 20 recipients. At 1,000 ATK with level 8 Burst, zero resistance and the B4-adjusted DEF factor of 20/39, total damage before rounding is `(5,141 + 12 × 428) × 20 × 20/39`. Installed healing continues off field after a legal switch.

The [two-Burst sequence](../../../../crates/content/src/simulation/tests/iroi_clock/burst.rs) starts with 100 energy and 32 Moon. After Burst at zero, four full Normal chains at 8.1, 12.479897, 16.859794 and 21.239691 s and Skill at 25.619588 s replenish the 100 energy. The second Burst releases at `27.069493 + 4.004747 = 31.074240` s. Its 96.04 Moon permits 12 pulses, all attributed to command 22. The last lands at 43.074240 s. At 1,000 ATK and half DEF before B4, total damage is `956402/39`. HP rises from 1,000 to 15,530 and energy ends at zero with 0.986 carry.
