use crate::runtime_api::NormalActionOverride;
use crate::simulation::{
    GameActorConfig, GameScenarioRequest, NativeScalingStat,
    metadata::{ActionCategory, ActionPacketMetadata, MetadataProvenance, PrimaryActionSlot},
};

pub(super) struct SelectedNormal {
    pub(super) metadata: ActionPacketMetadata,
    pub(super) coordinate: usize,
    pub(super) rate: crate::formula::Ratio,
    pub(super) scaling: NativeScalingStat,
    pub(super) timing: Option<(u64, u64)>,
}

pub(super) fn select(
    request: &GameScenarioRequest,
    config: &GameActorConfig,
    actor: &crate::simulation::state::ActorRuntime,
    replacement: Option<NormalActionOverride>,
    ability: &str,
    coordinate: usize,
    prepared: &ActionPacketMetadata,
) -> Result<Option<SelectedNormal>, String> {
    if prepared.action.primary_slot != Some(PrimaryActionSlot::Normal) {
        return Ok(None);
    }
    let Some(NormalActionOverride {
        packet,
        role,
        timing,
        ..
    }) = replacement
    else {
        return Ok(None);
    };
    let coordinate = actor
        .character
        .kit()
        .and_then(|kit| kit.normal_replacement_coordinate(actor, packet))
        .unwrap_or(coordinate);
    let (rate, scaling) =
        super::super::inputs::coefficient(request, config, ability, packet, coordinate)?;
    let mut metadata = crate::simulation::metadata::resolve_requested_action_packet(
        &request.content_id,
        ntesim_data::skill_levels::frozen::tables(),
        &config.character_id,
        ability,
        packet,
        None,
    )?;
    if let Some(role) = role {
        let action = metadata.action_mut();
        action.input_role = Some(role);
        action.primary_slot = PrimaryActionSlot::from_input_role(role);
        action.categories = std::collections::BTreeSet::from([ActionCategory::Other]);
        action.gameplay_tags.clear();
        action.input_role_provenance = Some(MetadataProvenance::Modeled);
    }
    Ok(Some(SelectedNormal {
        metadata,
        coordinate,
        rate,
        scaling,
        timing,
    }))
}
