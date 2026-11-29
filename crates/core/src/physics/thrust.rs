//! Ein Triebwerk: Schub-Multiplikator über der Luftdichte, Strombedarf, Treibstoff.
//! Spielcode: `MyThrusterBlockThrustComponent.CalculateForceMultiplier`, `CalculateConsumptionMultiplier`,
//! `MyEntityThrustComponent` (Strombedarf), `MyThrustDefinition.Init` (Standardwerte), `PowerAmountToFuel`.

use super::planet::G;
use crate::defs::ThrustDef;

/// Standardwerte der Definition, wenn die .sbc nichts angibt (`MyObjectBuilder_ThrustDefinition`).
pub struct Influence {
    pub min: f64,
    pub max: f64,
    pub eff_min: f64,
    pub eff_max: f64,
    pub needs_atmosphere: bool,
}

pub fn influence(t: &ThrustDef) -> Influence {
    Influence {
        min: t.min_planetary_influence.unwrap_or(0.0),
        max: t.max_planetary_influence.unwrap_or(1.0),
        eff_min: t.effectiveness_at_min_influence.unwrap_or(1.0),
        eff_max: t.effectiveness_at_max_influence.unwrap_or(1.0),
        needs_atmosphere: t.needs_atmosphere_for_influence.unwrap_or(false),
    }
}

/// Schub-Multiplikator bei Luftdichte `rho`; `has_atmosphere` = der nächste Planet hat eine Atmosphäre.
pub fn force_multiplier(t: &ThrustDef, rho: f64, has_atmosphere: bool) -> f64 {
    let i = influence(t);
    if i.needs_atmosphere && !has_atmosphere {
        return i.eff_min;
    }
    if i.max == i.min {
        return 1.0;
    }
    let x = ((rho - i.min) / (i.max - i.min)).clamp(0.0, 1.0);
    i.eff_min + (i.eff_max - i.eff_min) * x
}

/// Verbrauchsfaktor: `1 + ConsumptionFactorPerG · m / 9,81`. Das Spiel übergibt den Gravitations-*Multiplikator*
/// m (1 an der Oberfläche), nicht m/s² – deshalb wirkt der Faktor nur schwach.
pub fn consumption_multiplier(t: &ThrustDef, gravity_multiplier: f64) -> f64 {
    1.0 + t.consumption_factor_per_g.unwrap_or(0.0) * gravity_multiplier / G
}

/// Bedarf in MW bei Drossel `throttle` (0–1): Min · c + (Max · f · c − Min · c) · Drossel.
pub fn power_mw(t: &ThrustDef, force_mult: f64, cons_mult: f64, throttle: f64) -> f64 {
    let min = t.min_power_mw.unwrap_or(0.0) * cons_mult;
    let max = t.max_power_mw.unwrap_or(0.0) * force_mult * cons_mult;
    min + (max - min) * throttle.clamp(0.0, 1.0)
}

/// Treibstoff in L/s für `mw` Leistung: MW / (Efficiency · EnergyDensity).
pub fn fuel_lps(mw: f64, efficiency: f64, energy_density: f64) -> f64 {
    if efficiency <= 0.0 || energy_density <= 0.0 {
        return 0.0;
    }
    mw / (efficiency * energy_density)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Beispielwerte für den Test (keine Spieldaten)
    fn atmo() -> ThrustDef {
        ThrustDef {
            thruster_type: Some("Atmospheric".into()),
            force_magnitude_n: Some(6_480_000.0),
            max_power_mw: Some(16.8),
            min_power_mw: Some(0.000002),
            min_planetary_influence: Some(0.3),
            max_planetary_influence: Some(1.0),
            effectiveness_at_min_influence: Some(0.0),
            effectiveness_at_max_influence: Some(1.0),
            needs_atmosphere_for_influence: Some(true),
            consumption_factor_per_g: None,
            fuel: None,
        }
    }

    #[test]
    fn atmosphaerisch() {
        let t = atmo();
        assert_eq!(force_multiplier(&t, 1.0, true), 1.0);
        assert_eq!(force_multiplier(&t, 0.2, true), 0.0);
        assert!((force_multiplier(&t, 0.65, true) - 0.5).abs() < 1e-12);
        assert_eq!(force_multiplier(&t, 1.0, false), 0.0);
        assert!((power_mw(&t, 0.5, 1.0, 1.0) - 8.4).abs() < 1e-12);
    }

    #[test]
    fn wasserstoff_probe() {
        // großes H₂-Triebwerk: 7,5 MW, Efficiency 1, EnergyDensity 0,001556 → 4.820 L/s
        assert!((fuel_lps(7.5, 1.0, 0.001556) - 4820.05).abs() < 0.01);
    }
}
