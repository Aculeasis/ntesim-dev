# Iroi — Normal, Skill and Burst sequences

[Combat reference](action-damage.md)

[Normal chain and contact pauses](#normal-chain-and-contact-pauses) · [Tap Skill](#tap-skill) · [Burst](#burst)

## Normal chain and contact pauses

`iroi.action_clock_v1` now executes the five Normal sections and their distinct
queued Basic, Skill, movement and ordinary ability gates. Contact adds its
positive owner pause once per causal projectile across recipients; delayed
stage 4/5 onset remains explicit. The durationless stage 3 rate adds no invented
pause. At each hit, stages 1/2 select one living locked target with deterministic
fallback, while the remaining explosion/actor packets reach all eligible
stationary dummies. Resources remain per causal packet, including after the
locked target dies.

Stage 3 launches its actual finite actor at 268779 µs progress. Its first contact
is 200000 µs later, with eight 100000 µs-spaced contacts; already launched contacts
continue through subsequent caster actions and ordinary field exit. Replacement
removes only unborn montage notifications. Death prevents future actor contacts.
A paid Dodge cancels the previous action override and keeps its own cost and recovery.

Independent `simulation/tests/iroi_clock.rs` checks two exact queued chains:
4379897 µs each after per-coordinate microsecond rounding, 32 packets/6064
noncritical damage on one dummy or 80 deliveries/13954 across three, at 1000 ATK
and half DEF. Both preserve 40.02 Moon with no resource reset. A third-section
actor survives Skill cancellation and retains all eight 2058938..2758938 µs
contacts. Death before its birth produces none; death after three contacts
keeps exactly three. Normal 2 retargets 1 → 0 → 0 after its locked dummy dies,
without becoming AoE. Paid Dodge's own 500000 µs recovery survives removal of
the old Normal gate. Existing native CLI build/aggregation/replay coverage
transports two continuing chains through the same engine.

The [source tests](../../../../crates/content/src/simulation/tests/source_iroi.rs) also exercise Daydream, Lucid Dream, held Transform, Riposte, plunge and Regression.

## Tap Skill

| Montage progress (µs) | Event |
| ---: | --- |
| 249777 | Skill cooldown starts |
| 498799 | Party heal and tiny damage carrier |
| 498827 | Gun spawns and travels for 1200000 µs |
| 551115 | Syringe spawns with seven contacts 100000 µs apart |
| 601775 | Trumpet spawns |

Positive actor contacts pause the player 100000 µs at
rate .1 once per causal packet; overlapping windows use minimum rate. Already
born actors continue through interruption, replacement and field exit. Their
world contacts can pause a later player montage, without delaying themselves.
Death prevents future contacts. Cooldown runs 12 World seconds from its notify;
interruption before that notify installs 3 seconds from cancellation instead.

Healing is one actual application, granting 16 Moon once outside Dream even
without a damage recipient or effective healing. It refreshes the self-excluded
20 s flat-ATK grant `min(baseATK/5,500)` for living allies. Existing actual healing
callbacks supply B4/A5; later recipients sample live stats after earlier callbacks.

With A2 selected, a living Iroi can assist a living caster on a qualifying Redirect Skill, Ultimate or QTE. The [assist handler](../../../../crates/content/src/characters/iroi/clock/a2.rs) also accepts the Skill and Ultimate primary slots. Eligible casts share a five-second cooldown. The [Skill tests](../../../../crates/content/src/simulation/tests/iroi_clock/skill.rs) cover an A2 cast and its delivered assist.

The tiny carrier uses an explicit `EffectApplication` energy policy under this
accepted model. It keeps its actual exact damage and hit identity, uses the
source 10 Charge row, and settles once per causal group through the shared team,
efficiency, carry and overflow service. Integer HP rounding does not suppress
it; absence of an eligible living target creates no delivery and no grant.
All other packet policies retain positive applied HP loss. This resolves the
source 10 Charge versus integer-HP rounding boundary as a selected inference.

Independent Rust checks cover two continuing taps at 0 and 12249777 µs, with
20 packets per dummy and 29.596 raw Charge, unchanged by recipient count.
At 1000 ATK/half DEF, retained B4 gives exact two-tap damage 7038.05 per dummy.
Syringe contacts 551115..1151115 µs keep their 100000 µs spacing; their overlapping
pauses move Trumpet to 1057715 µs and ordinary recovery to 1449905 µs. Gun still
contacts 1698827 µs and moves the next Normal hit to 1856572 µs. Tests distinguish
zero versus positive integer carrier loss, exact cooldown versus one-microsecond
early rejection, pre/post-notify interruption, retained born actors, healing
without targets and A5 equal-time recipient causality. The existing CLI
build/aggregation/replay boundary also transports two continuing native taps.

## Burst

| Montage progress (µs) | Event |
| ---: | --- |
| 1925956 | One-time heal |
| 3385389 | Initial Ivory damage |
| 3764482 | Montage switch restriction ends. The cinematic still blocks switching. |
| 3882835 | Pulse carrier installed |
| 4004747 | `Common.EndAbilitySkill` releases the pause |
| 4015812 | Ordinary recovery |

The 16 s cooldown follows the [shared pause policy](action-damage.md#relative-combat-timer-binding).
A normal switch must wait for cinematic release at 4,004,747 µs. Subsequent local hitlag does not extend Dream. Each pulse retains the admitted Burst command and talent, samples live stats and follows the [Ivory target cap](action-damage.md#recipients).

Cancellation removes unissued setup notifications. **Selected lifecycle
inference:** before any carrier installation, interruption retains reserved,
unspent Moon and ends setup without a continuing Dream. Once a heal or pulse
carrier is installed, cancellation is the actual end of setup and releases only
those installed carriers, with full Moon lifetime from that instant. An interruption between carrier installations can preserve healing while cancelling the pending pulse carrier. Conventional energy stays spent and the 16 s cooldown stays committed.
This reconciles cancellable notifies, Common.EndAbilitySkill pause and persistent
spawned effects; it is not a recovered native interruption body or measured timing.

At 100 Moon with 25 living dummies, one direct hit and twelve pulses each reach 20 recipients. At 1,000 ATK with level 8 Burst, zero resistance and the B4-adjusted DEF factor of 20/39, total damage before rounding is `(5,141 + 12 × 428) × 20 × 20/39`. Installed healing continues off field after a legal switch.

The [two-Burst sequence](../../../../crates/content/src/simulation/tests/iroi_clock/burst.rs) starts with 100 energy and 32 Moon. After Burst at zero, four full Normal chains at 8.1, 12.479897, 16.859794 and 21.239691 s and Skill at 25.619588 s replenish the 100 energy. The second Burst releases at `27.069493 + 4.004747 = 31.074240` s. Its 96.04 Moon permits 12 pulses, all attributed to command 22. The last lands at 43.074240 s. At 1,000 ATK and half DEF before B4, total damage is `956402/39`. HP rises from 1,000 to 15,530 and energy ends at zero with 0.986 carry.
