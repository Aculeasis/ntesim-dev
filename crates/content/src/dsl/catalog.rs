//! Resolve canonical script identifiers into typed content IDs.

use serde_json::Value;
use std::collections::BTreeMap;

pub(super) struct Catalog {
    characters: BTreeMap<&'static str, String>,
    weapons: BTreeMap<String, String>,
    sets: BTreeMap<String, String>,
}

impl Catalog {
    pub fn new(tables: &BTreeMap<String, Value>) -> Result<Self, String> {
        let characters = crate::registry::character_descriptors()?
            .into_iter()
            .map(|descriptor| (descriptor.slug, descriptor.character_id))
            .collect();
        let weapons = ntesim_data::weapon_definitions::rows(tables)?
            .1
            .keys()
            .map(|native| {
                let name = native.to_ascii_lowercase();
                let id = format!("weapon:{name}");
                (name, id)
            })
            .collect();
        let mut sets = BTreeMap::new();
        for (native, row) in ntesim_data::set_definitions::rows(tables)?.1 {
            let title = row["SuitTitle"]["LocalizedString"]
                .as_str()
                .ok_or_else(|| format!("Missing title for set '{native}'."))?;
            // Match the cartridge identifiers offered by Studio's snippet picker.
            let name: String = title
                .chars()
                .filter(char::is_ascii_alphanumeric)
                .map(|c| c.to_ascii_lowercase())
                .collect();
            if sets.insert(name.clone(), format!("set:{native}")).is_some() {
                return Err(format!("Duplicate cartridge identifier '{name}'."));
            }
        }
        Ok(Self {
            characters,
            weapons,
            sets,
        })
    }

    pub fn equipment_name(&self, id: &str) -> Option<&str> {
        self.weapons
            .iter()
            .chain(&self.sets)
            .find_map(|(name, value)| (value == id).then_some(name.as_str()))
    }

    pub fn resolve(&self, category: &str, name: &str) -> Result<String, String> {
        match category {
            "character" => self.characters.get(name).cloned(),
            "weapon" => self.weapons.get(name).cloned(),
            "cartridge" => self.sets.get(name).cloned(),
            _ => return Err(format!("Unknown catalog category '{category}'.")),
        }
        .ok_or_else(|| format!("Unknown {category} '{name}'."))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn catalog_accepts_only_canonical_script_identifiers() {
        let catalog = Catalog::new(ntesim_data::stat_projection::frozen_tables()).unwrap();
        for (category, name, id) in [
            ("character", "akane", "character:1057"),
            ("character", "elyms", "character:1090"),
            ("character", "exe", "character:1074"),
            ("character", "shinku", "character:1076"),
            ("character", "nitsa", "character:1078"),
            ("weapon", "fork_door", "weapon:fork_door"),
            ("cartridge", "streetboxer", "set:Suit5"),
        ] {
            assert_eq!(catalog.resolve(category, name).unwrap(), id);
        }
        for (category, name) in [
            ("character", "Akane"),
            ("character", "Akane Rin"),
            ("character", "akanerin"),
            ("character", "Elyms"),
            ("character", "crimson"),
            ("character", "daffodill"),
            ("weapon", "fork_Door"),
            ("weapon", "forkdoor"),
            ("weapon", "thewronggate"),
            ("cartridge", "StreetBoxer"),
            ("cartridge", "street_boxer"),
            ("cartridge", "suit5"),
        ] {
            assert!(catalog.resolve(category, name).is_err(), "{name}");
        }
    }
}
