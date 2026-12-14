use crate::runtime_api::{HitModifiers, RecipientContext};
use crate::simulation::{ExactFraction, GameScenarioRequest, state::GameSimulatorState};

pub(crate) fn dot_final_bonus(
    request: &GameScenarioRequest,
    state: &GameSimulatorState,
    target_index: usize,
) -> Result<Option<ExactFraction>, String> {
    super::sakiri::passive::scorch_dot_final_bonus(
        request,
        state,
        target_index,
        state.current_time_us,
    )
}

pub(crate) fn observe_admission(
    request: &crate::simulation::GameScenarioRequest,
    state: &mut crate::simulation::state::GameSimulatorState,
    actor_index: usize,
    command_index: usize,
    metadata: &crate::simulation::metadata::ActionMetadata,
    trace: &mut crate::simulation::GameTrace,
    queue: &mut crate::simulation::timer_queue::EventQueue,
    sequence: &mut u64,
) -> Result<(), String> {
    crate::characters::daffodil::resonance::observe_admission(
        request,
        state,
        actor_index,
        metadata,
        trace,
    )?;
    crate::characters::edgar::effects::observe_support(
        request,
        state,
        actor_index,
        metadata,
        trace,
    )?;
    crate::characters::iroi::clock::a2::observe_team_admission(
        request,
        state,
        actor_index,
        command_index,
        metadata,
        queue,
        sequence,
    )
}

pub(crate) fn combat_modifiers(
    request: &GameScenarioRequest,
    state: &GameSimulatorState,
    target_count: usize,
    packet: Option<&crate::simulation::metadata::PacketMetadata>,
    mut modifiers: HitModifiers,
) -> Result<HitModifiers, String> {
    for (source_index, (source_config, source_actor)) in
        request.actors.iter().zip(&state.actors).enumerate()
    {
        modifiers = crate::characters::team::modifiers(
            &RecipientContext {
                source_index,
                source_config,
                source_actor,
                team_actors: &state.actors,
                time_us: state.current_time_us,
                target_count,
                packet,
            },
            modifiers,
        )?;
    }
    Ok(modifiers)
}

#[inline]
pub(crate) fn modifiers(
    ctx: &RecipientContext<'_>,
    value: HitModifiers,
) -> Result<HitModifiers, String> {
    // Blackbird's R6 carrier remains active while its source is in the party.
    if ctx.source_actor.hp == 0
        && !matches!(
            ctx.source_actor.character,
            crate::characters::RuntimeState::Blackbird(_)
        )
    {
        return Ok(value);
    }
    let value = crate::registry::recipient_modifiers(ctx, value)?;
    super::exe::passives::ally_modifiers(ctx, value)
}

pub(crate) fn on_target_defeated(
    request: &crate::simulation::GameScenarioRequest,
    state: &mut crate::simulation::state::GameSimulatorState,
    target_index: usize,
    trace: &mut crate::simulation::GameTrace,
) -> Result<(), String> {
    crate::characters::daffodil::insight::clear_target(
        &mut state.buffs,
        target_index,
        state.actors.len(),
    );
    crate::characters::daffodil::discord::clear_target(state, target_index);
    on_target_recovered(state, target_index);
    crate::characters::hotori::timepiece::on_team_target_defeated(
        request,
        state,
        target_index,
        trace,
    )
}

pub(crate) use super::daffodil::broken::{
    clear as on_target_recovered, extend as on_broken_extended, start as on_target_broken,
};
