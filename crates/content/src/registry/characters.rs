//! Character identity comes from typed definitions, independently of builds and kits.
use std::sync::LazyLock;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CharacterDescriptor {
    pub slug: &'static str,
    pub character_id: String,
    pub element: String,
}

static DESCRIPTORS: LazyLock<Vec<CharacterDescriptor>> = LazyLock::new(|| {
    let mut descriptors = ntesim_data::character::definitions()
        .iter()
        .map(|definition| CharacterDescriptor {
            slug: definition.slug,
            character_id: format!("character:{}", definition.native_id),
            element: definition.element.key().to_owned(),
        })
        .collect::<Vec<_>>();
    descriptors.sort_unstable_by_key(|descriptor| descriptor.slug);
    descriptors
});

pub fn character_descriptors() -> Result<Vec<CharacterDescriptor>, String> {
    Ok(DESCRIPTORS.clone())
}

pub fn get_character_descriptor(slug: &str) -> Result<CharacterDescriptor, String> {
    DESCRIPTORS
        .iter()
        .find(|descriptor| descriptor.slug == slug)
        .cloned()
        .ok_or_else(|| format!("unknown character slug: {slug}"))
}

pub fn get_character_descriptor_by_id(id: &str) -> Result<CharacterDescriptor, String> {
    character_descriptor_by_id(id).cloned()
}

pub(crate) fn character_descriptor_by_id(id: &str) -> Result<&'static CharacterDescriptor, String> {
    DESCRIPTORS
        .iter()
        .find(|d| d.character_id == id)
        .ok_or_else(|| format!("unknown character identity {id}"))
}

pub fn validate_awakening_selection(
    character_id: &str,
    selection: &ntesim_data::AwakeningSelection,
) -> Result<(), String> {
    if !selection.is_prefix()
        && !matches!(
            character_id,
            "character:1003"
                | "character:1004"
                | "character:1008"
                | "character:1010"
                | "character:1019"
                | "character:1020"
                | "character:1021"
                | "character:1023"
                | "character:1025"
                | "character:1033"
                | "character:1036"
                | "character:1039"
                | "character:1042"
                | "character:1046"
                | "character:1052"
                | "character:1054"
                | "character:1055"
                | "character:1057"
                | "character:1070"
                | "character:1071"
                | "character:1072"
                | "character:1073"
                | "character:1074"
                | "character:1075"
                | "character:1076"
                | "character:1078"
                | "character:1090"
        )
    {
        return Err(format!(
            "character {character_id} does not support selected awakening effects {selection:?}"
        ));
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::BTreeSet;

    #[test]
    fn descriptors_follow_typed_definitions_without_manual_builds() {
        let descriptors = character_descriptors().unwrap();
        assert_eq!(
            descriptors.len(),
            ntesim_data::character::definitions().len()
        );
        assert!(
            descriptors
                .windows(2)
                .all(|pair| pair[0].slug < pair[1].slug)
        );
        let mut identities = BTreeSet::new();
        for descriptor in descriptors {
            let definition = ntesim_data::character::definition(&descriptor.character_id).unwrap();
            assert!(identities.insert(descriptor.character_id.clone()));
            assert_eq!(descriptor.slug, definition.slug);
            assert_eq!(descriptor.element, definition.element.key());
            assert_eq!(
                get_character_descriptor(descriptor.slug).unwrap(),
                descriptor
            );
            assert_eq!(
                get_character_descriptor_by_id(&descriptor.character_id).unwrap(),
                descriptor
            );
        }
        assert!(get_character_descriptor("Mint").is_err());
        assert!(get_character_descriptor("not-a-character").is_err());
        assert!(get_character_descriptor_by_id("character:9999").is_err());
        assert!(get_character_descriptor_by_id("1019").is_err());
    }

    #[test]
    fn unknown_owners_cannot_select_awakening_effects() {
        let error = validate_awakening_selection(
            "character:9999",
            &ntesim_data::AwakeningSelection::selected([5]).unwrap(),
        )
        .unwrap_err();
        assert!(error.contains("character:9999 does not support selected awakening effects"));
    }
}
