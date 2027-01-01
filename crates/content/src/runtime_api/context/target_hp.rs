use super::CallbackContext;
use crate::simulation::{
    ExactFraction as F, GameHpStatCause as Cause, GameHpStatRecipient, GameStructuralHpChange,
};

impl CallbackContext<'_> {
    /// Keep the fractional remainder until the combined cap is displayed or used.
    pub(crate) fn target_reduction_room(&self, index: usize) -> Result<F, String> {
        let room = F::new((self.request.targets[index].hp_max - 1).into(), 1)?;
        self.state.targets[index]
            .hp_reductions
            .values()
            .try_fold(room, |remaining, reduction| remaining.sub(*reduction))
    }

    pub(crate) fn reduce_target_max_hp(
        &mut self,
        owner: usize,
        index: usize,
        amount: F,
        cause: Cause,
    ) -> Result<(), String> {
        let room = self.target_reduction_room(index)?;
        let accepted = if amount.try_cmp(room).map_err(String::from)?.is_gt() {
            room
        } else {
            amount
        };
        if accepted.is_zero() {
            return Ok(());
        }
        let entry = self.state.targets[index]
            .hp_reductions
            .entry(owner)
            .or_default();
        *entry = entry.add(accepted)?;
        self.settle_target_cap(owner, index, cause)
    }

    pub(crate) fn restore_target_max_hp(&mut self, owner: usize) -> Result<(), String> {
        for index in 0..self.state.targets.len() {
            if self.state.targets[index]
                .hp_reductions
                .remove(&owner)
                .is_some()
            {
                self.settle_target_cap(owner, index, Cause::CombatExit)?;
            }
        }
        Ok(())
    }

    fn settle_target_cap(
        &mut self,
        owner: usize,
        index: usize,
        cause: Cause,
    ) -> Result<(), String> {
        let after = self
            .target_reduction_room(index)?
            .add(F::new(1, 1)?)?
            .round_u64()?;
        let target = &mut self.state.targets[index];
        let before = target.hp_max;
        if before == after {
            return Ok(());
        }
        let hp_before = target.hp_current;
        target.hp_current = cause.target_hp(hp_before, before, after)?;
        target.hp_max = after;
        target.group_damage_limit = target
            .group_damage_limit
            .min(after.saturating_sub(self.request.targets[index].hp_max / 2));
        if self.state.record_detail {
            self.state
                .structural_hp_changes
                .push(GameStructuralHpChange {
                    time_us: self.state.current_time_us,
                    source_actor_index: owner,
                    recipient: GameHpStatRecipient::Target(index),
                    cause,
                    max_hp_before: before,
                    max_hp_after: after,
                    hp_before,
                    hp_after: target.hp_current,
                });
        }
        Ok(())
    }
}
