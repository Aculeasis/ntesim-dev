pub mod build;
pub mod characters;
pub mod dsl;
#[cfg(feature = "performance-diagnostics")]
pub mod performance;
pub mod registry;
pub mod simulation;
use ntesim_core::{execution, formula, rng};
use ntesim_data::{damage_values, equipment};

use ntesim_contracts::MAX_SAFE_INTEGER;

mod callbacks;
mod gear;
pub(crate) mod modifiers;
mod runtime_api;
pub mod sets;
pub mod weapons;
