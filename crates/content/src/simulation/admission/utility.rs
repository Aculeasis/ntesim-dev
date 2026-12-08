//! Retain the authored input and nominal packet template, marking its selected
//! non-damaging replacement before ordinary cast observers can run.
use super::*;

pub(super) fn select(
    request: &super::super::GameScenarioRequest,
    cmd: &mut AdmittedInvocation,
    prepared: &super::super::metadata::ActionPacketMetadata,
    utility: crate::runtime_api::UtilityInvocation,
) -> Result<super::super::metadata::ActionPacketMetadata, String> {
    use super::super::metadata::{ActionCategory, InputActionRole, MetadataProvenance};
    utility.validate(request)?;
    cmd.energy_cost = 0;
    cmd.cooldown_us = 0;
    cmd.recovery_us = utility.recovery_us;
    cmd.utility = Some(utility);
    let mut metadata = prepared.clone();
    let provenance = MetadataProvenance::AcceptedModelHypothesis {
        id: utility.model.as_str().into(),
        description: utility.model.description().into(),
    };
    let action = metadata.action_mut();
    action.categories = std::collections::BTreeSet::from([ActionCategory::Other]);
    action.gameplay_tags.clear();
    action.primary_slot = None;
    action.input_role = Some(InputActionRole::Other);
    action.input_role_provenance = Some(provenance.clone());
    action.provenance = provenance;
    Ok(metadata)
}
