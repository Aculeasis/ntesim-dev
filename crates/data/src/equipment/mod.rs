mod compiler;
mod group;

pub use compiler::DerivedStats;
pub(crate) use compiler::project_derived_stats;
pub(crate) use compiler::set_stats;
pub use compiler::{Request, TABLES, compile};
pub(crate) use group::weapon_group_binding;

#[cfg(test)]
pub(crate) mod tests;
