//! Settlement after the weapon has admitted a trigger and captured its inputs.
use crate::runtime_api::CallbackContext;
use crate::simulation::state::TimedBuffDeclaration;
use crate::simulation::{ExactFraction, GameEventPayload, GameEventReceipt};
use ntesim_core::buffs::dispatch::{BuffRecipient, BuffStackingScope};
use ntesim_core::formula::Ratio;

pub(super) fn reserve_cooldown(
    ready: &mut u64,
    now: u64,
    duration: u64,
    error: &str,
) -> Result<bool, String> {
    if now < *ready {
        return Ok(false);
    }
    *ready = now.checked_add(duration).ok_or(error)?;
    Ok(true)
}

pub(super) fn defeat_heal(
    ctx: &CallbackContext<'_>,
    actor_index: usize,
    ratio: Ratio,
) -> Result<ExactFraction, String> {
    let actor = &ctx.state.actors[actor_index];
    let hp_max = crate::simulation::state::effective_hp_max(
        &ctx.state.buffs,
        actor.hp_max_base,
        &actor.hp_max_static_bonus,
        actor_index,
        actor.hp_max,
    )?;
    ExactFraction::new(hp_max.into(), 1)?.mul(ExactFraction::from_ratio(ratio)?)
}

pub(super) fn settle_heal(
    ctx: &mut CallbackContext<'_>,
    actor_index: usize,
    target_index: usize,
    base_heal: ExactFraction,
    event_kind: &str,
    missing: &str,
) -> Result<(), String> {
    ctx.state.max_proc_depth_reached = ctx.state.max_proc_depth_reached.max(1);
    let before = ctx.state.actors.get(actor_index).ok_or(missing)?.hp;
    let payload = if before == 0 {
        let gross = base_heal.round_u64()?;
        GameEventPayload {
            target_index: Some(target_index),
            gross: Some(gross),
            applied: Some(0),
            overflow: Some(gross),
            reason: Some("dead_wearer".into()),
            ..Default::default()
        }
    } else {
        let settlement = ctx.settle_healing(actor_index, actor_index, base_heal)?;
        GameEventPayload {
            target_index: Some(target_index),
            gross: Some(settlement.gross),
            applied: Some(settlement.applied),
            overflow: Some(settlement.excess),
            hp_before: Some(before),
            hp_after: Some(settlement.after_hp),
            ..Default::default()
        }
    };
    trace_self(ctx, actor_index, event_kind, payload);
    Ok(())
}

fn trace_self(ctx: &mut CallbackContext<'_>, owner: usize, kind: &str, payload: GameEventPayload) {
    ctx.trace.detail(|| GameEventReceipt {
        time_us: ctx.state.current_time_us,
        phase: "ProcCallback".into(),
        event_kind: kind.into(),
        active_actor: ctx.state.active_actor_index,
        hit_index: None,
        from_actor: Some(owner),
        to_actor: Some(owner),
        energy_change: None,
        energy_fanout: None,
        data: Some(payload),
    });
}

pub(super) struct StackBuff {
    pub id: &'static str,
    pub source: &'static str,
    pub cap: u32,
    pub stat: &'static str,
    pub overflow: &'static str,
}

impl StackBuff {
    pub(super) fn apply(
        &self,
        ctx: &mut CallbackContext<'_>,
        owner: usize,
        amount: Ratio,
        duration_us: u64,
    ) -> Result<(ExactFraction, u64), String> {
        let state = &mut *ctx.state;
        state.max_proc_depth_reached = state.max_proc_depth_reached.max(1);
        let bonus = ExactFraction::from_ratio(amount)?;
        let mut declaration = TimedBuffDeclaration::reset(
            self.id,
            self.source,
            BuffRecipient::SpecificActor(owner),
            duration_us,
            BuffStackingScope::PerSource,
            std::collections::BTreeMap::from([(self.stat.into(), bonus)]),
        );
        declaration.max_stacks = self.cap;
        state.apply_buff(owner, declaration)?;
        let deadline = state
            .current_time_us
            .checked_add(duration_us)
            .ok_or(self.overflow)?;
        crate::runtime_api::schedule_buff_expiry(
            ctx.queue,
            ctx.sequence,
            ctx.request.absolute_limit_us,
            deadline,
        )?;
        Ok((bonus, deadline))
    }

    pub(super) fn apply_crit_stack(
        &self,
        ctx: &mut CallbackContext<'_>,
        owner: usize,
        amount: Ratio,
        duration_us: u64,
        kind: &str,
    ) -> Result<(), String> {
        let (_, deadline) = self.apply(ctx, owner, amount, duration_us)?;
        let stacks = ctx
            .state
            .buffs
            .instances()
            .iter()
            .filter(|b| b.id == self.id && b.source == self.source && b.owner_actor == owner)
            .map(|b| b.stacks)
            .sum();
        trace_self(
            ctx,
            owner,
            kind,
            GameEventPayload {
                stacks: Some(stacks),
                expires_at_us: Some(deadline),
                ..Default::default()
            },
        );
        Ok(())
    }
}
