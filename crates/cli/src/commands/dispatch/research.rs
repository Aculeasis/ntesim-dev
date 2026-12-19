use crate::commands::definition::{CliCommand, tabular_completion};
use crate::reports::*;
use serde_json::Value;
use std::path::Path;

pub(crate) fn dispatch_research(cmd: &CliCommand<'_>) -> Result<Option<(Value, bool)>, String> {
    match cmd {
        CliCommand::RecommendedGear => {
            let csv = ntesim_data::research_inputs::RECOMMENDED_GEAR_CSV.as_bytes();
            Ok(Some((published_gear_report(csv)?, true)))
        }
        CliCommand::Compositions { variants_csv } => Ok(Some((
            composition_enumeration_report(variants_csv.map(Path::new))?,
            true,
        ))),
        CliCommand::VerifyTabular { fixture_path } => {
            tabular_completion(verify_tabular_report(fixture_path.map(Path::new))?).map(Some)
        }
        _ => Ok(None),
    }
}
