//! Planet aus der Definition und dem Durchmesser: Gravitation und Luftdichte über der Höhe.
//! Formeln aus dem Spielcode, Fundstellen in `docs/analyse/physik-quellen.md` (Abschnitte 1–3).

use crate::defs::PlanetDef;
use serde::Serialize;

/// Standard für `GravityFalloffPower`, wenn die Definition keinen Wert hat (`MyPlanetGeneratorDefinition..ctor`).
pub const DEFAULT_FALLOFF: f64 = 7.0;
/// Erdbeschleunigung, mit der das Spiel g in m/s² umrechnet (`GetWorldGravity`).
pub const G: f64 = 9.81;
/// Ab dieser Stärke (in g) endet das Schwerefeld (`CalculateGravityLimit`).
const GRAVITY_CUTOFF_G: f64 = 0.05;

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct PlanetModel {
    pub id: String,
    /// Radius R = Durchmesser / 2 (Meeresspiegel, `AverageRadius`)
    pub radius_m: f64,
    pub min_radius_m: f64,
    pub max_radius_m: f64,
    /// Gravitation an der Oberfläche in g (`SurfaceGravity`)
    pub surface_g: f64,
    pub falloff: f64,
    pub has_atmosphere: bool,
    /// Luftdichte auf Höhe 0 (`Atmosphere/Density`)
    pub density: f64,
    /// Höhe über R, in der die Luftdichte 0 erreicht
    pub atmosphere_altitude_m: f64,
    /// Höhe über R, ab der die Gravitation 0 ist
    pub gravity_limit_altitude_m: f64,
}

impl PlanetModel {
    /// Fehlende Werte nimmt das Spiel aus den Konstruktoren: `MyPlanetGeneratorDefinition..ctor` (SurfaceGravity 1,
    /// GravityFalloffPower 7, HasAtmosphere false, HillParams 0/0) und `MyPlanetAtmosphere..ctor` (Density 1,
    /// LimitAltitude 2) – auch wenn `<Atmosphere>` nur teilweise ausgefüllt ist (z. B. Europa).
    pub fn new(def: &PlanetDef, diameter_m: f64) -> Self {
        let id = def.id.subtype_id.clone();
        let r = diameter_m / 2.0;
        let (hill_min, hill_max) = def.hill_params.unwrap_or((0.0, 0.0));
        let surface_g = def.surface_gravity_g.unwrap_or(1.0);
        let falloff = def.gravity_falloff_power.unwrap_or(DEFAULT_FALLOFF);
        let has_atmosphere = def.has_atmosphere.unwrap_or(false);
        let atm = def.atmosphere.as_ref();
        let (density, limit) = if has_atmosphere {
            (atm.and_then(|a| a.density).unwrap_or(1.0), atm.and_then(|a| a.limit_altitude).unwrap_or(2.0))
        } else {
            (0.0, 0.0)
        };
        let max_hill = hill_max * r;
        let max_radius_m = r + max_hill;
        let gravity_limit = if surface_g > GRAVITY_CUTOFF_G {
            max_radius_m * (surface_g / GRAVITY_CUTOFF_G).powf(1.0 / falloff)
        } else {
            max_radius_m
        };
        Self {
            id,
            radius_m: r,
            min_radius_m: r + hill_min * r,
            max_radius_m,
            surface_g,
            falloff,
            has_atmosphere,
            density,
            atmosphere_altitude_m: max_hill * limit,
            gravity_limit_altitude_m: gravity_limit - r,
        }
    }

    /// Gravitations-Multiplikator m(r) (`MySphericalNaturalGravityComponent.GetGravityMultiplier`).
    pub fn gravity_multiplier(&self, altitude_m: f64) -> f64 {
        let r = self.radius_m + altitude_m;
        if altitude_m > self.gravity_limit_altitude_m {
            0.0
        } else if r > self.max_radius_m {
            (r / self.max_radius_m).powf(-self.falloff)
        } else if r < self.min_radius_m {
            (r / self.min_radius_m).max(0.01)
        } else {
            1.0
        }
    }

    /// Gravitation in g.
    pub fn gravity_g(&self, altitude_m: f64) -> f64 {
        self.gravity_multiplier(altitude_m) * self.surface_g
    }

    /// Luftdichte (`MyPlanet.GetAirDensity`): linear von `density` auf Höhe 0 bis 0 auf `atmosphere_altitude_m`.
    pub fn air_density(&self, altitude_m: f64) -> f64 {
        if !self.has_atmosphere || self.atmosphere_altitude_m <= 0.0 {
            return 0.0;
        }
        self.density * (1.0 - altitude_m / self.atmosphere_altitude_m).clamp(0.0, 1.0)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::defs::{Atmosphere, DefId};

    fn earth() -> PlanetDef {
        PlanetDef {
            id: DefId::new("PlanetGeneratorDefinition", "EarthLike"),
            display_name: None,
            surface_gravity_g: Some(1.0),
            gravity_falloff_power: None,
            has_atmosphere: Some(true),
            atmosphere: Some(Atmosphere { breathable: None, oxygen_density: None, density: Some(1.0), limit_altitude: Some(2.0), max_wind_speed: None }),
            hill_params: Some((-0.02, 0.12)),
        }
    }

    #[test]
    fn fehlende_atmosphaerenwerte_wie_im_spiel() {
        // Europa: HasAtmosphere true, <Atmosphere> ohne Density/LimitAltitude
        let mut d = earth();
        d.atmosphere = Some(Atmosphere { breathable: Some(false), oxygen_density: Some(0.0), density: None, limit_altitude: None, max_wind_speed: Some(30.0) });
        let p = PlanetModel::new(&d, 120_000.0);
        assert_eq!(p.density, 1.0);
        assert!((p.atmosphere_altitude_m - 14_400.0).abs() < 1e-6);
    }

    #[test]
    fn erdaehnlich_120km() {
        let p = PlanetModel::new(&earth(), 120_000.0);
        assert_eq!(p.radius_m, 60_000.0);
        assert!((p.atmosphere_altitude_m - 14_400.0).abs() < 1e-6);
        assert!((p.air_density(7_200.0) - 0.5).abs() < 1e-9);
        assert_eq!(p.air_density(20_000.0), 0.0);
        assert_eq!(p.gravity_g(0.0), 1.0);
        // über den Bergen: (r / MaxRadius)^-7
        let r = 60_000.0 + 10_000.0;
        assert!((p.gravity_g(10_000.0) - (r / 67_200.0f64).powf(-7.0)).abs() < 1e-12);
        // Grenze: dort 0,05 g
        let lim = p.gravity_limit_altitude_m;
        assert!((p.gravity_g(lim - 1e-6) - 0.05).abs() < 1e-6);
        assert_eq!(p.gravity_g(lim + 1.0), 0.0);
    }
}
