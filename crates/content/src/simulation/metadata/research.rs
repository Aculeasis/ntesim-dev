use super::native::native_unbal_value;
use super::*;
use std::hash::BuildHasher;
use std::sync::{Arc, LazyLock, RwLock};

type ActionPacketCoords<'a> = (&'a str, &'a str, &'a str, &'a str);

struct ActionPacketCacheKey {
    content_id: String,
    character_id: String,
    ability_id: String,
    damage_effect_id: String,
}

impl ActionPacketCacheKey {
    fn coordinates(&self) -> ActionPacketCoords<'_> {
        (
            &self.content_id,
            &self.character_id,
            &self.ability_id,
            &self.damage_effect_id,
        )
    }
}

#[derive(Default)]
struct ActionPacketCache {
    entries: ntesim_core::FastHashMap<u64, Vec<(ActionPacketCacheKey, ActionPacketMetadata)>>,
    count: usize,
}

impl ActionPacketCache {
    fn get(&self, hash: u64, coords: ActionPacketCoords<'_>) -> Option<&ActionPacketMetadata> {
        self.entries
            .get(&hash)?
            .iter()
            .find_map(|(key, value)| (key.coordinates() == coords).then_some(value))
    }
}

static ACTION_PACKET_CACHE: LazyLock<RwLock<ActionPacketCache>> = LazyLock::new(RwLock::default);
const MAX_CACHED_ACTION_PACKETS: usize = 4_096;

const CALLER_DECLARED_ACTION_SEMANTIC_TAGS: &[&str] = &[
    "ntesim.trigger.parry_attack",
    crate::weapons::thief_candy::CRITICAL_DODGE_TAG,
];

fn validate_declaration<'a>(
    research: Option<&'a crate::simulation::ResearchActionMetadata>,
    ability_id: &str,
    damage_effect_id: &str,
) -> Result<Option<&'a crate::simulation::ResearchActionMetadata>, String> {
    Ok(match research {
        Some(metadata) => {
            if metadata.ability_id != ability_id || metadata.damage_effect_id != damage_effect_id {
                return Err(
                    "research action metadata identity does not match its indexed action".into(),
                );
            }
            Some(metadata)
        }
        None => None,
    })
}

pub(crate) fn resolve_requested_action_packet(
    content_id: &str,
    tables: &BTreeMap<String, serde_json::Value>,
    character_id: &str,
    ability_id: &str,
    damage_effect_id: &str,
    research: Option<&crate::simulation::ResearchActionMetadata>,
) -> Result<ActionPacketMetadata, String> {
    if research.is_none() && std::ptr::eq(tables, ntesim_data::skill_levels::frozen::tables()) {
        let coords = (content_id, character_id, ability_id, damage_effect_id);
        let hash = ntesim_core::fast_hash::FxBuildHasher.hash_one(coords);
        if let Some(cached) = ACTION_PACKET_CACHE
            .read()
            .ok()
            .and_then(|cache| cache.get(hash, coords).cloned())
        {
            return Ok(cached);
        }
        let computed = resolve_requested_action_packet_uncached(
            content_id,
            tables,
            character_id,
            ability_id,
            damage_effect_id,
            research,
        )?;
        if let Ok(mut cache) = ACTION_PACKET_CACHE.write() {
            if let Some(existing) = cache.get(hash, coords) {
                return Ok(existing.clone());
            }
            if cache.count < MAX_CACHED_ACTION_PACKETS {
                cache.entries.entry(hash).or_default().push((
                    ActionPacketCacheKey {
                        content_id: content_id.to_owned(),
                        character_id: character_id.to_owned(),
                        ability_id: ability_id.to_owned(),
                        damage_effect_id: damage_effect_id.to_owned(),
                    },
                    computed.clone(),
                ));
                cache.count += 1;
            }
        }
        return Ok(computed);
    }
    resolve_requested_action_packet_uncached(
        content_id,
        tables,
        character_id,
        ability_id,
        damage_effect_id,
        research,
    )
}

fn resolve_requested_action_packet_uncached(
    content_id: &str,
    tables: &BTreeMap<String, serde_json::Value>,
    character_id: &str,
    ability_id: &str,
    damage_effect_id: &str,
    research: Option<&crate::simulation::ResearchActionMetadata>,
) -> Result<ActionPacketMetadata, String> {
    let explicit = validate_declaration(research, ability_id, damage_effect_id)?;
    let mut relationship_declaration_used = false;
    if explicit
        .as_ref()
        .is_some_and(|metadata| metadata.packet_ga_name_binding.is_some())
    {
        relationship_declaration_used = true;
    }

    let native_action = ntesim_data::native_action_metadata::resolve_ability(
        content_id,
        tables,
        character_id,
        ability_id,
    );
    let mut action_declaration_used = false;
    let action = match native_action {
        Ok(native) => match resolve_action_metadata_with_owner(character_id, &native) {
            Ok(action) => {
                if explicit.as_ref().is_some_and(|metadata| {
                    metadata.action_gameplay_tags.is_some() || metadata.input_action_role.is_some()
                }) {
                    return Err(
                        "research action fields cannot override native action metadata".into(),
                    );
                }
                action
            }
            Err(error) => {
                let Some(metadata) = explicit.as_ref() else {
                    return Err(error);
                };
                let explicit_none_only = !native.gameplay_tag_names.is_empty()
                    && native
                        .gameplay_tag_names
                        .iter()
                        .all(|tag| tag.value.as_deref() == Some("None"));
                if native.row_state == RowState::Present
                    && native.tag_state == FieldState::Present
                    && !explicit_none_only
                {
                    return Err(error);
                }
                if crate::characters::action_roles::resolve(character_id, &native.ability_id)
                    .is_some()
                {
                    return Err(error);
                }
                action_declaration_used = true;
                action_from_research(
                    &native.ability_id,
                    metadata.action_gameplay_tags.as_deref().ok_or_else(|| {
                        format!("{error}; research action_gameplay_tags required")
                    })?,
                    metadata.input_action_role,
                    native.evidence.clone(),
                    Some(native.config_evidence.clone()),
                )?
            }
        },
        Err(error) => {
            let Some(metadata) = explicit.as_ref() else {
                return Err(error);
            };
            action_declaration_used = true;
            action_from_research(
                ability_id,
                metadata
                    .action_gameplay_tags
                    .as_deref()
                    .ok_or_else(|| format!("{error}; research action_gameplay_tags required"))?,
                metadata.input_action_role,
                None,
                None,
            )?
        }
    };

    let native_packet = ntesim_data::native_action_metadata::resolve_damage_effect(
        content_id,
        tables,
        damage_effect_id,
    )?;
    if native_packet.row_state == RowState::Present
        && explicit
            .as_ref()
            .is_some_and(|metadata| metadata.unbal_value.is_some())
    {
        return Err("research UnbalValue cannot override a native damage row".into());
    }
    let packet_declaration_used =
        !(native_packet.row_state == RowState::Present && native_packet.damage_type_ex.is_some());
    if !packet_declaration_used
        && explicit.as_ref().is_some_and(|metadata| {
            metadata.damage_type_ex.is_some()
                || metadata.damage_source_category.is_some()
                || metadata.fixed_crit_rate.is_some()
                || metadata.unbal_value.is_some()
        })
    {
        return Err("research packet fields cannot override native damage metadata".into());
    }
    let packet = if !packet_declaration_used {
        resolve_packet_metadata(&native_packet)?
    } else {
        let metadata = explicit.as_ref().ok_or_else(|| {
            if native_packet.row_state == RowState::MissingNativeRow {
                format!("unsupported packet metadata: {damage_effect_id} has no native damage row")
            } else {
                format!(
                    "unsupported packet metadata: {damage_effect_id} has no string DamageTypeEX"
                )
            }
        })?;
        let raw_type = metadata
            .damage_type_ex
            .as_deref()
            .ok_or("research damage_type_ex required for a packet without native type")?;
        let fixed_crit = if native_packet.row_state == RowState::Present {
            native_fixed_crit_rate(&native_packet)?
        } else {
            research_fixed_crit_rate(metadata.fixed_crit_rate.as_ref(), damage_effect_id)?
        };
        packet_from_research(
            damage_effect_id,
            raw_type,
            metadata.damage_source_category.clone(),
            native_packet.ga_name.clone(),
            native_packet.evidence.clone(),
            fixed_crit,
            if native_packet.row_state == RowState::Present {
                native_unbal_value(&native_packet)?
            } else {
                research_unbal_value(metadata.unbal_value)?
            },
        )?
    };
    let binding = resolve_action_packet_binding(
        character_id,
        &action.ability_id,
        damage_effect_id,
        &native_packet,
        explicit,
    )?;
    if explicit.is_some()
        && !action_declaration_used
        && !packet_declaration_used
        && !relationship_declaration_used
    {
        return Err("research action metadata declaration was not used by this action".into());
    }
    Ok(ActionPacketMetadata {
        action: action.into(),
        packet: packet.into(),
        binding,
    })
}

pub(super) fn action_from_research(
    ability_id: &str,
    raw_tags: &[String],
    input_action_role: Option<InputActionRole>,
    source_evidence: Option<Arc<NativeEvidence>>,
    identity_evidence: Option<Arc<NativeEvidence>>,
) -> Result<ActionMetadata, String> {
    let mut categories = BTreeSet::new();
    for tag in raw_tags {
        if tag == "None" {
            return Err(
                "research metadata cannot declare native None as an action category".into(),
            );
        } else if tag == "Owner.QTE" {
            categories.insert(ActionCategory::Qte);
        } else if tag == "Owner.Other"
            || CALLER_DECLARED_ACTION_SEMANTIC_TAGS.contains(&tag.as_str())
        {
            categories.insert(ActionCategory::Other);
        } else {
            categories.insert(ActionCategory::from_native_tag(tag)?);
        }
    }
    if categories.is_empty() {
        return Err(
            "research action metadata requires at least one recognized gameplay tag".into(),
        );
    }
    Ok(ActionMetadata {
        categories,
        gameplay_tags: raw_tags.to_vec(),
        ability_id: ability_id.to_owned(),
        native_ability_index: None,
        input_role: input_action_role,
        input_role_provenance: input_action_role.map(|_| MetadataProvenance::Modeled),
        primary_slot: input_action_role.and_then(PrimaryActionSlot::from_input_role),
        source_evidence,
        identity_evidence,
        provenance: MetadataProvenance::Modeled,
    })
}

fn packet_from_research(
    effect_id: &str,
    raw_type: &str,
    source_category: Option<String>,

    native_ga_name: Option<String>,
    source_evidence: Option<Arc<NativeEvidence>>,
    (fixed_crit_rate, fixed_crit_rate_provenance): (
        Option<ExactFraction>,
        Option<MetadataProvenance>,
    ),
    (unbal_value, unbal_value_provenance): (Option<ExactFraction>, Option<MetadataProvenance>),
) -> Result<PacketMetadata, String> {
    let (damage_kind, element) = match raw_type {
        "EExecutionDamageTypeEX::DAMAGE_TYPE_COSMOS" => {
            (DamageKind::Elemental, Some(DamageElement::Cosmos))
        }
        "EExecutionDamageTypeEX::DAMAGE_TYPE_NATURE" => {
            (DamageKind::Elemental, Some(DamageElement::Nature))
        }
        "EExecutionDamageTypeEX::DAMAGE_TYPE_CHAOS" => {
            (DamageKind::Elemental, Some(DamageElement::Chaos))
        }
        "EExecutionDamageTypeEX::DAMAGE_TYPE_INCANTATION" => {
            (DamageKind::Elemental, Some(DamageElement::Incantation))
        }
        "EExecutionDamageTypeEX::DAMAGE_TYPE_LAKSHANA" => {
            (DamageKind::Elemental, Some(DamageElement::Lakshana))
        }
        "EExecutionDamageTypeEX::DAMAGE_TYPE_PSYCHE" => {
            (DamageKind::Elemental, Some(DamageElement::Psyche))
        }
        "EExecutionDamageTypeEX::DAMAGE_TYPE_PSYCHICALLY" => (DamageKind::Mental, None),
        "EExecutionDamageTypeEX::DAMAGE_TYPE_TRUE" => (DamageKind::True, None),
        "EExecutionDamageTypeEX::DAMAGE_TYPE_NORMAL" => {
            (DamageKind::Elemental, Some(DamageElement::Physical))
        }
        _ => {
            return Err(format!(
                "unsupported research packet DamageTypeEX: {raw_type}"
            ));
        }
    };
    let (semantic_tags, semantic_provenance) = owner_packet_semantics(effect_id)?;
    Ok(PacketMetadata {
        damage_effect_id: effect_id.to_owned(),
        native_ga_name,
        native_damage_type_ex: raw_type.to_owned(),
        native_damage_source_category: source_category,
        damage_kind,
        element,
        fixed_crit_rate,
        fixed_crit_rate_provenance,
        unbal_value,
        unbal_value_provenance,
        semantic_tags,
        semantic_provenance,
        source_evidence,
        provenance: MetadataProvenance::Modeled,
        packet_kind: PacketClassification::Standard,
    })
}

fn research_unbal_value(
    declaration: Option<ntesim_core::formula::Ratio>,
) -> Result<(Option<ExactFraction>, Option<MetadataProvenance>), String> {
    let Some(value) = declaration else {
        return Ok((None, None));
    };
    Ok((
        Some(ExactFraction::from_ratio(value)?),
        Some(MetadataProvenance::Modeled),
    ))
}

fn research_fixed_crit_rate(
    declaration: Option<&crate::simulation::ResearchFixedCritRate>,
    effect_id: &str,
) -> Result<(Option<ExactFraction>, Option<MetadataProvenance>), String> {
    let declaration = declaration.ok_or_else(|| {
        format!("research packet {effect_id} requires an explicit fixed_crit_rate declaration")
    })?;
    let rate = match declaration {
        crate::simulation::ResearchFixedCritRate::NoOverride => return Ok((None, None)),
        crate::simulation::ResearchFixedCritRate::Probability { rate } => {
            ExactFraction::from_ratio(*rate)?
        }
    };
    if rate.numerator > rate.denominator {
        return Err(format!(
            "research packet {effect_id} fixed crit probability is outside [0, 1]"
        ));
    }
    Ok((Some(rate), Some(MetadataProvenance::Modeled)))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn research_unbal_value_distinguishes_absent_from_declared_zero() {
        let absent = research_unbal_value(None).unwrap();
        assert_eq!(absent, (None, None));

        let zero = research_unbal_value(Some(ntesim_core::formula::Ratio::zero())).unwrap();
        assert_eq!(zero.0, Some(ExactFraction::new(0, 1).unwrap()));
    }
}
