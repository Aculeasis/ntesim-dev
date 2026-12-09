use super::Trial;
use crate::dsl::SourceLocation;
use crate::simulation::{GameTimeContext, GameTimeContextKind, GameTimeSource};

impl Trial<'_> {
    pub(super) fn advance_input_delay(
        &mut self,
        configured_delay_us: u64,
        loc: &SourceLocation,
    ) -> Result<bool, String> {
        let local = std::mem::take(&mut self.pending_delay_us);
        let scenario = if self.has_player_input {
            configured_delay_us
        } else {
            0
        };
        self.has_player_input = true;
        let duration = local
            .checked_add(scenario)
            .ok_or("Input delay exceeds the supported time range.")?;
        if duration == 0 {
            return Ok(true);
        }
        let deadline = self
            .execution
            .state
            .current_time_us
            .checked_add(duration)
            .ok_or("Input delay exceeds the supported time range.")?;
        let context = self.begin_time_context(GameTimeContextKind::InputDelay, loc);
        let result = self.settle_input_delay(deadline);
        self.end_time_context(context);
        result
    }

    fn settle_input_delay(&mut self, deadline: u64) -> Result<bool, String> {
        self.advance(deadline)?;
        while self.execution.success
            && self.execution.execution_completed
            && !self.victory()
            && !self.time_completed()
        {
            let now = self.execution.state.current_time_us;
            let release =
                crate::simulation::pause::player_input_deadline(&self.execution.state, now)?;
            if release <= now {
                return Ok(true);
            }
            let next = self
                .execution
                .queue
                .peek()
                .map_or(release, |event| event.time_us.max(now).min(release));
            self.advance(next)?;
        }
        Ok(false)
    }

    pub(super) fn begin_time_context(
        &mut self,
        context: GameTimeContextKind,
        loc: &SourceLocation,
    ) -> usize {
        let contexts = &mut self.request.input_time_contexts;
        if !self.execution.state.record_detail && contexts.len() > 1 {
            // Victory stopping needs the last nonempty context after source exhaustion.
            contexts.drain(..contexts.len() - 1);
        }
        let index = contexts.len();
        self.request.input_time_contexts.push(GameTimeContext {
            start_us: self.execution.state.current_time_us,
            end_us: self.request.absolute_limit_us,
            actor_index: self.execution.state.active_actor_index,
            source: GameTimeSource {
                occurrence_index: self
                    .current_occurrence
                    .as_ref()
                    .expect("current occurrence")
                    .index,
                loc: loc.clone(),
            },
            context,
        });
        index
    }

    pub(super) fn end_time_context(&mut self, index: usize) {
        self.request.input_time_contexts[index].end_us = self.execution.state.current_time_us;
        if self.request.input_time_contexts[index].start_us == self.execution.state.current_time_us
        {
            self.request.input_time_contexts.pop();
        }
    }
}
