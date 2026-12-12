use crate::runtime_api::CallbackContext;
use crate::simulation::ExactFraction;
use crate::simulation::state::TimedBuffDeclaration;
use ntesim_core::buffs::dispatch::{BuffRecipient, BuffStackingScope, RefreshPolicy};
use ntesim_core::formula::Ratio;

pub(super) struct IndependentStacks {
    pub id: &'static str,
    pub source: &'static str,
    pub stat: &'static str,
    pub overflow: &'static str,
}

impl IndependentStacks {
    pub fn grant(
        &self,
        ctx: &mut CallbackContext<'_>,
        actor_index: usize,
        amount: Ratio,
        duration_us: u64,
        max_stacks: u32,
        count: u32,
    ) -> Result<u32, String> {
        let state = &mut *ctx.state;
        let mut declaration = TimedBuffDeclaration::reset(
            self.id,
            self.source,
            BuffRecipient::SelfActor,
            duration_us,
            BuffStackingScope::PerSource,
            std::collections::BTreeMap::from([(
                self.stat.into(),
                ExactFraction::from_ratio(amount)?,
            )]),
        );
        declaration.refresh_policy = RefreshPolicy::IndependentReplaceEarliest;
        declaration.max_stacks = max_stacks;
        for _ in 1..count {
            state.apply_buff(actor_index, declaration.clone())?;
        }
        if count > 0 {
            state.apply_buff(actor_index, declaration)?;
        }
        state.max_proc_depth_reached = state.max_proc_depth_reached.max(1);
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
        Ok(state
            .buffs
            .instances()
            .iter()
            .filter(|buff| buff.id == self.id && buff.owner_actor == actor_index)
            .map(|buff| buff.stacks)
            .sum())
    }
}
