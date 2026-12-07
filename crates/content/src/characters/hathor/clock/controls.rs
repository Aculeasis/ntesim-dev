//! Source gates for admitted paid grounded controls.
use super::*;

// JumpSection coordinates use the same local hitlag clock as normal contacts.
fn normal_gate(state: &super::super::awakenings::State, now: u64) -> Option<u64> {
    let clock = state.clock.as_ref()?;
    let action = clock.active.as_ref()?;
    let (open, close) = match action.kind {
        Kind::Normal(stage) => *[
            (299_995, 1_099_139),
            (800_440, 1_415_988),
            (699_989, 1_249_114),
            (1_049_915, 1_761_019),
            (1_666_424, 2_248_928),
        ]
        .get(stage)?,
        Kind::Entry => (300_196, 1_099_186),
        _ => return None,
    };
    let deadline = |progress| {
        clock
            .lag
            .resolve_real_deadline(action.owner, action.start, progress)
            .ok()
    };
    if now >= deadline(close)? {
        return None;
    }
    deadline(open)
}

pub(super) fn wraps_normal_chain(state: &super::super::awakenings::State, now: u64) -> bool {
    state
        .clock
        .as_ref()
        .and_then(|clock| clock.active.as_ref())
        .is_some_and(|action| action.kind == Kind::Normal(4))
        && normal_gate(state, now).is_some_and(|gate| gate <= now)
}

pub(crate) fn normal_stage(
    state: &super::super::awakenings::State,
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

pub(crate) fn recovery(
    req: &GameScenarioRequest,
    actor: &ActorRuntime,
    input: &str,
    now: u64,
) -> Option<(u64, crate::HypothesisId)> {
    let crate::characters::RuntimeState::Hathor(s) = &actor.character else {
        return None;
    };
    if input == "GA_Hathor_Melee"
        && req.uses_source_timing()
        && let Some(gate) = normal_gate(s, now)
    {
        return Some((gate, MODEL));
    }
    if !super::super::secondary::accepted(req) {
        return None;
    }
    if let Some(gate) = super::super::cyclone::recovery(actor, input, now) {
        return Some(gate);
    }
    let c = s.clock.as_ref()?;
    let Some(a) = c.active.as_ref() else {
        return (input == "jump").then_some((now, super::super::secondary::MODEL));
    };
    if let Some(landing) = a.landing {
        if input != "switch_actor" {
            return None;
        }
        let switch = if a.kind == Kind::Branch {
            // BP_CantChangePlayerNS spans both Branch and its repeating section.
            landing
        } else if s.air.is_none() {
            c.lag
                .resolve_real_deadline(a.owner, a.start, super::super::branch::FALLBACK)
                .ok()?
                .min(landing)
        } else {
            now
        };
        return Some((switch, super::super::branch::MODEL));
    }
    let progress = match input {
        "jump" => a.jump,
        "switch_actor" => a.switch,
        crate::characters::redirect_swap::INPUT => a.redirect_swap?,
        "GA_Hathor_Skill" if a.kind == Kind::Riposte => 0,
        "GA_Hathor_Skill" => match a.kind {
            Kind::Dodge {
                critical: false, ..
            } => 0,
            Kind::Dodge {
                back: true,
                critical: true,
            } => 331_208,
            Kind::Dodge {
                back: false,
                critical: true,
            } => 267_501,
            _ => a.recovery,
        },
        "dash" | "GA_Hathor_Melee" | "GA_Hathor_UltraSkill" => a.recovery,
        _ => return None,
    };
    c.lag
        .resolve_real_deadline(a.owner, a.start, progress)
        .ok()
        .map(|deadline| (deadline, super::super::secondary::MODEL))
}
pub(crate) fn dodging(actor: &ActorRuntime, now: u64) -> bool {
    matches!(&actor.character,crate::characters::RuntimeState::Hathor(s)
        if s.clock.as_ref().and_then(|c|c.active.as_ref()).is_some_and(|a|matches!(a.kind,Kind::Dodge { .. }))
        && now<actor.locked_until_us)
}
pub(crate) fn committed(
    ctx: &mut crate::runtime_api::CallbackContext<'_>,
    owner: usize,
    command: usize,
    input: crate::simulation::PlayerInput,
) -> Result<(), String> {
    if !super::super::secondary::accepted(ctx.request) {
        return Ok(());
    }
    let now = ctx.state.current_time_us;
    ctx.state.buffs.remove_owned_buff(
        super::super::cyclone::DEF,
        super::super::cyclone::SOURCE,
        owner,
    );
    stop(&mut ctx.state.actors[owner], ctx.queue, now)?;
    super::super::burst::finish_cyclone(ctx, owner, "ActionAdmission")?;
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
        let (recovery, jump) = match (back, critical) {
            (false, false) => (380_873, 82_544),
            (true, false) => (382_399, 164_091),
            (false, true) => (996_277, 82_544),
            (true, true) => (1_009_564, 0),
        };
        let a = &mut ctx.state.actors[owner];
        let clock = a
            .character
            .hathor_mut()?
            .clock
            .as_mut()
            .ok_or("Hathor Dodge clock missing")?;
        clock.active = Some(Action {
            owner,
            command,
            start: now,
            recovery,
            jump,
            switch: recovery,
            redirect_swap: None,
            gate: None,
            landing: None,
            groups: Default::default(),
            contacts: Default::default(),
            kind: Kind::Dodge { back, critical },
            a4_counter: 0,
            positive: false,
            success: false,
            cooldown_started: false,
        });
        a.locked_until_us = clock
            .lag
            .resolve_real_deadline(owner, now, recovery)
            .map_err(|e| format!("Hathor Dodge recovery: {e}"))?;
    }
    Ok(())
}
