use super::*;

#[derive(Clone)]
pub struct PreviewActionRequest<'a> {
    pub content_id: &'a str,
    pub character_id: &'a str,
    pub ability_id: &'a str,
    pub damage_effect_id: &'a str,
    pub purchased_skill_level: u32,
    pub awakening: ntesim_data::AwakeningSelection,
}

#[derive(Clone, PartialEq, Eq)]
struct SkillArrayIndexKey {
    character_id: String,
    ability_id: String,
    purchased_level: u32,
    breakthrough: u32,
    awakening: ntesim_data::AwakeningSelection,
}

static SKILL_ARRAY_INDEX_CACHE: std::sync::OnceLock<
    std::sync::RwLock<Vec<(SkillArrayIndexKey, u32)>>,
> = std::sync::OnceLock::new();

pub(crate) fn effective_skill_array_index(
    tables: &BTreeMap<String, Value>,
    character_id: &str,
    ability_id: &str,
    purchased_level: u32,
    breakthrough: u32,
    awakening: &ntesim_data::AwakeningSelection,
) -> Result<u32, String> {
    let is_frozen = std::ptr::eq(tables, ntesim_data::skill_levels::frozen::tables());
    let matches = |(key, _): &(SkillArrayIndexKey, u32)| {
        key.character_id == character_id
            && key.ability_id == ability_id
            && key.purchased_level == purchased_level
            && key.breakthrough == breakthrough
            && &key.awakening == awakening
    };
    if is_frozen
        && let Some(cache) = SKILL_ARRAY_INDEX_CACHE.get()
        && let Ok(guard) = cache.read()
        && let Some((_, cached)) = guard.iter().find(|entry| matches(entry))
    {
        return Ok(*cached);
    }
    let level = effective_skill_level(
        tables,
        character_id,
        ability_id,
        purchased_level,
        breakthrough,
        awakening,
    )?;
    let array_index = u32::try_from(
        level["array_index"]
            .as_u64()
            .ok_or("effective skill array_index missing")?,
    )
    .map_err(|_| "effective skill array_index exceeds u32")?;
    if is_frozen {
        let cache = SKILL_ARRAY_INDEX_CACHE.get_or_init(Default::default);
        if let Ok(mut guard) = cache.write()
            && guard.len() < 256
            && !guard.iter().any(matches)
        {
            let key = SkillArrayIndexKey {
                character_id: character_id.to_owned(),
                ability_id: ability_id.to_owned(),
                purchased_level,
                breakthrough,
                awakening: awakening.clone(),
            };
            guard.push((key, array_index));
        }
    }
    Ok(array_index)
}

pub(crate) fn effective_skill_level(
    tables: &BTreeMap<String, Value>,
    character_id: &str,
    ability_id: &str,
    purchased_level: u32,
    breakthrough: u32,
    awakening: &ntesim_data::AwakeningSelection,
) -> Result<Value, String> {
    crate::registry::validate_awakening_selection(character_id, awakening)?;
    let purchase = ntesim_data::skill_levels::compile(
        tables,
        character_id,
        ability_id,
        purchased_level,
        breakthrough,
        awakening.count(),
    )?;
    let canonical_ability = purchase["ability_id"]
        .as_str()
        .ok_or("canonical skill ability missing")?;
    let (bonus, resonance) =
        crate::characters::resonance::bonus(tables, character_id, canonical_ability, awakening)?;
    let effective_level = purchased_level
        .checked_add(bonus)
        .ok_or("effective skill level overflow")?;
    let array_index = effective_level
        .checked_sub(1)
        .ok_or("effective skill level must be positive")?;

    Ok(json!({
        "ability_id": canonical_ability,
        "purchase": purchase,
        "resonance": resonance,
        "purchased_level": purchased_level,
        "effective_level": effective_level,
        "array_index": array_index
    }))
}

pub fn project_preview_action(
    tables: &BTreeMap<String, Value>,
    request: &PreviewActionRequest<'_>,
) -> Result<Value, String> {
    crate::registry::validate_awakening_selection(request.character_id, &request.awakening)?;
    let PreviewActionRequest {
        content_id,
        character_id,
        ability_id,
        damage_effect_id,
        purchased_skill_level,
        awakening,
    } = request.clone();
    if content_id != "ntesim-current" {
        return Err(format!(
            "unsupported preview package identity: {content_id}"
        ));
    }
    let breakthrough = ntesim_data::skill_levels::breakthrough(character_id, 80, Some(80))?;
    let skill_level = effective_skill_level(
        tables,
        character_id,
        ability_id,
        purchased_skill_level,
        breakthrough,
        &awakening,
    )?;
    let effective_level = skill_level["effective_level"]
        .as_u64()
        .ok_or("effective skill level missing")?;
    let array_index: usize = skill_level["array_index"]
        .as_u64()
        .ok_or("native damage coordinate missing")?
        .try_into()
        .map_err(|_| "native damage coordinate overflow")?;

    let array_index: u32 = array_index
        .try_into()
        .map_err(|_| "native damage coordinate exceeds u32")?;
    let packet_projection = super::actions::project_native_packet_coefficient(
        tables,
        &super::actions::PacketCoefficientRequest {
            content_id,
            character_id,
            ability_id,
            damage_effect_id,
            array_index,
            research_metadata: None,
        },
    )?;
    let report = &packet_projection["native_damage_report"];
    let effect = &report["effects"][0];
    let compiled_rate: Ratio =
        serde_json::from_value(packet_projection["compiled_rate"].clone())
            .map_err(|error| format!("compiled preview coefficient invalid: {error}"))?;
    let compiled_scaling_stat: crate::simulation::NativeScalingStat =
        serde_json::from_value(packet_projection["compiled_scaling_stat"].clone())
            .map_err(|error| format!("compiled preview scaling stat invalid: {error}"))?;

    Ok(json!({
        "content_id": content_id,
        "character_id": character_id,
        "ability_id": report["ability_id"],
        "damage_effect_id": effect["effect_id"],
        "compiled_rate": compiled_rate,
        "compiled_scaling_stat": compiled_scaling_stat,
        "array_index": packet_projection["array_index"],
        "purchased_skill_level": purchased_skill_level,
        "effective_skill_level": effective_level,
        "skill_level_receipt": skill_level,
        "native_damage_report": report,
        "packet_metadata": packet_projection["packet_metadata"],
        "binding": packet_projection["binding"]
    }))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn preview_coefficients_use_each_supported_native_scaling_stat() {
        let tables = ntesim_data::skill_levels::frozen::tables();

        for descriptor in crate::registry::character_descriptors().unwrap() {
            let profile = crate::registry::get_character_profile(descriptor.slug).unwrap();
            let result = project_preview_action(
                tables,
                &PreviewActionRequest {
                    content_id: "ntesim-current",
                    character_id: profile.character_id,
                    ability_id: profile.ability_id,
                    damage_effect_id: profile.damage_effect_id,
                    purchased_skill_level: 8,
                    awakening: profile.awakening,
                },
            )
            .unwrap_or_else(|error| panic!("{}: {error}", descriptor.slug));
            let effect = &result["native_damage_report"]["effects"][0];
            assert_eq!(result["ability_id"], profile.ability_id);
            assert_eq!(result["damage_effect_id"], profile.damage_effect_id);
            let scaling_stat = result["compiled_scaling_stat"].as_str().unwrap();
            let selected_rate = &effect["arrays"][match scaling_stat {
                "atk" => "AtkRateBaseArray",
                "def" => "DefRateBaseArray",
                "hp" => "HPRateBaseArray",
                other => panic!("unexpected preview scaling stat: {other}"),
            }]["selected_value"];
            let numerator = selected_rate["numerator"]
                .as_str()
                .expect("exact native numerator");
            let denominator = selected_rate["denominator"]
                .as_str()
                .expect("exact native denominator");
            assert_eq!(
                result["compiled_rate"],
                format!("{numerator}/{denominator}")
            );
            assert_eq!(
                result["packet_metadata"]["source_evidence"]["table"],
                ntesim_data::native_damage::TABLE_NAME
            );
        }
    }

    #[test]
    fn preview_boundaries_reject_selected_effects_for_unknown_owners() {
        let tables = ntesim_data::skill_levels::frozen::tables();
        let awakening = ntesim_data::AwakeningSelection::selected([5]).unwrap();
        let error = project_preview_action(
            tables,
            &PreviewActionRequest {
                content_id: "ntesim-current",
                character_id: "character:9999",
                ability_id: "GA_Mint019_Skill",
                damage_effect_id: "GE_Player_Mint_Skill_Damage",
                purchased_skill_level: 1,
                awakening: awakening.clone(),
            },
        )
        .unwrap_err();
        assert!(error.contains("character:9999 does not support selected awakening effects"));
        assert!(
            effective_skill_level(
                tables,
                "character:9999",
                "GA_Mint019_Skill",
                1,
                0,
                &awakening,
            )
            .unwrap_err()
            .contains("character:9999 does not support selected awakening effects")
        );
    }
}
