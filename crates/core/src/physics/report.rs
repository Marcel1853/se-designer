//! Vollständige Flugauswertung einer Blaupause (Physik-Reiter der App, MCP-Server): Gelenke und angedockte Schiffe,
//! Ladung, Schub, Flammen, Schwerpunkt, Gyros, Gleichgewicht, Räder, Probleme.

use super::{self as physics, FlightInput, FlightReport};
use crate::blueprint::Blueprint;
use crate::catalog::Catalog;

/// Alles, was der Physik-Reiter zeigt
pub fn full(orig: &Blueprint, cat: &Catalog, mut input: FlightInput) -> FlightReport {
    let mut notes = Vec::new();
    // Gelenke verstellt, angedockte Schiffe auf Wunsch ohne Blöcke (Phase 31)
    let prepared = physics::joints::prepare(orig, cat, input.exclude_separate, &input.joints, &mut notes);
    let bp: &Blueprint = &prepared;
    // „Inhalt der Blaupause“: Masse aller Inventare (Phase 15)
    if matches!(input.cargo, physics::Cargo::Blueprint) {
        input.cargo = physics::Cargo::Mass { kg: bp.inventory_mass_kg(cat) };
    }
    let ship = physics::collect(bp, cat, &mut notes);
    let mut r = physics::analyze(&ship, cat, &input, notes);
    r.flame_hits = physics::flames::flame_hits(bp, cat);
    let props = physics::inertia::mass_props(bp, cat, r.cargo_kg);
    r.center_of_mass = props.com;
    r.center = props.center;
    let d = [props.com[0] - props.center[0], props.com[1] - props.center[1], props.com[2] - props.center[2]];
    let dot = |a: [f64; 3], b: [f64; 3]| a[0] * b[0] + a[1] * b[1] + a[2] * b[2];
    r.com_offset = [dot(d, physics::vec_cross(ship.forward, ship.up)), dot(d, ship.up), dot(d, ship.forward)];
    r.gyro = physics::gyro::analyze(bp, cat, &props, ship.forward, ship.up, input.target_180_s);
    // Gyro-Drehmoment je Achse (Gieren, Nicken, Rollen)
    let gyro_axes = r.gyro.as_ref().map(|g| [0, 1, 2].map(|k| g.axes.get(k).map_or(0.0, |a| a.torque_nm)));
    let right = physics::vec_cross(ship.forward, ship.up);
    let axes = [ship.up, right, ship.forward];
    let has_atm = r.planet.as_ref().is_some_and(|p| p.has_atmosphere);
    r.balance = physics::balance::analyze(&ship, props.com, &physics::dir_vectors(&ship), r.air_density, has_atm, axes, gyro_axes);
    r.rover = physics::rover::analyze(bp, cat, r.mass_kg, props.com, r.gravity_g, input.ground_friction, ship.forward, ship.up, gyro_axes.map(|g| (g[2], g[1])));
    let kind = physics::issues::kind_of(input.kind.as_deref(), bp.grids.first().is_some_and(|g| g.is_static), r.rover.is_some());
    r.kind = kind.to_string();
    r.issues = physics::issues::find(&ship, &r, kind);
    r
}
