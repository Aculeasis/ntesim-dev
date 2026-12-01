use super::ExactFraction;
use ntesim_core::combat::DamageKind;
use ntesim_data::native_action_metadata::{
    FieldState, NativeAbilityMetadata, NativeDamageEffectMetadata, NativeEvidence, RowState,
};
use std::collections::{BTreeMap, BTreeSet};

mod assumptions;
mod binding;
mod native;
mod research;
mod types;

pub(crate) use assumptions::{AssumptionDeps, TrackedAssumptions};
pub(crate) use binding::resolve_action_metadata_with_owner;
use binding::{
    owner_packet_semantics, owner_packet_semantics_tracked, resolve_action_packet_binding,
};
use native::native_fixed_crit_rate_tracked;
pub use native::resolve_action_metadata;
pub(crate) use native::{
    cached_packet_by_id, native_input_role, resolve_packet_for_action,
    resolve_packet_for_action_tracked, resolve_packet_metadata_tracked,
};
pub(crate) use research::{
    resolve_requested_action_packet, resolve_requested_action_packet_tracked,
};
pub use types::*;

#[cfg(test)]
use native::resolve_native_action_packet;
#[cfg(test)]
pub(crate) use native::resolve_packet_metadata;
#[cfg(test)]
mod tests;
