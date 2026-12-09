//! Categories for reporting admitted inputs and settled damage.
use super::{
    PlayerInput,
    metadata::{
        InputActionRole, NormalizedActionPacketMetadata, PacketClassification, PrimaryActionSlot,
    },
};

pub fn admitted_action_kind(metadata: Option<&NormalizedActionPacketMetadata>) -> &'static str {
    admitted_kind(
        metadata.and_then(|item| item.action.input_role),
        metadata.and_then(|item| item.action.primary_slot),
    )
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
