//! Source cancel gates and committed paid player controls.
use super::*;

// JumpSection's frame threshold and exclusive notify end, in montage microseconds.
fn normal_gate(state: &super::super::skill::State, now: u64) -> Option<u64> {
    let action = state.clock.as_ref()?.active.as_ref()?;
    let (open, close) = match action.kind {
        Kind::Normal(stage) => *[
            (305_512, 894_491),
            (601_404, 620_063),
            (416_374, 1_116_806),
            (613_063, 699_438),
        ]
        .get(stage)?,
        Kind::Entry => (416_667, 894_491),
        _ => return None,
    };
    let start = action.start.checked_add(action.pause)?;
    if now >= start.checked_add(close)? {
        return None;
    }
    start.checked_add(open)
}

pub(crate) fn normal_stage(
    state: &super::super::skill::State,
    now: u64,
    source_timing: bool,
) -> usize {
    let gate = if source_timing {
        normal_gate(state, now)
    } else {
        None
    };
    crate::characters::normal::queued_stage(state.normal_stage, state.normal_started_us, gate, now)
}

// PerfectEvadeFront and PerfectEvadeBack transition into Atk. The simulator
// projects the JumpSection frame threshold at 60 fps, as for the Normal chain.
fn critical_riposte_window(action: &Action) -> Option<(u64, u64)> {
    let (open, close) = match action.kind {
        Kind::Dodge {
            back: false,
            critical: true,
        } => (250_000, 992_028),
        Kind::Dodge {
            back: true,
            critical: true,
        } => (500_000, 999_802),
        _ => return None,
    };
    let start = action.start.checked_add(action.pause)?;
    Some((start.checked_add(open)?, start.checked_add(close)?))
}

pub(in crate::characters::haniel) fn riposte_available(
    state: &super::super::skill::State,
    now: u64,
) -> bool {
    state.riposte_ready_us.is_some()
        && state
            .clock
            .as_ref()
            .and_then(|clock| clock.active.as_ref())
            .and_then(critical_riposte_window)
            .is_none_or(|(_, close)| now < close)
}

fn dodge_recovery(back: bool) -> u64 {
    if back { 1_005_710 } else { 836_769 }
}

pub(crate) fn recovery(
    req: &GameScenarioRequest,
    actor: &ActorRuntime,
    input: &str,
    now: u64,
) -> Option<(u64, crate::HypothesisId)> {
    let crate::characters::RuntimeState::Haniel(state) = &actor.character else {
        return None;
    };
    if input == "GA_Haniel_Melee"
        && req.uses_source_timing()
        && let Some(gate) = normal_gate(state, now)
    {
        return Some((gate, MODEL));
    }
    if !super::super::secondary::accepted(req) {
        return None;
    }
    let Some(action) = state.clock.as_ref()?.active.as_ref() else {
        return (input == "jump").then_some((now, super::super::secondary::MODEL));
    };
    if input == "GA_Haniel_Melee"
        && let Some(ready) = state.riposte_ready_us
        && let Some((open, close)) = critical_riposte_window(action)
        && now < close
    {
        return Some((open.max(ready), super::super::secondary::MODEL));
    }
    let normal_recovery = match action.kind {
        Kind::Normal(stage) => RECOVERY[stage],
        Kind::Entry => 896_381,
        Kind::Skill => 1_309_354,
        Kind::Burst => 4_240_809,
        Kind::Charge => 1_211_743,
        Kind::FastCharge => 195_077,
        Kind::Plunge => 175_616,
        Kind::Riposte => 957_007,
        Kind::Support => 1_177_904,
        Kind::Dodge { back, .. } => dodge_recovery(back),
    };
    let gate = match (action.kind, input) {
        (Kind::Normal(stage), "jump") => [208125, 522308, 439603, 758749, 831093][stage],
        (Kind::Entry, "jump") => 208_125,
        (Kind::Skill, "jump") => 1_229_058,
        (Kind::Skill, crate::characters::redirect_swap::INPUT) => 1_229_058,
        (Kind::Charge, "jump") => 1_220_839,
        (Kind::FastCharge, "jump") => 204_172,
        (Kind::Riposte, "jump" | SKILL) => 0,
        (
            Kind::Dodge {
                back,
                critical: true,
            },
            "jump",
        ) => {
            if back {
                0
            } else {
                94_234
            }
        }
        (
            Kind::Dodge {
                back,
                critical: true,
            },
            SKILL,
        ) => {
            if back {
                494_283
            } else {
                333_611
            }
        }
        (_, "jump" | "dash" | "GA_Haniel_Melee" | SKILL | BURST) => normal_recovery,
        _ => return None,
    };
    Some((
        action.start.checked_add(gate)?.checked_add(action.pause)?,
        super::super::secondary::MODEL,
    ))
}
pub(crate) fn dodging(actor: &ActorRuntime, now: u64) -> bool {
    matches!(&actor.character,crate::characters::RuntimeState::Haniel(s) if s.clock.as_ref().and_then(|c|c.active.as_ref()).is_some_and(|a|matches!(a.kind,Kind::Dodge { .. })) && now<actor.locked_until_us)
}
pub(crate) fn committed(
    ctx: &mut CallbackContext<'_>,
    owner: usize,
    command: usize,
    input: crate::simulation::PlayerInput,
) -> Result<(), String> {
    if !super::super::secondary::accepted(ctx.request) {
        return Ok(());
    }
    let now = ctx.state.current_time_us;
    let actor = &mut ctx.state.actors[owner];
    stop(actor, ctx.queue, now)?;
    let state = actor.character.haniel_mut()?;
    state.normal_stage = 0;
    state.normal_started_us = None;
    if input == crate::simulation::PlayerInput::Dash {
        let back = ctx.request.dash_directions.get(&command)
            == Some(&crate::simulation::GameDashDirection::Back);
        let critical = matches!(
            ctx.request.actions.get(command),
            Some(GameActionCommand::PlayerInput {
                critical_success: true,
                ..
            })
        );
        state
            .clock
            .as_mut()
            .ok_or("Haniel Dodge clock missing")?
            .active = Some(Action {
            owner,
            command,
            start: now,
            kind: Kind::Dodge { back, critical },
            pause: 0,
            contacts: Default::default(),
            groups: Default::default(),
            skill: false,
            cooldown_started: false,
            charge: None,
        });
        actor.locked_until_us = now
            .checked_add(dodge_recovery(back))
            .ok_or("Haniel Dodge recovery overflow")?;
    }
    Ok(())
}
