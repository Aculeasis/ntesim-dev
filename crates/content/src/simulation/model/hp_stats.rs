use serde::{Deserialize, Serialize};
#[derive(Clone, Debug, PartialEq, Eq, Deserialize, Serialize)]
#[serde(tag = "kind", content = "index", rename_all = "snake_case")]
pub enum GameHpStatRecipient {
    Actor(usize),
    Target(usize),
}
#[derive(Clone, Copy, Debug, PartialEq, Eq, Deserialize, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum GameHpStatCause {
    PartyMembership,
    BaseHp,
    Transfer,
    Nightmare,
    CombatExit,
}
/// Structural MaxHP settlement never contributes damage, healing or combat loss.
#[derive(Clone, Debug, PartialEq, Eq, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct GameStructuralHpChange {
    pub time_us: u64,
    pub source_actor_index: usize,
    pub recipient: GameHpStatRecipient,
    pub cause: GameHpStatCause,
    pub max_hp_before: u64,
    pub max_hp_after: u64,
    pub hp_before: u64,
    pub hp_after: u64,
}

impl GameHpStatCause {
    pub(crate) fn target_hp(self, hp: u64, before: u64, after: u64) -> Result<u64, String> {
        match self {
            Self::Nightmare if hp > 0 && after < before => {
                // Preserve the post-hit HP ratio, rounding ties up. Only hits kill.
                let scaled = u128::from(hp) * u128::from(after) + u128::from(before / 2);
                Ok(((scaled / u128::from(before)) as u64).max(1))
            }
            Self::Transfer | Self::CombatExit => Ok(hp.min(after)),
            _ => Err("invalid structural HP cause or target pool".into()),
        }
    }
}
