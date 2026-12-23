//! Categories for reporting admitted inputs and settled damage.
use super::{
    PlayerInput,
    metadata::{
        InputActionRole, NormalizedActionPacketMetadata, PacketClassification, PrimaryActionSlot,
    },
};

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ActorDamage {
    pub total: u128,
    pub mental: u128,
    pub hits: u64,
}

impl ActorDamage {
    pub fn record(&mut self, amount: u128, hits: u64, mental: bool) -> Result<(), String> {
        self.total = self
            .total
            .checked_add(amount)
            .ok_or("rounded observation overflow")?;
        self.hits = self.hits.checked_add(hits).ok_or("hit count overflow")?;
        if mental {
            // A subset of the checked total, including overkill.
            self.mental += amount;
        }
        Ok(())
    }
}

pub fn admitted_action_kind(metadata: &NormalizedActionPacketMetadata) -> &'static str {
    admitted_kind(metadata.action.input_role, metadata.action.primary_slot)
}

pub(crate) fn admitted_kind(
    role: Option<InputActionRole>,
    slot: Option<PrimaryActionSlot>,
) -> &'static str {
    if role == Some(InputActionRole::Qte) {
        return "qte";
    }
    match slot {
        Some(PrimaryActionSlot::Normal) => "attack",
        Some(PrimaryActionSlot::Skill) => "skill",
        Some(PrimaryActionSlot::Ultimate) => "burst",
        None => "invoke",
    }
}

pub fn damage_action_kind(metadata: &NormalizedActionPacketMetadata) -> &'static str {
    damage_kind(
        metadata.packet.packet_kind,
        metadata.action.input_role,
        metadata.action.primary_slot,
    )
}

pub(crate) fn damage_kind(
    packet: PacketClassification,
    role: Option<InputActionRole>,
    slot: Option<PrimaryActionSlot>,
) -> &'static str {
    if packet == PacketClassification::ArcChain {
        "arc"
    } else {
        admitted_kind(role, slot)
    }
}

pub fn player_action_kind(input: PlayerInput) -> &'static str {
    match input {
        PlayerInput::Special => "special",
        PlayerInput::Dash => "dash",
        PlayerInput::Arc => "arc",
        PlayerInput::Jump => "jump",
    }
}
