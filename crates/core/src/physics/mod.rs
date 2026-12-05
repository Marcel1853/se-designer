//! Physik (Phase 4): Masse, Schub je Richtung, Schweben über einem Planeten, Strom und Wasserstoff.
//!
//! Alle Formeln stammen aus den .sbc bzw. dem Spielcode, Fundstellen in `docs/analyse/physik-quellen.md`.
//! Was der Rechner nicht weiß, steht als Annahme in [`Note`] und wird im UI gezeigt. Mod-Skripte werden nicht
//! simuliert (betroffene Mods stehen in `FlightReport::script_mods`).

pub mod diameters;
pub mod flames;
pub mod flame_mesh;
mod flight;
pub mod balance;
pub mod gyro;
pub mod inertia;
pub mod planet;
pub mod rover;
mod ship;
pub mod thrust;
pub mod issues;
pub mod joints;
pub mod report;
pub mod reference;

pub use flight::{analyze, dir_vectors, Cargo, DirResult, FlightInput, FlightReport, HoverResult, PowerResult, Traffic, DIRECTIONS};
pub use planet::PlanetModel;
pub use ship::{collect, Ship, Thruster};

use serde::Serialize;

/// Hinweis für das UI: Schlüssel (i18n `physics.note.<key>`) und Wert.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Note {
    pub key: String,
    pub value: String,
    /// true = erfundener/angenommener Wert, false = Hinweis
    pub assumed: bool,
}

impl Note {
    pub fn assumed(key: &str, value: impl Into<String>) -> Self {
        Self { key: key.into(), value: value.into(), assumed: true }
    }
    pub fn info(key: &str, value: impl Into<String>) -> Self {
        Self { key: key.into(), value: value.into(), assumed: false }
    }
}

pub type V3 = [f64; 3];

/// Kreuzprodukt (für die App-Hülle)
pub fn vec_cross(a: V3, b: V3) -> V3 {
    vec::cross(a, b)
}

pub(crate) mod vec {
    use super::V3;
    pub fn dot(a: V3, b: V3) -> f64 {
        a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
    }
    pub fn cross(a: V3, b: V3) -> V3 {
        [a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0]]
    }
    pub fn add(a: V3, b: V3) -> V3 {
        [a[0] + b[0], a[1] + b[1], a[2] + b[2]]
    }
    pub fn scale(a: V3, s: f64) -> V3 {
        [a[0] * s, a[1] * s, a[2] * s]
    }
    pub fn norm(a: V3) -> V3 {
        let l = dot(a, a).sqrt();
        if l > 1e-12 { scale(a, 1.0 / l) } else { a }
    }
}
