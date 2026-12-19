//! Explicit research workflows, trials, search and profiling; never strict readiness.
pub mod search;
pub mod synthetic;
pub mod teams;
pub mod trials;
pub mod verification;
use ntesim_content::simulation;
use ntesim_core::{action, combat, execution, formula, rng, scheduler, state};
pub use search::rotation as rotation_search;
pub use synthetic::rotation;
pub use teams::composition;
pub use trials::{batch, compare, cycle, game_batch};
pub use verification::tabular as tabular_verification;

pub use verification::timing as timing_verification;
