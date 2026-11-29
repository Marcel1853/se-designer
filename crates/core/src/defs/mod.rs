//! Spiel-Definitionen (Blöcke, Komponenten, Rezepte, Planeten).

mod parse;
mod types;

pub use parse::{parse_definitions, strip_ob};
pub use types::*;
