use super::*;

#[derive(Clone, Copy)]
pub(crate) enum Family {
    Jump,
    Skill,
    RedirectSkill,
    RedirectSwap,
    Burst,
    Movement,
    Normal,
    Switch,
}

fn jump_progress(kind: Kind, recovery: u64) -> u64 {
    match kind {
        Kind::Normal(0) => 231_503,
        Kind::Normal(1) => 282_946,
        Kind::Normal(2) => 1_079_452,
        Kind::Normal(3) => 178_466,
        Kind::Normal(4) => 769_057,
        Kind::Crosstalk(0) => 1_001_050,
        Kind::Crosstalk(1) => 561_142,
        Kind::Crosstalk(2) => 933_511,
        Kind::Branch => 549_787,
        Kind::Aim => profile::AIM_RECOVERY,
        Kind::Plunge => 123_557,
        Kind::Riposte => 0,
        Kind::Dodge { back, critical } => match (back, critical) {
            (false, _) => 82_544,
            (true, false) => 166_629,
            (true, true) => 0,
        },
        Kind::Qte => 1_034_234,
        Kind::Skill1 => 282_946,
        Kind::Skill2 => 1_666_549,
        Kind::Skill3 { .. } => 1_666_667,
        Kind::BurstA => 5_322_640,
        Kind::BurstB => 5_316_667,
        _ => recovery,
    }
}

fn skill_progress(kind: Kind, recovery: u64) -> u64 {
    match kind {
        Kind::Normal(0) => 421_018,
        Kind::Normal(1) => 459_984,
        Kind::Normal(2) => 1_274_223,
        Kind::Normal(3) => 812_723,
        Kind::Normal(4) => 1_038_993,
        Kind::Crosstalk(0) => 452_851,
        Kind::Crosstalk(1) => 383_873,
        Kind::Crosstalk(2) => 933_511,
        Kind::Branch => 650_035,
        Kind::Aim => profile::AIM_RECOVERY,
        Kind::Plunge => 255_141,
        Kind::Riposte => 0,
        Kind::Dodge { back, critical } => match (back, critical) {
            (false, false) => 332_778,
            (true, false) => 166_629,
            (false, true) => 333_716,
            (true, true) => 494_283,
        },
        Kind::Qte => 1_034_234,
        Kind::Skill1 => 483_052,
        Kind::Skill2 => 1_666_549,
        Kind::Skill3 { .. } => 1_666_667,
        Kind::BurstA => 5_322_640,
        Kind::BurstB => 5_316_667,
        _ => recovery,
    }
}

fn burst_progress(kind: Kind, recovery: u64) -> u64 {
    match kind {
        Kind::Normal(2) => 1_598_623,
        Kind::Normal(3 | 4) => skill_progress(kind, recovery),
        Kind::Crosstalk(0) => 570_405,
        Kind::Crosstalk(1) => 549_281,
        Kind::Crosstalk(2)
        | Kind::Aim
        | Kind::Plunge
        | Kind::Qte
        | Kind::Skill2
        | Kind::Skill3 { .. }
        | Kind::BurstA
        | Kind::BurstB => skill_progress(kind, recovery),
        Kind::Dodge {
            back: false,
            critical: false,
        } => 332_778,
        Kind::Dodge {
            back: true,
            critical: false,
        } => 383_426,
        Kind::Riposte => 387_993,
        Kind::Skill1 => 1_084_427,
        _ => recovery,
    }
}

fn movement_progress(kind: Kind, recovery: u64) -> u64 {
    match kind {
        Kind::Normal(0) => 599_339,
        Kind::Normal(1) => 779_794,
        Kind::Normal(2) => 1_598_705,
        Kind::Normal(3) => 1_966_649,
        Kind::Normal(4) => 1_295_037,
        Kind::Crosstalk(0) => 984_953,
        Kind::Crosstalk(1) => 1_067_342,
        Kind::Crosstalk(2) => 1_415_258,
        Kind::Branch => 650_035,
        Kind::Plunge => 749_160,
        Kind::Riposte => 652_065,
        Kind::Dodge {
            back: true,
            critical: true,
        } => 836_966,
        Kind::Qte => 1_240_934,
        Kind::Skill1 => 1_003_819,
        Kind::Skill2 => 1_666_549,
        Kind::Skill3 { .. } => 1_666_667,
        Kind::BurstA => 5_484_152,
        Kind::BurstB => 5_483_333,
        _ => recovery,
    }
}

pub(crate) fn recovery(
    request: &GameScenarioRequest,
    actor: &ActorRuntime,
    ability: &str,
    now: u64,
) -> Result<Option<(u64, crate::HypothesisId)>, String> {
    if !super::accepted(request) {
        return Ok(None);
    }
    let family = match ability {
        "jump" => Family::Jump,
        crate::characters::redirect_swap::INPUT => Family::RedirectSwap,
        "dash" if super::super::secondary::accepted(request) => Family::Movement,
        "GA_Elyms_Skill" if request.uses_source_timing() => Family::RedirectSkill,
        "GA_Elyms_Skill" => Family::Skill,
        "GA_Elyms_UltraSkill" | "GA_Elyms_UltraSkillB" => Family::Burst,
        "GA_Elyms_Melee" if request.uses_source_timing() => Family::Normal,
        "switch_actor" => Family::Switch,
        _ => return Ok(None),
    };
    let model = match family {
        Family::Movement => super::super::secondary::MODEL,
        Family::Jump
        | Family::Skill
        | Family::RedirectSkill
        | Family::RedirectSwap
        | Family::Burst
        | Family::Normal
        | Family::Switch => super::MODEL,
    };
    Ok(gate(actor, now, family)?.map(|deadline| (deadline, model)))
}

pub(crate) fn held_recovery(
    request: &GameScenarioRequest,
    actor: &ActorRuntime,
    ability: &str,
    input: crate::simulation::GameHoldInput,
) -> Option<(u64, crate::HypothesisId)> {
    let state = actor.character.elyms().ok()?;
    (request.uses_source_timing()
        && super::accepted(request)
        && ability == "GA_Elyms_Melee"
        && input.duration_us >= super::super::parameters::PARAMETERS.hold_threshold_us
        && !state.riposte_ready)
        .then_some((actor.locked_until_us, super::MODEL))
}

pub(crate) fn gate(actor: &ActorRuntime, now: u64, family: Family) -> Result<Option<u64>, String> {
    let crate::characters::RuntimeState::Elyms(state) = &actor.character else {
        return Ok(None);
    };
    let Some(clock) = &state.clock else {
        return Ok(None);
    };
    let Some(action) = &clock.action else {
        return Ok(None);
    };
    let progress = match family {
        Family::Jump => jump_progress(action.kind, action.recovery),
        Family::RedirectSwap if matches!(action.kind, Kind::Skill1) => 282_946,
        Family::RedirectSwap => return Ok(None),
        Family::Skill => skill_progress(action.kind, action.recovery),
        Family::RedirectSkill => match action.kind {
            Kind::Skill1 if state.connection == super::super::skill::Connection::Weak => {
                profile::SKILL1_ADDE_PROGRESS
            }
            _ => skill_progress(action.kind, action.recovery),
        },
        Family::Burst => burst_progress(action.kind, action.recovery),
        Family::Movement => movement_progress(action.kind, action.recovery),
        Family::Normal => match action.kind {
            Kind::Normal(stage) => [467_471, 499_693, 1_167_938, 548_646]
                .get(stage)
                .copied()
                .unwrap_or(action.recovery),
            Kind::Crosstalk(stage) => [451_271, 381_980]
                .get(stage)
                .copied()
                .unwrap_or(action.recovery),
            _ => action.recovery,
        },
        Family::Switch => match action.kind.switch_release() {
            Some(progress) => progress,
            None => return Ok(None),
        },
    };
    let deadline = |progress| {
        clock
            .tracker
            .resolve_real_deadline(action.owner, action.start, progress)
            .map_err(|error| format!("Elyms gate deadline: {error:?}"))
    };
    let active_until = match (family, action.kind) {
        // The ordinary EndAbility marker precedes the timer's release.
        // Preserve the Jump at the first public input timestamp.
        (Family::Jump, Kind::Skill2 | Kind::Skill3 { .. }) => profile::REDIRECT_CINEMATIC_RELEASE,
        _ => action.recovery,
    };
    let end = deadline(active_until)?;
    let jump_opens_at_end = matches!(
        (family, action.kind),
        (
            Family::Jump,
            Kind::Crosstalk(0) | Kind::Aim | Kind::Skill2 | Kind::Skill3 { .. }
        )
    );
    if now > end || (now == end && !jump_opens_at_end) {
        return Ok(None);
    }
    Ok(Some(deadline(progress.min(action.recovery))?))
}

pub(crate) fn on_jump(ctx: &mut CallbackContext<'_>, owner: usize) -> Result<(), String> {
    super::exit(ctx, owner, false)
}
