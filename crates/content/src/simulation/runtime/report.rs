use crate::simulation::GameScenarioReport;
use serde::Serialize;
use serde_json::{Value, value::RawValue};

pub(super) fn source_quality(
    request: &crate::simulation::GameScenarioRequest,
) -> ntesim_contracts::Quality {
    use ntesim_contracts::Quality;
    if request.action_admission_order
        != crate::simulation::GameActionAdmissionOrder::AfterSettledEvents
        || !request.uses_source_timing()
    {
        return Quality::Incomplete;
    }
    if !request.action_metadata.is_empty() {
        return Quality::Research;
    }
    Quality::Modeled
}

pub struct BorrowedGameScenarioReport<'a> {
    pub(super) report: GameScenarioReport,
    pub(super) talents: &'a [Value],
    pub(super) serialized_talents: &'a RawValue,
}

impl BorrowedGameScenarioReport<'_> {
    pub fn into_owned(mut self) -> GameScenarioReport {
        self.report.talent_projection_receipts = self.talents.to_vec();
        self.report
    }
}

impl Serialize for BorrowedGameScenarioReport<'_> {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        #[derive(Serialize)]
        struct FullReport<'a> {
            #[serde(flatten)]
            report: &'a GameScenarioReport,
            #[serde(skip_serializing_if = "Option::is_none")]
            talent_projection_receipts: Option<&'a RawValue>,
        }
        FullReport {
            report: &self.report,
            talent_projection_receipts: (!self.talents.is_empty())
                .then_some(self.serialized_talents),
        }
        .serialize(serializer)
    }
}
