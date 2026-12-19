pub mod dispatch;
pub(crate) use crate::characters::lookup_kit;
mod characters;
mod resources;
pub mod traits;
pub(crate) use resources::validate_initial_resources;

pub use characters::*;
pub use dispatch::primary_packet;
pub(crate) use dispatch::*;
