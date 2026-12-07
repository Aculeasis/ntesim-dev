pub mod build;
pub mod characters;
pub mod dsl;
#[cfg(feature = "performance-diagnostics")]
pub mod performance;
pub mod registry;
pub mod simulation;
pub use ntesim_contracts::{HypothesisDescription, HypothesisId};
use ntesim_core::{execution, formula, rng};
use ntesim_data::{damage_values, equipment};

pub(crate) const MAX_SAFE_INTEGER: u64 = 9_007_199_254_740_991;

mod callbacks;
mod gear;
pub(crate) mod modifiers;
mod runtime_api;
pub mod sets;
pub mod weapons;
