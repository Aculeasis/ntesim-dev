//! Tempered Glass Judgment. Settlement assumptions are on the Nightmare card.
use crate::callbacks::ContentEvent;
use crate::execution::CausalPriority;
use crate::runtime_api::CallbackContext;
use crate::simulation::{ExactFraction as F, GameActorCombatTransitionReceipt, GameHpStatCause};

// DT_LacrimosaEffectFigure: Lv5ReduceMaxHPRatio, Lv5Recover and Lv5Period.
const REDUCTION: u128 = 2;
const RECOVER: F = F {
    numerator: 3,
    denominator: 200,
};
const PERIOD_US: u64 = 3_000_000;

#[derive(Clone, Debug, Default)]
pub(super) struct Recovery {
    pub(super) damage: u128,
    start_world_us: u64,
    out_of_combat: bool,
}

pub(super) fn observe(
    ctx: &mut CallbackContext<'_>,
    hit: &crate::simulation::hit_history::SettledHit,
) -> Result<(), String> {
    let owner = hit.actor_index;
    let target = hit.target_index;
    let damage = hit.rounded_damage;
    if damage == 0
        || !ctx.request.actors[owner].awakening.has_effect(5)
        || ctx.state.actors[owner].hp == 0
    {
        return Ok(());
    }
    let actor = &ctx.state.actors[owner];
    if super::dot::attached_dot_stacks(actor, target, ctx.state.current_time_us) == 0 {
        return Ok(());
    }
    let recovery = &mut ctx.state.actors[owner].character.lacrimosa_mut()?.a5;
    if recovery.out_of_combat {
        return Ok(());
    }

    // Only schedule nonempty windows. Hits at the deadline precede recovery.
    let first = recovery.damage == 0;
    recovery.damage = recovery
        .damage
        .checked_add(u128::from(damage))
        .ok_or("Lacrimosa A5 damage overflow")?;
    if first {
        let elapsed = ctx.state.mode_clock.relative_us() - recovery.start_world_us;
        let delay = (PERIOD_US - elapsed % PERIOD_US) % PERIOD_US;
        let due = ctx
            .state
            .current_time_us
            .checked_add(delay)
            .ok_or("Lacrimosa A5 deadline overflow")?;
        ctx.enqueue_content(
            due,
            CausalPriority::ProcCallback,
            ContentEvent::LacrimosaRecovery { actor_index: owner },
        )?;
    }
    if ctx.state.targets[target].hp_current > 0 {
        ctx.reduce_target_max_hp(
            owner,
            target,
            F::new(u128::from(damage) * REDUCTION, 1)?,
            GameHpStatCause::Nightmare,
        )?;
    }
    Ok(())
}

pub(crate) fn recover(ctx: &mut CallbackContext<'_>, owner: usize) -> Result<(), String> {
    let actor = &mut ctx.state.actors[owner];
    let damage = std::mem::take(&mut actor.character.lacrimosa_mut()?.a5.damage);
    if damage == 0 || actor.hp == 0 {
        return Ok(());
    }
    // BP_LacrimosaCureLevel5Execution applies FCeil before healing modifiers.
    let raw = F::new(damage, 1)?.mul(RECOVER)?;
    let base = F::new(raw.numerator.div_ceil(raw.denominator), 1)?;
    let heal = ctx.settle_healing(owner, owner, base)?;
    crate::gear::on_healing(ctx, owner, owner, heal.gross)
}

pub(crate) fn transition(
    ctx: &mut CallbackContext<'_>,
    owner: usize,
    event: usize,
) -> Result<GameActorCombatTransitionReceipt, String> {
    let leaving = ctx.request.combat_transition_events[event].leaving;
    let actor = &mut ctx.state.actors[owner];
    if actor.hp == 0 || actor.character.lacrimosa()?.a5.out_of_combat == leaving {
        return Err(
            "Lacrimosa combat transition requires a living actor and alternating state".into(),
        );
    }
    actor.character.lacrimosa_mut()?.a5 = Recovery {
        out_of_combat: leaving,
        start_world_us: ctx.state.mode_clock.relative_us(),
        damage: 0,
    };
    if leaving {
        ctx.queue.retain_raw(|_, e| !matches!(e.data,
            crate::simulation::events::GameEventData::Content(ContentEvent::LacrimosaRecovery {actor_index}) if actor_index == owner));
        ctx.restore_target_max_hp(owner)?;
    }
    Ok(GameActorCombatTransitionReceipt {
        event_index: event,
        actor_index: owner,
        time_us: ctx.state.current_time_us,
        leaving,
        malice_granted: F::default(),
        leave_grant_due_us: None,
        resource_deposits: Default::default(),
    })
}
