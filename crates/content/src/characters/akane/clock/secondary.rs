use super::*;

pub(crate) fn dodge(
    ctx: &mut CallbackContext<'_>,
    owner: usize,
    command: usize,
) -> Result<(), String> {
    super::exit(ctx, owner, false)?;
    let now = ctx.state.current_time_us;
    let back = ctx.request.dash_directions.get(&command)
        == Some(&crate::simulation::GameDashDirection::Back);
    let critical = matches!(
        ctx.request.actions.get(command),
        Some(crate::simulation::GameActionCommand::PlayerInput {
            critical_success: true,
            ..
        })
    );
    let (kind, recovery) = match (critical, back) {
        (false, false) => (Kind::Dodge(false), profile::EVADE_FORWARD_RECOVERY),
        (false, true) => (Kind::Dodge(true), profile::EVADE_BACK_RECOVERY),
        (true, false) => (
            Kind::CriticalDodge(false),
            profile::PERFECT_EVADE_FORWARD_RECOVERY,
        ),
        (true, true) => (
            Kind::CriticalDodge(true),
            profile::PERFECT_EVADE_BACK_RECOVERY,
        ),
    };
    let actor = &mut ctx.state.actors[owner];
    let mut clock = actor
        .character
        .akane_mut()?
        .clock
        .take()
        .ok_or("Akane Evade clock missing")?;
    clock.connected.clear();
    clock.action = Some(Action {
        owner,
        command,
        start: now,
        input_start: now,
        recovery,
        kind,
        groups: BTreeMap::new(),
    });
    project(&clock, actor, ctx.queue, now)?;
    let state = actor.character.akane_mut()?;
    state.melee_pre_ready = !critical;
    state.clock = Some(clock);
    Ok(())
}
