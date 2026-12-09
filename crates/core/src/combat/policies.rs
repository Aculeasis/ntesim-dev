use super::*;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum DamageKind {
    Elemental,
    Mental,
    True,
}

impl DamageKind {
    pub fn uses_defense(self) -> bool {
        matches!(self, Self::Elemental)
    }
    pub fn uses_standard_modifiers(self) -> bool {
        !matches!(self, Self::True)
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum CritRule {
    Normal,
    None,
    Fixed50,
    Fixed100,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum SnapshotPolicy {
    AtCast,
    AtApplication,
    Dynamic,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum StackingPolicy {
    ReplaceBySource,
    ReplaceByTarget,
    AddStacks { max_stacks: u32 },
}
