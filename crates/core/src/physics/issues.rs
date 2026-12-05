//! Probleme-Liste (Phase 23, Anregung: SE2-Prototyp „Virtual Shipyard“): aus dem fertigen Flugbericht die Punkte,
//! an denen das Schiff im Spiel scheitern würde (Fehler) oder knapp ist (Warnung). Jede Meldung hat eine Kennung für
//! die Übersetzung und einen Wert für den Text. Stationen werden nur auf Strom geprüft; bei Fahrzeugen zählen Räder
//! statt Schub nach oben und Landefüße (Flugwerte nur, wenn Triebwerke verbaut sind).

use super::flight::{FlightReport, Traffic};
use super::ship::Ship;
use super::thrust;
use serde::Serialize;

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Issue {
    /// Kennung, z. B. „noThrustUp“
    pub code: &'static str,
    /// „error“ oder „warn“
    pub severity: &'static str,
    pub value: String,
}

fn issue(code: &'static str, severity: &'static str, value: impl Into<String>) -> Issue {
    Issue { code, severity, value: value.into() }
}

/// `kind`: „ship“, „rover“ oder „station“ (siehe [`kind_of`])
pub fn find(ship: &Ship, r: &FlightReport, kind: &str) -> Vec<Issue> {
    let is_static = kind == "station";
    let rover = kind == "rover";
    let mut out = Vec::new();
    let p = &r.power;
    let needs_power = p.full_mw > 0.0 || p.consumers_max_mw > 0.0 || r.gyro.as_ref().is_some_and(|g| g.count > 0);
    if p.generation_mw <= 0.0 && p.battery_mwh <= 0.0 && needs_power {
        out.push(issue("noPower", "error", ""));
    }
    if is_static {
        return out;
    }
    if rover && r.rover.is_none() {
        out.push(issue("noWheels", "error", ""));
    }
    // Flugwerte: beim Raumschiff immer, beim Fahrzeug nur mit Triebwerken
    let flies = !rover || r.thrusters > 0;
    if r.thrusters == 0 && r.rover.is_none() && !rover {
        out.push(issue("noThrusters", "error", ""));
    } else if flies && !rover && r.liftoff_vacuum_g.is_none() && r.liftoff_air_g.is_none() && r.rover.is_none() {
        out.push(issue("noThrustUp", "error", ""));
    }
    if let Some(pl) = &r.planet {
        if r.gravity_g > 0.0 && r.thrusters > 0 && r.rover.is_none() && !rover {
            match r.traffic {
                Traffic::Red => out.push(issue("cantLift", "error", pl.id.clone())),
                Traffic::Yellow => out.push(issue("weakLift", "warn", pl.id.clone())),
                _ => {}
            }
        }
    }
    if r.gyro.as_ref().is_none_or(|g| g.count == 0) {
        // Fahrzeuge lenken mit den Rädern; Gyros braucht nur, was fliegt
        if !rover {
            out.push(issue("noGyros", "error", ""));
        }
    } else if let Some(g) = &r.gyro {
        // fehlende Gyros für die Wunsch-Drehzeit: kleinste Zahl über alle Gyro-Arten
        if let Some(extra) = g.needs.iter().filter_map(|n| n.extra).filter(|&e| e > 0).min() {
            out.push(issue("fewGyros", "warn", format!("{}|{}", extra, g.target_180_s)));
        }
    }
    if r.reference_cockpit.is_none() {
        out.push(issue("noCockpit", "warn", ""));
    }
    if p.h2_full_lps > 0.0 && p.h2_tank_l <= 0.0 {
        out.push(issue("h2NoTank", "warn", ""));
    }
    // Triebwerke, die in der gewählten Umgebung (fast) nichts schieben
    let atm = r.planet.as_ref().is_some_and(|pl| pl.has_atmosphere);
    let weak = |kind: &str| ship.thrusters.iter().filter(|t| t.kind == kind && thrust::force_multiplier(&t.def, r.air_density, atm) < 0.3).count();
    let atmo = weak("Atmospheric");
    if atmo > 0 {
        out.push(issue("atmoNoAir", "warn", atmo.to_string()));
    }
    let ion = weak("Ion");
    if ion > 0 {
        out.push(issue("ionInAir", "warn", ion.to_string()));
    }
    if ship.landing_gear == 0 && r.rover.is_none() && !rover {
        out.push(issue("noLandingGear", "warn", ""));
    }
    out
}

/// Art aus der Wahl des Nutzers bzw. den Blöcken: statisches Hauptgrid = Station, Räder = Fahrzeug, sonst Raumschiff
pub fn kind_of(declared: Option<&str>, is_static: bool, has_wheels: bool) -> &'static str {
    match declared {
        _ if is_static => "station",
        Some("station") => "station",
        Some("rover") => "rover",
        Some("ship") => "ship",
        _ if has_wheels => "rover",
        _ => "ship",
    }
}
