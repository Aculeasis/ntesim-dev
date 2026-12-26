//! Explicit content-owner roles for released actions whose frozen effect-config tags are absent.
//!
//! Every entry is keyed by both native character and exact ability identity. These declarations
//! are reviewed model hypotheses, not a suffix convention or a generic missing-tag fallback.
use crate::simulation::metadata::ActionCategory;

#[derive(Clone, Copy, Debug)]
pub(crate) struct OwnerActionRole {
    pub(crate) category: ActionCategory,
}

pub(crate) fn resolve(character_id: &str, ability_id: &str) -> Option<OwnerActionRole> {
    let role = match (character_id, ability_id) {
        ("character:1003", "GA_Sagiri_QTE") => OwnerActionRole {
            category: ActionCategory::Qte,
        },
        ("character:1004", "GA_Lacrimosa_Melee") => OwnerActionRole {
            category: ActionCategory::Melee,
        },
        ("character:1004", "GA_Lacrimosa_Skill") => OwnerActionRole {
            category: ActionCategory::Skill,
        },
        ("character:1004", "GA_Lacrimosa_UltraSkill") => OwnerActionRole {
            category: ActionCategory::UltraSkill,
        },
        ("character:1004", "GA_Lacrimosa_QTE") => OwnerActionRole {
            category: ActionCategory::Qte,
        },
        ("character:1004", "GA_Lacrimosa_AirAttack" | "GA_Lacrimosa_ExtremEvadeAtk") => {
            OwnerActionRole {
                category: ActionCategory::Melee,
            }
        }
        ("character:1008", "GA_Skia_QTE") => OwnerActionRole {
            category: ActionCategory::Qte,
        },
        ("character:1010", "GA_Nanally_QTE") => OwnerActionRole {
            category: ActionCategory::Qte,
        },
        ("character:1019", "GA_Mint019_QTE") => OwnerActionRole {
            category: ActionCategory::Qte,
        },
        ("character:1020", "GA_Haniel_QTE") => OwnerActionRole {
            category: ActionCategory::Qte,
        },
        ("character:1021", "GA_Edgar_QTE") => OwnerActionRole {
            category: ActionCategory::Qte,
        },
        ("character:1023", "GA_Cang_QTE") => OwnerActionRole {
            category: ActionCategory::Qte,
        },
        ("character:1025", "GA_Hathor_QTE") => OwnerActionRole {
            category: ActionCategory::Qte,
        },
        ("character:1033", "GA_Adler_QTE") => OwnerActionRole {
            category: ActionCategory::Qte,
        },
        ("character:1036", "GA_Zankou_QTE") => OwnerActionRole {
            category: ActionCategory::Qte,
        },
        ("character:1039", "GA_Fadia_QTE") => OwnerActionRole {
            category: ActionCategory::Qte,
        },
        ("character:1042", "GA_BlackBird_Evolve_QTE") => OwnerActionRole {
            category: ActionCategory::Qte,
        },
        ("character:1042", "GA_BlackBird_QTE") => OwnerActionRole {
            category: ActionCategory::Qte,
        },
        ("character:1046", "GA_Female046_Melee") => OwnerActionRole {
            category: ActionCategory::Melee,
        },
        ("character:1046", "GA_Female046_Skill") => OwnerActionRole {
            category: ActionCategory::Skill,
        },
        ("character:1046", "GA_Female046_UltraSkill") => OwnerActionRole {
            category: ActionCategory::UltraSkill,
        },
        ("character:1046", "GA_Female046_QTE") => OwnerActionRole {
            category: ActionCategory::Qte,
        },
        ("character:1051", "GA_Female051_QTE") => OwnerActionRole {
            category: ActionCategory::Qte,
        },
        ("character:1052", "GA_Jin_QTE") => OwnerActionRole {
            category: ActionCategory::Qte,
        },
        ("character:1054", "GA_Daffodill_QTE") => OwnerActionRole {
            category: ActionCategory::Qte,
        },
        ("character:1055", "GA_Kuhara_QTE") => OwnerActionRole {
            category: ActionCategory::Qte,
        },
        ("character:1057", "GA_Akane_QTE") => OwnerActionRole {
            category: ActionCategory::Qte,
        },
        ("character:1070", "GA_Mitsuki_QTE") => OwnerActionRole {
            category: ActionCategory::Qte,
        },
        ("character:1071", "GA_Chaos071_QTE") => OwnerActionRole {
            category: ActionCategory::Qte,
        },
        ("character:1071", "GA_Chaos071_Skill") => OwnerActionRole {
            category: ActionCategory::Skill,
        },
        ("character:1071", "GA_Chaos071_UltraSkill") => OwnerActionRole {
            category: ActionCategory::UltraSkill,
        },
        ("character:1072", "GA_Radio072_QTE") => OwnerActionRole {
            category: ActionCategory::Qte,
        },
        ("character:1073", "GA_Chiichan073_QTE") => OwnerActionRole {
            category: ActionCategory::Qte,
        },
        ("character:1074", "GA_Exe_QTE") => OwnerActionRole {
            category: ActionCategory::Qte,
        },
        ("character:1075", "GA_Oneiroi_QTE") => OwnerActionRole {
            category: ActionCategory::Qte,
        },
        ("character:1078", "GA_Nitsa_QTE") => OwnerActionRole {
            category: ActionCategory::Qte,
        },
        ("character:1076", "GA_Shinku_QTE") => OwnerActionRole {
            category: ActionCategory::Qte,
        },
        ("character:1090", "GA_Elyms_QTE") => OwnerActionRole {
            category: ActionCategory::Qte,
        },
        _ => return None,
    };
    Some(role)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn roles_are_exact_owner_declarations_and_never_suffix_defaults() {
        assert_eq!(
            resolve("character:1046", "GA_Female046_QTE")
                .unwrap()
                .category,
            ActionCategory::Qte
        );
        assert!(resolve("character:9999", "GA_Any_QTE").is_none());
        assert!(resolve("character:1046", "GA_Female046_Other").is_none());
    }
}
