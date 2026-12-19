use crate::{
    damage_values, equipment,
    execution::ExecutionLimits,
    formula::Ratio,
    simulation::{
        ExactFraction, GameActionCommand, GameActorStaticStats, GameScenarioRequest,
        GearProcConfig, run_game_scenario,
    },
};
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use std::collections::{BTreeMap, BTreeSet};

mod decomposition;
mod model;
pub use decomposition::{BuildDecomposition, StatContribution, StatSource};
pub use model::{
    ActionProjection, ActionProjectionPolicy, ActorBuild, Compiled, GearProjection,
    GearProjectionPolicy, ProjectionPolicy, Request,
};
mod receipts;
pub(crate) use receipts::{integer, nearest_integer, ratio, receipt};
pub(crate) use receipts::{integral, native_fraction, native_scalar};
mod stats;
pub(crate) use stats::{CharacterStaticHp, project_max_hp};
pub use stats::{element_attribute, project};
mod actions;
#[cfg(test)]
use actions::project_actions;
pub(crate) use actions::project_actions_with_levels;
#[cfg(test)]
pub(crate) use actions::project_native_packet_coefficient;
pub(crate) use actions::supports_hp_packet;
pub(crate) use actions::{PacketCoefficientRequest, resolve_native_packet_coefficient};
mod gear;
#[cfg(test)]
pub(crate) use gear::standard as weapon_projections;
mod weapon_projection;
pub(crate) use gear::{proc_positions, project_gear};
pub(crate) use weapon_projection::{
    StaticHpContribution, StaticHpRequest, StudioStaticHpEvidence, WeaponParameters,
    add_base_hp_ratio, compile_weapon_values, equipped_item, finish_weapon_projection,
    integral_micros, native_description, require_nonexclusive, upgrade_description,
    weapon_seconds_to_us, weapon_wearer_item,
};
mod compiler;
mod public_actions;
pub(crate) mod skill_levels;
pub use public_actions::PublicAction;
pub mod studio;
mod studio_equipment;
pub use studio_equipment::EquipmentProjection;
pub mod studio_projection;
pub use compiler::{compile, run};

#[cfg(test)]
pub(crate) mod tests;
