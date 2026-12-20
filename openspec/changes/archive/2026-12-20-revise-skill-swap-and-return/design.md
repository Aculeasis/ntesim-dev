# Design

## Context

The scheduler parks unrelated action clocks during cinematics. A real early field transfer can leave a finite Skill active, including a copied transformation with a separate re-entry restriction.

## Goals / Non-Goals

Preserve continuing Skill progress, personal cooldowns and failure at the actual press. Projectile travel, on-field cancel windows and changes to independent world timers are outside this change.

## Decisions

- Treat zero additional wait as an assumption for unrestricted Skills. Keep actual switch restrictions and release requirements. A successful Sakiri input at +267 ms precedes the Jump and cooldown markers and does not establish a minimum.
- Promote the outgoing Skill generation only after successful admission. Keep its elapsed time and queued work together. An actor-wide exemption would also release unrelated timers.
- Use an incoming action deadline alongside the absolute switch cooldown. Check the later deadline without extending the outgoing recovery wait.
- Bind the deadline to copied Devilish Gift forms. Model Tomato from the observed return cue and other forms from the main montage end. Full recovery includes a separate exit animation. Ordinary Skills have no established universal return marker.

## Risks / Trade-offs

Progress during active Time Stop generalizes from observed cinematic combinations. Form deadlines are estimates until a native return check can be identified. Rotations at the boundary can change eligibility.
