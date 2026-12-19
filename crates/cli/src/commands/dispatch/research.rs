use crate::commands::definition::CliCommand;
use crate::reports::*;
use serde_json::Value;

pub(crate) fn dispatch_research(cmd: &CliCommand) -> Result<Option<(Value, bool)>, String> {
    match cmd {
        CliCommand::RecommendedGear => {
            let csv = ntesim_data::research_inputs::RECOMMENDED_GEAR_CSV.as_bytes();
            Ok(Some((published_gear_report(csv)?, true)))
        }
        _ => Ok(None),
    }
}
