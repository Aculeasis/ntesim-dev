mod definitions;
pub use definitions::{
    Definition, Element, WeaponGroup, definition, definitions, released_ids, released_inventory,
};
pub mod progression;
mod values;
use crate::native::Scalar;
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use std::collections::BTreeMap;

pub const TABLES: [&str; 0] = [];

#[derive(Clone, Debug, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct Request {
    pub schema_version: u32,
    pub content_id: String,
    pub character_id: String,
    pub level: u32,
    pub breakthrough: u32,
}

/// Compile typed primary constants and independently rounded growth terms.
/// Character identity, element, group and console selection are also typed.
pub fn compile(request: &Request) -> Result<Value, String> {
    Ok(project(request)?.report())
}

pub(crate) struct Projection {
    pub definition: &'static Definition,
    pub attributes: BTreeMap<String, Scalar>,
    pub evidence: Vec<Value>,
    level: u32,
    breakthrough: u32,
    stats: values::Compiled,
}

pub(crate) fn project(request: &Request) -> Result<Projection, String> {
    if request.schema_version != 1 || request.content_id != "ntesim-current" {
        return Err("unsupported character request schema/package".into());
    }
    let character = definition(&request.character_id)?;
    let character_id = character.native_id;
    let base = &character.base;
    let stats = base.compile(request.level, request.breakthrough)?;
    let mut attributes = BTreeMap::<String, Scalar>::new();
    for (name, value) in [
        ("HPMaxBase", stats.total.hp),
        ("AtkBase", stats.total.atk),
        ("DefBase", stats.total.def),
        ("ChargeMax", base.energy),
    ] {
        attributes.insert(name.into(), Scalar::new(value.into(), 1));
    }
    for (name, n, d) in [
        ("CritBase", 1, 20),
        ("CritDamageBase", 1, 2),
        ("ChargeGetEfficiencyBase", 1, 1),
        ("UnbalAccrueEfficiencyBase", 1, 1),
    ] {
        attributes.insert(name.into(), Scalar::new(n, d));
    }
    // Only zero stat domains read by the current build/combat projection.
    for name in [
        "HPMaxUp",
        "HPMaxAdd",
        "AtkUp",
        "AtkAdd",
        "DefUp",
        "DefAdd",
        "UnbalIntensityBase",
        "DamageUpNormalBase",
        "DamageUpGeneralBase",
        "DamageUpPsychicallyBase",
        "DamageUpChaosBase",
        "DamageUpCosmosBase",
        "DamageUpIncantationBase",
        "DamageUpLakshanaBase",
        "DamageUpNatureBase",
        "DamageUpPsycheBase",
    ] {
        attributes.insert(name.into(), Scalar::zero());
    }
    let evidence = vec![
        character.evidence(),
        json!({"kind":"typed_character_stats","character_id":character_id,"level":request.level,"breakthrough":request.breakthrough,
         "source":"crates/data/src/constants/character/values.rs","base":base.primary,"energy_capacity":base.energy,
          "growth":stats.growth,"terminal_bonus":stats.terminal}),
    ];
    Ok(Projection {
        definition: character,
        attributes,
        evidence,
        level: request.level,
        breakthrough: request.breakthrough,
        stats,
    })
}

impl Projection {
    pub(crate) fn report(self) -> Value {
        let character = self.definition;
        let steps = json!([
            {"kind":"base","values":character.base.primary},
            {"kind":"level","values":self.stats.growth},
            {"kind":"terminal_breakthrough","values":self.stats.terminal}
        ]);
        json!({
        "schema_version":1,"kind":"character-constants-v1","content_id":"ntesim-current",
        "character_id":format!("character:{}",character.native_id),"compatibility_group":character.weapon_group.native_key(),
        "element":character.element.native_key(),"level":self.level,"breakthrough":self.breakthrough,"max_level":self.stats.max_level,
        "attributes":self.attributes,"attribute_units":"native property units; growth and terminal terms individually rounded before addition",
        "arithmetic":"checked integer growth; nearest integer with positive halves rounded up; exact rational stat defaults","steps":steps,"evidence":self.evidence,
        "quality":"incomplete","numeric_status":"typed_character_constant_stats","release_status":"unverified",
        "full_build_legality_checked":false,"combat_adapter_complete":false,
        "gaps":["release availability requires independent roster evidence","awakening, skill, passive and initial-resource execution remain unbound","complete progression, equipment compatibility and build legality require the build contract"]
        })
    }
}

#[cfg(test)]
mod tests;
