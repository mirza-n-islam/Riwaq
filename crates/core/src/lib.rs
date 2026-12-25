//! Everything the Riwaq window and the wallpaper service must agree on.
pub mod dates;
pub mod dhikr;
pub mod paths;
pub mod prayer;
pub mod state;
pub mod texts;
pub mod weather;

pub use state::{Display, State, Status};
