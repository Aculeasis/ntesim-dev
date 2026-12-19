//! Purchased and awakening-adjusted skill coordinates shared by source and combat.
use super::*;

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
