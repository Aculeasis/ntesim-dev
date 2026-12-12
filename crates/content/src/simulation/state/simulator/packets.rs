use super::*;

impl GameSimulatorState {
    pub(crate) fn intern_evidence(
        &mut self,
        evidence: &ntesim_data::native_action_metadata::NativeEvidence,
    ) -> usize {
        if let Some(index) = self
            .evidence_catalog
            .iter()
            .position(|item| item == evidence)
        {
            return index;
        }
        let index = self.evidence_catalog.len();
        Arc::make_mut(&mut self.evidence_catalog).push(evidence.clone());
        index
    }

    pub(crate) fn intern_provenance(
        &mut self,
        provenance: &crate::simulation::metadata::MetadataProvenance,
    ) -> Result<crate::simulation::metadata::NormalizedMetadataProvenance, String> {
        match provenance {
            crate::simulation::metadata::MetadataProvenance::Native { evidence } => Ok(
                crate::simulation::metadata::NormalizedMetadataProvenance::Native {
                    evidence_id: self.intern_evidence(evidence),
                },
            ),
            crate::simulation::metadata::MetadataProvenance::Modeled => {
                Ok(crate::simulation::metadata::NormalizedMetadataProvenance::Modeled)
            }
        }
    }

    pub(crate) fn intern_action_packet_metadata(
        &mut self,
        metadata: &crate::simulation::metadata::SharedPacketMetadata,
    ) -> Result<usize, String> {
        use crate::simulation::metadata::{
            NormalizedActionMetadata, NormalizedActionPacketBinding,
            NormalizedActionPacketMetadata, NormalizedPacketMetadata,
        };
        let hash = ntesim_core::fast_hash::FxBuildHasher.hash_one((
            &metadata.action.ability_id,
            &metadata.packet.damage_effect_id,
        ));
        if let Some((_, index)) = self.packet_metadata_ids.get(&hash).and_then(|entries| {
            entries.iter().find(|(key, _)| {
                Arc::ptr_eq(key, metadata)
                    || (key.action == metadata.action
                        && key.packet == metadata.packet
                        && key.binding.kind == metadata.binding.kind
                        && key.binding.initiating_ability_id
                            == metadata.binding.initiating_ability_id
                        && key.binding.packet_ga_name == metadata.binding.packet_ga_name
                        && key.binding.provenance == metadata.binding.provenance)
            })
        }) {
            return Ok(*index);
        }
        if !self.record_detail {
            let index = self.compact_packets.len();
            Arc::make_mut(&mut self.compact_packets).push(metadata.clone());
            Arc::make_mut(&mut self.packet_metadata_ids)
                .entry(hash)
                .or_default()
                .push((metadata.clone(), index));
            return Ok(index);
        }
        let action = NormalizedActionMetadata {
            categories: metadata.action.categories.clone(),
            gameplay_tags: metadata.action.gameplay_tags.clone(),
            ability_id: metadata.action.ability_id.clone(),
            native_ability_index: metadata.action.native_ability_index,
            input_role: metadata.action.input_role,
            input_role_provenance: metadata
                .action
                .input_role_provenance
                .as_ref()
                .map(|p| self.intern_provenance(p))
                .transpose()?,
            primary_slot: metadata.action.primary_slot,
            source_evidence_id: metadata
                .action
                .source_evidence
                .as_ref()
                .map(|e| self.intern_evidence(e)),
            identity_evidence_id: metadata
                .action
                .identity_evidence
                .as_ref()
                .map(|e| self.intern_evidence(e)),
            provenance: self.intern_provenance(&metadata.action.provenance)?,
        };
        let packet = NormalizedPacketMetadata {
            damage_effect_id: metadata.packet.damage_effect_id.clone(),
            native_ga_name: metadata.packet.native_ga_name.clone(),
            native_damage_type_ex: metadata.packet.native_damage_type_ex.clone(),
            native_damage_source_category: metadata.packet.native_damage_source_category.clone(),
            damage_kind: metadata.packet.damage_kind,
            element: metadata.packet.element.clone(),
            fixed_crit_rate: metadata.packet.fixed_crit_rate,
            fixed_crit_rate_provenance: metadata
                .packet
                .fixed_crit_rate_provenance
                .as_ref()
                .map(|p| self.intern_provenance(p))
                .transpose()?,
            unbal_value: metadata.packet.unbal_value,
            unbal_value_provenance: metadata
                .packet
                .unbal_value_provenance
                .as_ref()
                .map(|p| self.intern_provenance(p))
                .transpose()?,
            semantic_tags: metadata.packet.semantic_tags.clone(),
            semantic_provenance: metadata
                .packet
                .semantic_provenance
                .as_ref()
                .map(|p| self.intern_provenance(p))
                .transpose()?,
            source_evidence_id: metadata
                .packet
                .source_evidence
                .as_ref()
                .map(|e| self.intern_evidence(e)),
            provenance: self.intern_provenance(&metadata.packet.provenance)?,
            packet_kind: metadata.packet.packet_kind,
        };
        let binding = NormalizedActionPacketBinding {
            kind: metadata.binding.kind.clone(),
            initiating_ability_id: metadata.binding.initiating_ability_id.clone(),
            packet_ga_name: metadata.binding.packet_ga_name.clone(),
            provenance: metadata
                .binding
                .provenance
                .as_ref()
                .map(|p| self.intern_provenance(p))
                .transpose()?,
        };
        let normalized = NormalizedActionPacketMetadata {
            action,
            packet,
            binding,
        };
        let metadata_id = if let Some(index) = self
            .metadata_catalog
            .iter()
            .position(|existing| existing == &normalized)
        {
            index
        } else {
            let index = self.metadata_catalog.len();
            Arc::make_mut(&mut self.metadata_catalog).push(normalized);
            index
        };
        const MAX_PACKET_LOOKUPS: usize = 512;
        if self.metadata_catalog.len() <= MAX_PACKET_LOOKUPS {
            // Hold the original allocation so repeated deliveries can use
            // pointer identity. Structural lookup ignores the per-cast group.
            Arc::make_mut(&mut self.packet_metadata_ids)
                .entry(hash)
                .or_default()
                .push((metadata.clone(), metadata_id));
        }
        Ok(metadata_id)
    }

    pub(crate) fn hit_packet(&self, id: usize) -> Option<HitPacketView<'_>> {
        if self.record_detail {
            self.metadata_catalog.get(id).map(|metadata| HitPacketView {
                effect: &metadata.packet.damage_effect_id,
                tags: &metadata.packet.semantic_tags,
                role: metadata.action.input_role,
                element: metadata.packet.element.as_ref(),
            })
        } else {
            self.compact_packets.get(id).map(|metadata| HitPacketView {
                effect: &metadata.packet.damage_effect_id,
                tags: &metadata.packet.semantic_tags,
                role: metadata.action.input_role,
                element: metadata.packet.element.as_ref(),
            })
        }
    }
}
