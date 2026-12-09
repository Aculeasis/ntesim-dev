//! Explicit combat state selects the next Authority duration, never a refresh.
use crate::runtime_api::CallbackContext;
use crate::simulation::{ExactFraction, GameActorCombatTransitionReceipt};

pub(crate) fn transition(
    ctx: &mut CallbackContext<'_>,
    owner: usize,
    event: usize,
) -> Result<GameActorCombatTransitionReceipt, String> {
    let leaving = ctx.request.combat_transition_events[event].leaving;
    let actor = &mut ctx.state.actors[owner];
    if actor.hp == 0 || actor.character.nanally_mut()?.out_of_combat == leaving {
        return Err(
            "Nanally combat transition requires a living actor and alternating state".into(),
        );
    }
    let state = actor.character.nanally_mut()?;
    state.out_of_combat = leaving;
    if leaving {
        super::callback::clear_a5_buff(ctx.state, owner);
    }
    Ok(GameActorCombatTransitionReceipt {
        event_index: event,
        actor_index: owner,
        time_us: ctx.state.current_time_us,
        leaving,
        malice_granted: ExactFraction::new(0, 1)?,
        leave_grant_due_us: None,
        resource_deposits: Default::default(),
    })
}
