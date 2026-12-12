use super::ExactFraction;
use ntesim_core::combat::DamageKind;
use ntesim_data::native_action_metadata::{
    FieldState, NativeAbilityMetadata, NativeDamageEffectMetadata, NativeEvidence, RowState,
};
use std::collections::{BTreeMap, BTreeSet};

fn classify_damage_type(raw_type: &str) -> Option<(DamageKind, Option<DamageElement>)> {
    Some(match raw_type {
        "EExecutionDamageTypeEX::DAMAGE_TYPE_COSMOS" => {
            (DamageKind::Elemental, Some(DamageElement::Cosmos))
        }
        "EExecutionDamageTypeEX::DAMAGE_TYPE_NATURE" => {
            (DamageKind::Elemental, Some(DamageElement::Nature))
        }
        "EExecutionDamageTypeEX::DAMAGE_TYPE_CHAOS" => {
            (DamageKind::Elemental, Some(DamageElement::Chaos))
        }
        "EExecutionDamageTypeEX::DAMAGE_TYPE_INCANTATION" => {
            (DamageKind::Elemental, Some(DamageElement::Incantation))
        }
        "EExecutionDamageTypeEX::DAMAGE_TYPE_LAKSHANA" => {
            (DamageKind::Elemental, Some(DamageElement::Lakshana))
        }
        "EExecutionDamageTypeEX::DAMAGE_TYPE_PSYCHE" => {
            (DamageKind::Elemental, Some(DamageElement::Psyche))
        }
        "EExecutionDamageTypeEX::DAMAGE_TYPE_PSYCHICALLY" => (DamageKind::Mental, None),
        "EExecutionDamageTypeEX::DAMAGE_TYPE_TRUE" => (DamageKind::True, None),
        "EExecutionDamageTypeEX::DAMAGE_TYPE_NORMAL" => {
            (DamageKind::Elemental, Some(DamageElement::Physical))
        }
        _ => return None,
    })
}

mod binding;
mod native;
mod research;
mod types;

pub(crate) use binding::resolve_action_metadata_with_owner;
use binding::{owner_packet_semantics, resolve_action_packet_binding};
use native::native_fixed_crit_rate;
pub use native::resolve_action_metadata;
pub(crate) use native::{
    cached_packet_by_id, native_input_role, resolve_packet_for_action, resolve_packet_metadata,
};
pub(crate) use research::resolve_requested_action_packet;
pub use types::*;

#[cfg(test)]
use native::resolve_native_action_packet;
#[cfg(test)]
mod tests;
