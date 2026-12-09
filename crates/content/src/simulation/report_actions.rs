//! Categories for reporting admitted inputs and settled damage.
use super::{
    PlayerInput,
    metadata::{
        InputActionRole, NormalizedActionPacketMetadata, PacketClassification, PrimaryActionSlot,
    },
};

pub fn admitted_action_kind(metadata: Option<&NormalizedActionPacketMetadata>) -> &'static str {
    if metadata.is_some_and(|item| item.action.input_role == Some(InputActionRole::Qte)) {
        return "qte";
    }
    match metadata.and_then(|item| item.action.primary_slot) {
        Some(PrimaryActionSlot::Normal) => "attack",
        Some(PrimaryActionSlot::Skill) => "skill",
        Some(PrimaryActionSlot::Ultimate) => "burst",
        None => "invoke",
    }
}

pub fn damage_action_kind(metadata: &NormalizedActionPacketMetadata) -> &'static str {
    if metadata.packet.packet_kind == PacketClassification::ArcChain {
        "arc"
    } else {
        admitted_action_kind(Some(metadata))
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
