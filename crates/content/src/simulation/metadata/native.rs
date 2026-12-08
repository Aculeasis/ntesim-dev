use super::*;
use std::hash::BuildHasher;
use std::sync::{Arc, LazyLock, RwLock};

type PacketByIdCoords<'a> = (&'a str, &'a str);

struct PacketByIdKey {
    content_id: String,
    damage_effect_id: String,
    assumptions: AssumptionDeps,
}

#[derive(Default)]
struct PacketByIdCache {
    entries: ntesim_core::FastHashMap<u64, Vec<(PacketByIdKey, (PacketMetadata, Option<String>))>>,
    count: usize,
}

impl PacketByIdCache {
    fn get(
        &self,
        hash: u64,
        coords: PacketByIdCoords<'_>,
        assumptions: &BTreeMap<String, String>,
    ) -> Option<&(PacketMetadata, Option<String>)> {
        self.entries.get(&hash)?.iter().find_map(|(k, v)| {
            ((k.content_id.as_str(), k.damage_effect_id.as_str()) == coords
                && k.assumptions.matches(assumptions))
            .then_some(v)
        })
    }
}

static PACKET_BY_ID_CACHE: LazyLock<RwLock<PacketByIdCache>> = LazyLock::new(RwLock::default);

type PacketForActionCoords<'a> = (&'a str, &'a str, &'a str, &'a str);

struct PacketForActionKey {
    content_id: String,
    character_id: String,
    ability_id: String,
    damage_effect_id: String,
    assumptions: AssumptionDeps,
}

type BoundPacket = (Arc<PacketMetadata>, ActionPacketBinding);

#[derive(Default)]
struct PacketForActionCache {
    entries: ntesim_core::FastHashMap<u64, Vec<(PacketForActionKey, BoundPacket)>>,
    count: usize,
}

impl PacketForActionCache {
    fn get(
        &self,
        hash: u64,
        coords: PacketForActionCoords<'_>,
        assumptions: &BTreeMap<String, String>,
    ) -> Option<(&BoundPacket, &AssumptionDeps)> {
        self.entries.get(&hash)?.iter().find_map(|(k, v)| {
            ((
                k.content_id.as_str(),
                k.character_id.as_str(),
                k.ability_id.as_str(),
                k.damage_effect_id.as_str(),
            ) == coords
                && k.assumptions.matches(assumptions))
            .then_some((v, &k.assumptions))
        })
    }
}

static PACKET_FOR_ACTION_CACHE: LazyLock<RwLock<PacketForActionCache>> =
    LazyLock::new(RwLock::default);
const MAX_PACKET_CACHE_ENTRIES: usize = 4_096;

pub(crate) fn native_input_role(
    native: &NativeAbilityMetadata,
) -> Result<
    (
        InputActionRole,
        Option<PrimaryActionSlot>,
        MetadataProvenance,
    ),
    String,
> {
    let role =
        ntesim_data::native_action_metadata::resolve_primary_role(native.native_ability_index)?;
    let (input_role, primary_slot) = match role {
        ntesim_data::native_action_metadata::NativePrimaryRole::Normal => {
            (InputActionRole::Normal, Some(PrimaryActionSlot::Normal))
        }
        ntesim_data::native_action_metadata::NativePrimaryRole::RedirectSkill => (
            InputActionRole::RedirectSkill,
            Some(PrimaryActionSlot::Skill),
        ),
        ntesim_data::native_action_metadata::NativePrimaryRole::Ultimate => {
            (InputActionRole::Ultimate, Some(PrimaryActionSlot::Ultimate))
        }
        ntesim_data::native_action_metadata::NativePrimaryRole::Qte => (InputActionRole::Qte, None),
    };
    Ok((
        input_role,
        primary_slot,
        MetadataProvenance::AcceptedModelHypothesis {
            id: ntesim_data::native_action_metadata::PRIMARY_ROLE_MAPPING_HYPOTHESIS_ID.into(),
            description:
                ntesim_data::native_action_metadata::PRIMARY_ROLE_MAPPING_HYPOTHESIS_DESCRIPTION
                    .into(),
        },
    ))
}

pub fn resolve_action_metadata(native: &NativeAbilityMetadata) -> Result<ActionMetadata, String> {
    if native.row_state != RowState::Present {
        return Err(format!(
            "unsupported action metadata: {} has no DT_CharacterAbilityEffectConfig row",
            native.ability_id
        ));
    }
    if native.tag_state != FieldState::Present {
        return Err(format!(
            "unsupported action metadata: {} has no configured AbilityGameplayTag.TagName",
            native.ability_id
        ));
    }
    let mut categories = BTreeSet::new();
    let mut tags = Vec::new();
    for tag in &native.gameplay_tag_names {
        if tag.state != FieldState::Present {
            continue;
        }
        let value = tag.value.as_deref().ok_or_else(|| {
            format!(
                "unsupported action metadata: missing TagName at {}",
                tag.pointer
            )
        })?;
        tags.push(value.to_owned());
        if value != "None" {
            categories.insert(ActionCategory::from_native_tag(value)?);
        }
    }
    if categories.is_empty() {
        return Err(format!(
            "unsupported action metadata: {} has no native action category; an owner declaration is required",
            native.ability_id
        ));
    }
    let evidence = native
        .evidence
        .clone()
        .ok_or("native action metadata has no row evidence")?;
    let (input_role, primary_slot, input_role_provenance) = native_input_role(native)?;
    Ok(ActionMetadata {
        categories,
        gameplay_tags: tags,
        ability_id: native.ability_id.clone(),
        native_ability_index: native.native_ability_index,
        input_role: Some(input_role),
        input_role_provenance: Some(input_role_provenance),
        primary_slot,
        source_evidence: native.evidence.clone(),
        identity_evidence: Some(native.config_evidence.clone()),
        provenance: MetadataProvenance::Native { evidence },
    })
}

pub(crate) fn resolve_packet_metadata(
    native: &NativeDamageEffectMetadata,
    accepted_assumptions: &BTreeMap<String, String>,
) -> Result<PacketMetadata, String> {
    let mut tracked = TrackedAssumptions::new(accepted_assumptions);
    resolve_packet_metadata_tracked(native, &mut tracked)
}

pub(crate) fn resolve_packet_metadata_tracked(
    native: &NativeDamageEffectMetadata,
    accepted_assumptions: &mut TrackedAssumptions<'_>,
) -> Result<PacketMetadata, String> {
    if native.row_state != RowState::Present {
        return Err(format!(
            "unsupported packet metadata: {} has no DT_SkillDamageData row",
            native.effect_id
        ));
    }
    let raw = native.damage_type_ex.as_deref().ok_or_else(|| {
        format!(
            "unsupported packet metadata: {} has no string DamageTypeEX",
            native.effect_id
        )
    })?;
    let (fixed_crit_rate, fixed_crit_rate_provenance) =
        native_fixed_crit_rate_tracked(native, accepted_assumptions)?;
    let (unbal_value, unbal_value_provenance) = native_unbal_value(native)?;
    let (damage_kind, element, provenance) = match raw {
        "EExecutionDamageTypeEX::DAMAGE_TYPE_COSMOS" => (
            DamageKind::Elemental,
            Some(DamageElement::Cosmos),
            native_provenance(native)?,
        ),
        "EExecutionDamageTypeEX::DAMAGE_TYPE_NATURE" => (
            DamageKind::Elemental,
            Some(DamageElement::Nature),
            native_provenance(native)?,
        ),
        "EExecutionDamageTypeEX::DAMAGE_TYPE_CHAOS" => (
            DamageKind::Elemental,
            Some(DamageElement::Chaos),
            native_provenance(native)?,
        ),
        "EExecutionDamageTypeEX::DAMAGE_TYPE_INCANTATION" => (
            DamageKind::Elemental,
            Some(DamageElement::Incantation),
            native_provenance(native)?,
        ),
        "EExecutionDamageTypeEX::DAMAGE_TYPE_LAKSHANA" => (
            DamageKind::Elemental,
            Some(DamageElement::Lakshana),
            native_provenance(native)?,
        ),
        "EExecutionDamageTypeEX::DAMAGE_TYPE_PSYCHE" => (
            DamageKind::Elemental,
            Some(DamageElement::Psyche),
            native_provenance(native)?,
        ),
        "EExecutionDamageTypeEX::DAMAGE_TYPE_PSYCHICALLY" => {
            (DamageKind::Mental, None, native_provenance(native)?)
        }
        "EExecutionDamageTypeEX::DAMAGE_TYPE_TRUE" => {
            (DamageKind::True, None, native_provenance(native)?)
        }
        "EExecutionDamageTypeEX::DAMAGE_TYPE_NORMAL" => {
            let description = accepted_assumptions
                .get(NORMAL_PHYSICAL_HYPOTHESIS)
                .filter(|value| *value == NORMAL_PHYSICAL_DESCRIPTION)
                .ok_or_else(|| {
                    format!(
                        "unsupported packet metadata: {} uses DAMAGE_TYPE_NORMAL; accept model assumption {NORMAL_PHYSICAL_HYPOTHESIS} to model it as physical",
                        native.effect_id
                    )
                })?;
            (
                DamageKind::Elemental,
                Some(DamageElement::Physical),
                MetadataProvenance::AcceptedModelHypothesis {
                    id: NORMAL_PHYSICAL_HYPOTHESIS.into(),
                    description: description.clone(),
                },
            )
        }
        unsupported => {
            return Err(format!(
                "unsupported packet metadata: {} has unmodeled DamageTypeEX {unsupported}",
                native.effect_id
            ));
        }
    };
    let (semantic_tags, semantic_provenance) = if let Some(evidence) =
        ntesim_data::native_action_metadata::damage_summon_tag_evidence(native)?
    {
        (
            BTreeSet::from([crate::characters::packet_semantics::SUMMON_DAMAGE_TAG.into()]),
            Some(MetadataProvenance::Native { evidence }),
        )
    } else {
        owner_packet_semantics_tracked(&native.effect_id, accepted_assumptions)?
    };
    Ok(PacketMetadata {
        damage_effect_id: native.effect_id.clone(),
        native_ga_name: native.ga_name.clone(),
        native_damage_type_ex: raw.to_owned(),
        native_damage_source_category: native.damage_source_category.clone(),
        damage_kind,
        element,
        fixed_crit_rate,
        fixed_crit_rate_provenance,
        unbal_value,
        unbal_value_provenance,
        semantic_tags,
        semantic_provenance,
        source_evidence: native.evidence.clone(),
        provenance,
        packet_kind: PacketClassification::Standard,
    })
}

pub(super) fn native_unbal_value(
    native: &NativeDamageEffectMetadata,
) -> Result<(Option<ExactFraction>, Option<MetadataProvenance>), String> {
    let row = native
        .raw_row
        .as_ref()
        .ok_or_else(|| format!("native packet {} has no serialized row", native.effect_id))?;
    let Some(raw) = row.get("UnbalValue") else {
        return Ok((None, None));
    };
    let parsed = ntesim_data::native::parse_native_scalar(raw).map_err(|error| {
        format!(
            "native packet {} has invalid UnbalValue: {error}",
            native.effect_id
        )
    })?;
    let value = ExactFraction::new(parsed.numerator(), parsed.denominator())?;
    Ok((Some(value), Some(native_provenance(native)?)))
}

pub(super) fn native_fixed_crit_rate_tracked(
    native: &NativeDamageEffectMetadata,
    accepted_assumptions: &mut TrackedAssumptions<'_>,
) -> Result<(Option<ExactFraction>, Option<MetadataProvenance>), String> {
    let row = native
        .raw_row
        .as_ref()
        .ok_or_else(|| format!("native packet {} has no serialized row", native.effect_id))?;
    let raw = row.get("FixedCritRate").ok_or_else(|| {
        format!(
            "native packet {} is missing FixedCritRate",
            native.effect_id
        )
    })?;
    let parsed = ntesim_data::native::parse_native_scalar(raw).map_err(|error| {
        format!(
            "native packet {} has invalid FixedCritRate: {error}",
            native.effect_id
        )
    })?;
    let value = ExactFraction::new(parsed.numerator(), parsed.denominator())?;
    if value.numerator > value.denominator {
        return Err(format!(
            "native packet {} FixedCritRate is outside [0, 1]",
            native.effect_id
        ));
    }
    // Frozen 0.0 is the source's no-override sentinel. A fixed probability of
    // zero remains expressible by research metadata as Some(0/1).
    if value.numerator == 0 {
        return Ok((None, None));
    }
    if let Some((sentinel, rate, model)) = crate::registry::fixed_crit_encoding(&native.effect_id)
        && value == sentinel
        && accepted_assumptions.get(model.as_str()).map(String::as_str) == Some(model.description())
    {
        return Ok((
            Some(rate),
            Some(MetadataProvenance::AcceptedModelHypothesis {
                id: model.into(),
                description: model.description().into(),
            }),
        ));
    }
    if accepted_assumptions
        .get(FIXED_CRIT_PROBABILITY_HYPOTHESIS)
        .map(String::as_str)
        != Some(FIXED_CRIT_PROBABILITY_DESCRIPTION)
    {
        return Err(format!(
            "native packet {} has nonzero FixedCritRate; accept model assumption {FIXED_CRIT_PROBABILITY_HYPOTHESIS}",
            native.effect_id
        ));
    }
    Ok((
        Some(value),
        Some(MetadataProvenance::AcceptedModelHypothesis {
            id: FIXED_CRIT_PROBABILITY_HYPOTHESIS.into(),
            description: FIXED_CRIT_PROBABILITY_DESCRIPTION.into(),
        }),
    ))
}

fn native_provenance(native: &NativeDamageEffectMetadata) -> Result<MetadataProvenance, String> {
    Ok(MetadataProvenance::Native {
        evidence: native
            .evidence
            .clone()
            .ok_or("native damage metadata has no row evidence")?,
    })
}

#[cfg(test)]
pub(crate) fn resolve_native_action_packet(
    content_id: &str,
    tables: &BTreeMap<String, serde_json::Value>,
    character_id: &str,
    ability_id: &str,
    damage_effect_id: &str,
    accepted_assumptions: &BTreeMap<String, String>,
) -> Result<ActionPacketMetadata, String> {
    let ability = ntesim_data::native_action_metadata::resolve_ability(
        content_id,
        tables,
        character_id,
        ability_id,
    )?;
    let effect = ntesim_data::native_action_metadata::resolve_damage_effect(
        content_id,
        tables,
        damage_effect_id,
    )?;
    let action = resolve_action_metadata(&ability)?;
    let packet = resolve_packet_metadata(&effect, accepted_assumptions)?;
    let binding = resolve_action_packet_binding(
        character_id,
        &action.ability_id,
        damage_effect_id,
        &effect,
        None,
    )?;
    Ok(ActionPacketMetadata {
        action: action.into(),
        packet: packet.into(),
        binding,
    })
}

pub(crate) fn cached_packet_by_id(
    content_id: &str,
    tables: &BTreeMap<String, serde_json::Value>,
    damage_effect_id: &str,
    accepted_assumptions: &BTreeMap<String, String>,
) -> Result<(PacketMetadata, Option<String>), String> {
    if std::ptr::eq(tables, ntesim_data::skill_levels::frozen::tables()) {
        let coords = (content_id, damage_effect_id);
        let hash = ntesim_core::fast_hash::FxBuildHasher.hash_one(coords);
        if let Some(cached) = PACKET_BY_ID_CACHE
            .read()
            .ok()
            .and_then(|cache| cache.get(hash, coords, accepted_assumptions).cloned())
        {
            return Ok(cached);
        }
        let native = ntesim_data::native_action_metadata::resolve_damage_effect(
            content_id,
            tables,
            damage_effect_id,
        )?;
        let mut tracked = TrackedAssumptions::new(accepted_assumptions);
        let packet = resolve_packet_metadata_tracked(&native, &mut tracked)?;
        let deps = tracked.into_deps();
        let computed = (packet, native.ga_name);
        if let Ok(mut cache) = PACKET_BY_ID_CACHE.write() {
            if let Some(existing) = cache.get(hash, coords, accepted_assumptions) {
                return Ok(existing.clone());
            }
            if cache.count < MAX_PACKET_CACHE_ENTRIES {
                cache.entries.entry(hash).or_default().push((
                    PacketByIdKey {
                        content_id: content_id.to_owned(),
                        damage_effect_id: damage_effect_id.to_owned(),
                        assumptions: deps,
                    },
                    computed.clone(),
                ));
                cache.count += 1;
            }
        }
        return Ok(computed);
    }
    let native = ntesim_data::native_action_metadata::resolve_damage_effect(
        content_id,
        tables,
        damage_effect_id,
    )?;
    let packet = resolve_packet_metadata(&native, accepted_assumptions)?;
    Ok((packet, native.ga_name))
}

pub(crate) fn resolve_packet_for_action(
    content_id: &str,
    tables: &BTreeMap<String, serde_json::Value>,
    character_id: &str,
    action: &Arc<ActionMetadata>,
    damage_effect_id: &str,
    accepted_assumptions: &BTreeMap<String, String>,
) -> Result<ActionPacketMetadata, String> {
    let mut tracked = TrackedAssumptions::new(accepted_assumptions);
    resolve_packet_for_action_tracked(
        content_id,
        tables,
        character_id,
        action,
        damage_effect_id,
        &mut tracked,
    )
}

pub(crate) fn resolve_packet_for_action_tracked(
    content_id: &str,
    tables: &BTreeMap<String, serde_json::Value>,
    character_id: &str,
    action: &Arc<ActionMetadata>,
    damage_effect_id: &str,
    tracked: &mut TrackedAssumptions<'_>,
) -> Result<ActionPacketMetadata, String> {
    let accepted_assumptions = tracked.map();
    if std::ptr::eq(tables, ntesim_data::skill_levels::frozen::tables()) {
        let coords = (
            content_id,
            character_id,
            action.ability_id.as_str(),
            damage_effect_id,
        );
        let hash = ntesim_core::fast_hash::FxBuildHasher.hash_one(coords);
        if let Some(((packet, binding), deps)) =
            PACKET_FOR_ACTION_CACHE.read().ok().and_then(|cache| {
                cache
                    .get(hash, coords, accepted_assumptions)
                    .map(|(entry, deps)| (entry.clone(), deps.clone()))
            })
        {
            tracked.record_deps(&deps);
            return Ok(ActionPacketMetadata {
                action: action.clone(),
                packet,
                binding,
            });
        }
        let native = ntesim_data::native_action_metadata::resolve_damage_effect(
            content_id,
            tables,
            damage_effect_id,
        )?;
        let mut local_tracked = TrackedAssumptions::new(accepted_assumptions);
        let packet = Arc::new(resolve_packet_metadata_tracked(
            &native,
            &mut local_tracked,
        )?);
        let deps = local_tracked.into_deps();
        tracked.record_deps(&deps);
        let binding = resolve_action_packet_binding(
            character_id,
            &action.ability_id,
            damage_effect_id,
            &native,
            None,
        )?;
        if let Ok(mut cache) = PACKET_FOR_ACTION_CACHE.write() {
            if let Some(((existing_packet, existing_binding), existing_deps)) =
                cache.get(hash, coords, accepted_assumptions)
            {
                tracked.record_deps(existing_deps);
                return Ok(ActionPacketMetadata {
                    action: action.clone(),
                    packet: existing_packet.clone(),
                    binding: existing_binding.clone(),
                });
            }
            if cache.count < MAX_PACKET_CACHE_ENTRIES {
                cache.entries.entry(hash).or_default().push((
                    PacketForActionKey {
                        content_id: content_id.to_owned(),
                        character_id: character_id.to_owned(),
                        ability_id: action.ability_id.clone(),
                        damage_effect_id: damage_effect_id.to_owned(),
                        assumptions: deps,
                    },
                    (packet.clone(), binding.clone()),
                ));
                cache.count += 1;
            }
        }
        return Ok(ActionPacketMetadata {
            action: action.clone(),
            packet,
            binding,
        });
    }
    let native = ntesim_data::native_action_metadata::resolve_damage_effect(
        content_id,
        tables,
        damage_effect_id,
    )?;
    let packet = resolve_packet_metadata_tracked(&native, tracked)?;
    let binding = resolve_action_packet_binding(
        character_id,
        &action.ability_id,
        damage_effect_id,
        &native,
        None,
    )?;
    Ok(ActionPacketMetadata {
        action: action.clone(),
        packet: packet.into(),
        binding,
    })
}
