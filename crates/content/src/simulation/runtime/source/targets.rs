use super::{GameActionCommand, SourceLocation, Trial, Value};

impl Trial<'_> {
    pub(super) fn target_gauge(
        &mut self,
        target: &crate::dsl::Expression,
        gauge: Option<&Value>,
        loc: &SourceLocation,
    ) -> Result<(), String> {
        let target_index =
            crate::dsl::action_parameters::target(target, self.request.targets.len())?;
        let (numerator, denominator) = gauge
            .map(|value| value.number()?.to_safe_ratio())
            .transpose()?
            .unwrap_or((0, 1));
        let command = GameActionCommand::TargetGauge {
            timestamp_us: self.execution.state.current_time_us,
            target_index,
            gauge: crate::formula::Ratio {
                numerator,
                denominator,
            },
        };
        self.immediate_command(command, loc)
    }
}
