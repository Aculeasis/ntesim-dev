use serde::{Deserialize, Deserializer, Serialize, Serializer};

/// Distinct awakening nodes (1–6). Individual effects depend on the selected
/// indices, while resonance depends on how many nodes are selected.
///
/// `[3]` grants A3 alone. `[1, 2, 4]` grants the first resonance without A3.
/// Rank `3` selects `[1, 2, 3]` and grants both.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct AwakeningSelection(Vec<u8>);

impl AwakeningSelection {
    pub fn prefix(level: u32) -> Self {
        assert!(level <= 6, "awakening prefix level must be in 0..=6");
        Self((1..=level).map(|index| index as u8).collect())
    }

    pub fn selected(effects: impl IntoIterator<Item = u8>) -> Result<Self, String> {
        let mut effects = effects.into_iter().collect::<Vec<_>>();
        if effects.len() > 6 || effects.iter().any(|effect| !(1..=6).contains(effect)) {
            return Err("awakening effects must be distinct indices in 1..=6".into());
        }
        effects.sort_unstable();
        if effects.windows(2).any(|pair| pair[0] == pair[1]) {
            return Err("awakening effects must be distinct indices in 1..=6".into());
        }
        Ok(Self(effects))
    }

    /// Whether this node is selected.
    #[inline]
    pub fn has_effect(&self, effect: u8) -> bool {
        self.0.binary_search(&effect).is_ok()
    }

    /// Total count of selected awakening effects (0..=6).
    #[inline]
    pub fn count(&self) -> u32 {
        self.0.len() as u32
    }

    /// Returns true if no awakening effects are selected.
    #[inline]
    pub fn is_empty(&self) -> bool {
        self.0.is_empty()
    }

    /// The first resonance requires any three nodes.
    #[inline]
    pub fn has_resonance_3(&self) -> bool {
        self.count() >= 3
    }

    /// The second resonance requires all six nodes.
    #[inline]
    pub fn has_resonance_6(&self) -> bool {
        self.count() >= 6
    }

    #[inline]
    pub fn is_prefix(&self) -> bool {
        self.0.iter().copied().eq(1..=self.count() as u8)
    }
}

impl Serialize for AwakeningSelection {
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: Serializer,
    {
        self.0.serialize(serializer)
    }
}

#[derive(Deserialize)]
#[serde(untagged)]
enum RawAwakening {
    Rank(u32),
    List(Vec<u8>),
}

impl<'de> Deserialize<'de> for AwakeningSelection {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: Deserializer<'de>,
    {
        let raw = RawAwakening::deserialize(deserializer)?;
        match raw {
            RawAwakening::Rank(level) => {
                if level > 6 {
                    return Err(serde::de::Error::custom(format!(
                        "awakening level {level} exceeds maximum 6"
                    )));
                }
                Ok(Self::prefix(level))
            }
            RawAwakening::List(effects) => {
                Self::selected(effects).map_err(serde::de::Error::custom)
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::AwakeningSelection;

    #[test]
    fn selection_deserializes_into_sorted_unique_effect_indices() {
        let selected: AwakeningSelection = serde_json::from_str("[6,3,1]").unwrap();
        assert_eq!(serde_json::to_string(&selected).unwrap(), "[1,3,6]");
        assert!(selected.has_effect(6));
        assert_eq!(selected.count(), 3);
        assert!(!selected.is_prefix());

        // Integer rank deserialization
        let rank3: AwakeningSelection = serde_json::from_str("3").unwrap();
        assert_eq!(rank3.count(), 3);
        assert!(rank3.is_prefix());
        assert_eq!(serde_json::to_string(&rank3).unwrap(), "[1,2,3]");

        let rank0: AwakeningSelection = serde_json::from_str("0").unwrap();
        assert_eq!(rank0.count(), 0);
        assert!(rank0.is_empty());
        assert!(!rank3.is_empty());

        for invalid in [
            "[1,1]",
            "[0]",
            "[7]",
            "[1,2,3,4,5,6,1]",
            "[1.5]",
            "[true]",
            "7",
            "-1",
        ] {
            assert!(
                serde_json::from_str::<AwakeningSelection>(invalid).is_err(),
                "{invalid}"
            );
        }
    }

    #[test]
    fn resonance_milestones_depend_on_count_not_effect_identity() {
        // Sparse selection [3]: has Effect3, but does NOT activate resonance_3 or resonance_6
        let single_three = AwakeningSelection::selected([3]).unwrap();
        assert!(single_three.has_effect(3));
        assert!(!single_three.has_effect(1));
        assert!(!single_three.has_resonance_3());
        assert!(!single_three.has_resonance_6());

        // Sparse selection [1, 2, 4]: does NOT have Effect3, but DOES activate resonance_3 (count == 3)
        let three_without_three = AwakeningSelection::selected([1, 2, 4]).unwrap();
        assert!(!three_without_three.has_effect(3));
        assert!(three_without_three.has_resonance_3());
        assert!(!three_without_three.has_resonance_6());

        // Selection [6]: has Effect6, but does NOT activate resonance_6 (count == 1)
        let single_six = AwakeningSelection::selected([6]).unwrap();
        assert!(single_six.has_effect(6));
        assert!(!single_six.has_resonance_6());

        // Full selection [1, 2, 3, 4, 5, 6]: activates both resonance_3 and resonance_6
        let full = AwakeningSelection::prefix(6);
        assert!(full.has_resonance_3());
        assert!(full.has_resonance_6());
    }
}
