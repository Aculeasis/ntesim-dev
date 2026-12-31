//! Permanent authored combat modifiers, separate from native stat attributes.
use super::{ExactFraction, Ratio};
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

#[derive(Clone, Debug, Deserialize, Serialize, PartialEq, Eq)]
#[serde(default, deny_unknown_fields)]
pub struct CombatModifiers {
    pub attack_damage_bonus: Ratio,
    pub skill_damage_bonus: Ratio,
    pub burst_damage_bonus: Ratio,
    pub summon_damage_bonus: Ratio,
    pub resistance_penetration: Ratio,
    /// Sparse overrides: an explicit zero replaces the common authored value.
    pub channel_penetration: BTreeMap<String, Ratio>,
}

impl Default for CombatModifiers {
    fn default() -> Self {
        Self {
            attack_damage_bonus: Ratio::zero(),
            skill_damage_bonus: Ratio::zero(),
            burst_damage_bonus: Ratio::zero(),
            summon_damage_bonus: Ratio::zero(),
            resistance_penetration: Ratio::zero(),
            channel_penetration: BTreeMap::new(),
        }
    }
}

impl CombatModifiers {
    pub fn is_empty(&self) -> bool {
        self.attack_damage_bonus.numerator == 0
            && self.skill_damage_bonus.numerator == 0
            && self.burst_damage_bonus.numerator == 0
            && self.summon_damage_bonus.numerator == 0
            && self.resistance_penetration.numerator == 0
            && self.channel_penetration.is_empty()
    }

    pub(crate) fn validate(&self) -> Result<(), String> {
        for value in [
            self.attack_damage_bonus,
            self.skill_damage_bonus,
            self.burst_damage_bonus,
            self.summon_damage_bonus,
            self.resistance_penetration,
        ] {
            ExactFraction::from_ratio(value)?;
        }
        for (channel, value) in &self.channel_penetration {
            if !matches!(
                channel.as_str(),
                "NATURE" | "CHAOS" | "COSMOS" | "INCANTATION" | "LAKSHANA" | "PSYCHE" | "MENTAL"
            ) {
                return Err(format!("unsupported penetration channel {channel}"));
            }
            ExactFraction::from_ratio(*value)?;
        }
        Ok(())
    }

    pub(crate) fn penetration(&self, channel: &str) -> Result<ExactFraction, String> {
        if self.channel_penetration.is_empty() {
            return ExactFraction::from_ratio(self.resistance_penetration);
        }
        let channel = channel
            .strip_prefix("ECharacterElementType::CHARACTER_ELEMENT_TYPE_")
            .unwrap_or(channel);
        ExactFraction::from_ratio(
            self.channel_penetration
                .get(channel)
                .copied()
                .unwrap_or(self.resistance_penetration),
        )
    }

    pub(crate) fn damage_bonus(
        &self,
        packet: &crate::simulation::metadata::PacketMetadata,
    ) -> Result<ExactFraction, String> {
        // Requests validate every ratio before execution. The usual build has
        // no authored packet bonuses, so it need not classify each live hit.
        if !packet.damage_kind.uses_standard_modifiers()
            || (self.attack_damage_bonus.numerator == 0
                && self.skill_damage_bonus.numerator == 0
                && self.burst_damage_bonus.numerator == 0
                && self.summon_damage_bonus.numerator == 0)
        {
            return Ok(ExactFraction::default());
        }
        let categories = packet.damage_categories();
        let mut bonus = ExactFraction::default();
        for (eligible, value) in [
            (categories.attack, self.attack_damage_bonus),
            (categories.skill, self.skill_damage_bonus),
            (categories.burst, self.burst_damage_bonus),
            (
                packet
                    .semantic_tags
                    .contains(crate::characters::packet_semantics::SUMMON_DAMAGE_TAG),
                self.summon_damage_bonus,
            ),
        ] {
            if eligible && value.numerator != 0 {
                bonus = bonus.add(ExactFraction::from_ratio(value)?)?;
            }
        }
        Ok(bonus)
    }
}
