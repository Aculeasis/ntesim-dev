//! Shared exact static attribute projection for declared research studio builds.
//! It does not infer native module legality or execute content-owned passives.
pub use crate::equipment::DerivedStats;
use crate::{
    character,
    native::{Scalar, accumulate_scalar, from_receipt, text},
    skill_levels, weapon,
};
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use std::collections::BTreeMap;

pub const DEFAULT_WEAPON_LEVEL: u32 = 80;

pub const TABLES: [&str; 0] = [];

pub fn frozen_tables() -> &'static BTreeMap<String, Value> {
    crate::skill_levels::frozen::tables()
}

#[derive(Clone, Debug, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct Request<T = Value> {
    pub character_id: String,
    pub level: u32,
    pub max_level: Option<u32>,
    pub weapon_id: Option<String>,
    pub weapon_level: Option<u32>,
    pub weapon_max_level: Option<u32>,
    pub refinement: u32,
    pub set_id: Option<String>,
    pub set_count: u32,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub puka: Option<u8>,
    pub base_overrides: BTreeMap<String, T>,
    pub additive_attributes: BTreeMap<String, T>,
}

fn merge(
    attributes: &mut BTreeMap<String, Scalar>,
    source: &BTreeMap<String, Scalar>,
) -> Result<(), String> {
    for (name, value) in source {
        accumulate_scalar(attributes, name, *value)?;
    }
    Ok(())
}

pub fn weapon_stage(
    tables: &BTreeMap<String, Value>,
    id: &str,
    level: u32,
    max_level: Option<u32>,
) -> Result<u32, String> {
    let items = crate::weapon_definitions::table(tables)?;
    let breaking = crate::weapon_breakthrough::table(tables)?;
    let (_, item) = items.lookup(
        id.strip_prefix("weapon:")
            .ok_or("canonical weapon ID required")?,
    )?;
    let pack = text(&item["ElementData"], "BreakthroughPackId")?;
    let maximum = item["ElementData"]["MaxBreakthrough"]
        .as_u64()
        .ok_or("weapon breakthrough maximum missing")?;
    for stage in 0..=maximum {
        let (_, row) = breaking.lookup(&format!("{pack}_{stage}"))?;
        let cap = row["MaxForkLevel"].as_u64().ok_or("weapon cap missing")?;
        if max_level.map_or(u64::from(level) <= cap, |declared| {
            u64::from(declared) == cap
        }) {
            return u32::try_from(stage).map_err(|_| "weapon stage overflow".into());
        }
    }
    Err("unsupported weapon level/max-level progression".into())
}

pub fn compile(tables: &BTreeMap<String, Value>, request: &Request) -> Result<Value, String> {
    let mut report = project_with(tables, request, from_receipt)?.report();
    // External provenance retains the authored spelling, including unreduced
    // receipts. Computational callers use canonical scalars instead.
    report["stat_sources"]["base_override"] = json!(request.base_overrides);
    report["stat_sources"]["additive"] = json!(request.additive_attributes);
    Ok(report)
}

/// Internal stat math never reads back its own serialized receipts.
pub struct Projection {
    pub character_id: String,
    pub weapon_id: Option<String>,
    pub set_id: Option<String>,
    pub element: character::Element,
    pub attributes: BTreeMap<String, Scalar>,
    pub derived: DerivedStats,
    pub stat_sources: BTreeMap<&'static str, BTreeMap<String, Scalar>>,
    pub evidence: Vec<Value>,
}

impl Projection {
    pub fn report(&self) -> Value {
        json!({"character_id":self.character_id,"weapon_id":self.weapon_id,"set_id":self.set_id,
            "element":self.element.native_key(),"attributes":self.attributes,
            "derived":self.derived.report(),"stat_sources":self.stat_sources,"evidence":self.evidence,
            "quality":"incomplete","full_build_legality_checked":false,"combat_adapter_complete":false})
    }
}

pub fn project(
    tables: &BTreeMap<String, Value>,
    request: &Request<Scalar>,
) -> Result<Projection, String> {
    project_with(tables, request, |value| Ok(*value))
}

fn project_with<T>(
    tables: &BTreeMap<String, Value>,
    request: &Request<T>,
    scalar: impl Fn(&T) -> Result<Scalar, String>,
) -> Result<Projection, String> {
    if !(1..=5).contains(&request.refinement) {
        return Err("refinement must be in 1..=5".into());
    }
    let breakthrough =
        skill_levels::breakthrough(&request.character_id, request.level, request.max_level)?;
    let character = character::project(&character::Request {
        schema_version: 1,
        content_id: "ntesim-current".into(),
        character_id: request.character_id.clone(),
        level: request.level,
        breakthrough,
    })?;
    let mut attributes = BTreeMap::new();
    let mut evidence = character.evidence;
    merge(&mut attributes, &character.attributes)?;
    let mut stat_sources = BTreeMap::from([("character", character.attributes)]);
    let mut weapon_id = None;
    if let Some(id) = &request.weapon_id {
        crate::equipment::weapon_group_binding(tables, &request.character_id, id)?;
        let level = request.weapon_level.unwrap_or(DEFAULT_WEAPON_LEVEL);
        let weapon = weapon::project(
            tables,
            &weapon::Request {
                schema_version: 1,
                content_id: "ntesim-current".into(),
                weapon_id: id.clone(),
                level,
                breakthrough: weapon_stage(tables, id, level, request.weapon_max_level)?,
                refinement: request.refinement,
            },
        )?;
        merge(&mut attributes, &weapon.attributes)?;
        stat_sources.insert("weapon", weapon.attributes);
        evidence.extend(weapon.evidence);
        weapon_id = Some(weapon.weapon_id);
    } else if request.weapon_level.is_some() || request.weapon_max_level.is_some() {
        return Err("weapon progression requires an equipped weapon".into());
    }
    let mut set_id = None;
    if let Some(id) = &request.set_id {
        let set = crate::equipment::set_stats(tables, id, request.set_count)?;
        set_id = Some(set.set_id);
        merge(&mut attributes, &set.attributes)?;
        stat_sources.insert("set", set.attributes);
        evidence.extend(set.evidence);
    } else if request.set_count != 0 {
        return Err("set count requires an equipped set".into());
    }
    let mut overrides = BTreeMap::new();
    for (name, value) in &request.base_overrides {
        if !["AtkBase", "HPMaxBase", "DefBase"].contains(&name.as_str()) {
            return Err(format!("unsupported native base override {name}"));
        }
        let value = scalar(value)?;
        attributes.insert(name.clone(), value);
        overrides.insert(name.clone(), value);
    }
    if let Some(level @ 1..) = request.puka {
        let mut bonuses = BTreeMap::new();
        for (name, value) in crate::puka::modifiers(level)? {
            accumulate_scalar(&mut attributes, name, value)?;
            bonuses.insert(name.into(), value);
        }
        stat_sources.insert("puka", bonuses);
    }
    let mut additives = BTreeMap::new();
    for (name, value) in &request.additive_attributes {
        let value = scalar(value)?;
        accumulate_scalar(&mut attributes, name, value)?;
        additives.insert(name.clone(), value);
    }
    stat_sources.insert("base_override", overrides);
    stat_sources.insert("additive", additives);
    let base_atk = *attributes.get("AtkBase").ok_or("base ATK missing")?;
    let derived = crate::equipment::project_derived_stats(&attributes, base_atk)?;
    Ok(Projection {
        character_id: format!("character:{}", character.definition.native_id),
        weapon_id,
        set_id,
        element: character.definition.element,
        attributes,
        derived,
        stat_sources,
        evidence,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn request(id: &str) -> Request {
        Request {
            character_id: id.into(),
            level: 80,
            max_level: Some(80),
            weapon_id: None,
            weapon_level: None,
            weapon_max_level: None,
            refinement: 1,
            set_id: None,
            set_count: 0,
            base_overrides: BTreeMap::new(),
            puka: None,
            additive_attributes: BTreeMap::new(),
        }
    }

    #[test]
    fn all_released_character_stats_agree_with_native_compiler_without_browser_math() {
        let released = character::released_ids();
        let mut count = 0;
        for id in released {
            let projected = compile(frozen_tables(), &request(&id)).unwrap();
            let native = character::compile(&character::Request {
                schema_version: 1,
                content_id: "ntesim-current".into(),
                character_id: id,
                level: 80,
                breakthrough: 6,
            })
            .unwrap();
            assert_eq!(projected["attributes"], native["attributes"]);
            count += 1;
        }
        assert_eq!(count, 26);
    }

    #[test]
    fn caller_overrides_and_additive_layers_use_shared_exact_projection() {
        let tables = frozen_tables();
        let mut request = request("character:1003");
        request.base_overrides = BTreeMap::from([
            (
                "AtkBase".into(),
                json!({"numerator":"100","denominator":"1"}),
            ),
            (
                "HPMaxBase".into(),
                json!({"numerator":"200","denominator":"1"}),
            ),
        ]);
        request.additive_attributes = BTreeMap::from([
            ("AtkUp".into(), json!({"numerator":"1","denominator":"3"})),
            ("AtkAdd".into(), json!({"numerator":"1","denominator":"8"})),
            ("HPMaxUp".into(), json!({"numerator":"1","denominator":"4"})),
        ]);
        let report = compile(tables, &request).unwrap();
        assert_eq!(report["character_id"], "character:1003");
        // Independent hand calculation: 100*(1+1/3)+1/8 = 3203/24.
        assert_eq!(
            report["derived"]["atk_receipt"],
            json!({"numerator":"3203","denominator":"24"})
        );
        assert_eq!(
            report["derived"]["hp_receipt"],
            json!({"numerator":"250","denominator":"1"})
        );
        request
            .additive_attributes
            .insert("AtkUp".into(), json!({"numerator":"1","denominator":"0"}));
        assert!(
            compile(tables, &request)
                .unwrap_err()
                .contains("denominator")
        );
    }

    #[test]
    fn typed_projection_keeps_exact_sources_and_external_receipt_spelling() {
        let request = Request::<Scalar> {
            character_id: "character:1003".into(),
            level: 80,
            max_level: Some(80),
            weapon_id: None,
            weapon_level: None,
            weapon_max_level: None,
            refinement: 1,
            set_id: Some("set:suit8".into()),
            set_count: 2,
            base_overrides: BTreeMap::from([("AtkBase".into(), Scalar::new(100, 1))]),
            puka: Some(1),
            additive_attributes: BTreeMap::from([
                ("AtkUp".into(), Scalar::new(1, 3)),
                ("AtkAdd".into(), Scalar::new(1, 8)),
            ]),
        };
        let projection = project(&BTreeMap::new(), &request).unwrap();
        assert_eq!(projection.stat_sources["set"]["AtkUp"], Scalar::new(1, 10));
        assert!(projection.stat_sources.contains_key("puka"));
        // Puka 1 adds two ATK. 100*(1+1/10+1/3)+2+1/8 = 3491/24.
        assert_eq!(projection.derived.atk, Scalar::new(3491, 24));
        let mut wire: Request = serde_json::from_value(json!(request)).unwrap();
        wire.additive_attributes
            .insert("AtkUp".into(), json!({"numerator":"2","denominator":"6"}));
        let report = compile(&BTreeMap::new(), &wire).unwrap();
        assert_eq!(report["derived"], projection.derived.report());
        assert_eq!(report["attributes"], json!(projection.attributes));
        assert_eq!(
            report["stat_sources"]["additive"]["AtkUp"],
            wire.additive_attributes["AtkUp"]
        );
        wire.refinement = 0;
        wire.additive_attributes.insert("AtkUp".into(), Value::Null);
        assert_eq!(
            compile(&BTreeMap::new(), &wire).unwrap_err(),
            "refinement must be in 1..=5"
        );
    }

    #[test]
    fn static_projection_rejects_impossible_native_set_piece_count() {
        let mut request = request("character:1003");
        request.set_id = Some("set:Suit11".into());
        request.set_count = 5;
        assert!(
            compile(frozen_tables(), &request)
                .unwrap_err()
                .contains("set count must be in 0..=4")
        );
    }
}
