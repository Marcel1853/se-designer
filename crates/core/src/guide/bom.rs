//! Stückliste: Komponenten aus den Blockdefinitionen, optional Barren und Erz über die Rezepte (Blueprints.sbc).
//!
//! Spielcode (Fundstellen in docs/analyse/bauanleitung-quellen.md):
//! - Assembler: Barren = Rezept-Eingang / AssemblerEfficiencyMultiplier der Welt, außer das Rezept hat
//!   `IgnoreEfficiencyMultiplier` (`MyAssembler.GetEfficiencyMultiplierForBlueprint`). Standard der Welt: 3.
//! - Raffinerie: Barren = Erz · Rezept-Ergebnis · MaterialEfficiency · Effectiveness
//!   (`MyRefinery.ChangeRequirementsToResults`); Effectiveness = Produkt der Modifier der Ausbeute-Module.

use crate::blueprint::Block;
use crate::catalog::{Catalog, LocalizedName};
use crate::defs::RecipeDef;
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct BomInput {
    /// Assembler-Effizienz der Welt (Realistisch 1, Standard 3, 10)
    pub assembler_efficiency: f64,
    /// SubtypeId der Raffinerie (Feld `MaterialEfficiency`); None = erste Vanilla-Raffinerie „LargeRefinery“
    pub refinery: Option<String>,
    /// Anzahl Ausbeute-Module an der Raffinerie
    pub yield_modules: u32,
}

impl Default for BomInput {
    fn default() -> Self {
        Self { assembler_efficiency: 3.0, refinery: None, yield_modules: 0 }
    }
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct BomLine {
    /// „Component/SteelPlate“, „Ingot/Iron“, „Ore/Iron“
    pub id: String,
    pub name: LocalizedName,
    pub amount: f64,
    pub mass_kg: Option<f64>,
}

#[derive(Debug, Clone, Default, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct BomReport {
    pub components: Vec<BomLine>,
    pub ingots: Vec<BomLine>,
    pub ores: Vec<BomLine>,
    /// Blöcke ohne Definition (Mod nicht geladen)
    pub unknown_blocks: Vec<String>,
    /// Komponenten bzw. Barren ohne passendes Rezept
    pub no_recipe: Vec<String>,
    /// Raffinerie und Ausbeute (MaterialEfficiency · Effectiveness), so wie gerechnet
    pub refinery: Option<String>,
    pub refinery_yield: f64,
}

/// Rezept, das genau `type_id/subtype` herstellt (ein Ergebnis); bevorzugt gleiche SubtypeId wie das Rezept
/// bzw. als Eingang (Erz „Iron“ → Barren „Iron“), sonst alphabetisch erstes.
fn recipe_for<'a>(cat: &'a Catalog, type_id: &str, subtype: &str, input_type: Option<&str>) -> Option<&'a RecipeDef> {
    let mut found: Vec<&RecipeDef> = cat
        .recipes
        .values()
        .map(|(r, _)| r)
        .filter(|r| r.outputs.len() == 1 && r.outputs[0].type_id == type_id && r.outputs[0].subtype_id == subtype && r.outputs[0].amount > 0.0)
        .filter(|r| input_type.is_none_or(|t| r.inputs.len() == 1 && r.inputs[0].type_id == t))
        .collect();
    found.sort_by_key(|r| {
        let same = r.id.subtype_id == subtype || r.inputs.first().is_some_and(|i| i.subtype_id == subtype);
        (!same, r.id.subtype_id.clone())
    });
    found.into_iter().next()
}

fn item_name(cat: &Catalog, type_id: &str, subtype: &str) -> (LocalizedName, Option<f64>) {
    if type_id == "Component" {
        if let Some((c, _)) = cat.components.get(subtype) {
            return (cat.localized_name(c.display_name.as_deref(), subtype), c.mass_kg);
        }
    }
    match cat.items.iter().find(|i| i.id.type_id == type_id && i.id.subtype_id == subtype) {
        Some(i) => (cat.localized_name(i.display_name.as_deref(), subtype), i.mass_kg),
        None => (cat.localized_name(None, subtype), None),
    }
}

fn lines(cat: &Catalog, type_id: &str, map: BTreeMap<String, f64>) -> Vec<BomLine> {
    let mut v: Vec<BomLine> = map
        .into_iter()
        .map(|(sub, amount)| {
            let (name, mass) = item_name(cat, type_id, &sub);
            BomLine { id: format!("{type_id}/{sub}"), name, amount, mass_kg: mass.map(|m| m * amount) }
        })
        .collect();
    v.sort_by(|a, b| b.amount.total_cmp(&a.amount).then(a.id.cmp(&b.id)));
    v
}

/// Ausbeute der Raffinerie: (Name, MaterialEfficiency · Modifier^Module)
fn refinery_yield(cat: &Catalog, input: &BomInput) -> (Option<String>, f64) {
    let want = input.refinery.as_deref().unwrap_or("LargeRefinery");
    let eff = cat
        .blocks
        .iter()
        .filter(|(id, _)| id.type_id == "Refinery")
        .find(|(id, _)| id.subtype_id == want)
        .and_then(|(id, (d, _))| Some((id.subtype_id.clone(), d.fields.get("MaterialEfficiency")?.trim().parse::<f64>().ok()?)));
    let module = cat
        .blocks
        .get(&crate::defs::DefId::new("UpgradeModule", "LargeEffectivenessModule"))
        .into_iter()
        .chain(cat.blocks.values())
        .flat_map(|(d, _)| d.upgrades.iter())
        .find(|(t, _, kind)| t == "Effectiveness" && kind == "Multiplicative")
        .map(|(_, m, _)| *m)
        .unwrap_or(1.0);
    match eff {
        Some((name, e)) => (Some(name), e * module.powi(input.yield_modules as i32)),
        None => (None, 0.0),
    }
}

pub fn bill<'a>(blocks: impl IntoIterator<Item = &'a Block>, cat: &Catalog, input: &BomInput) -> BomReport {
    let mut report = BomReport::default();
    let mut comps: BTreeMap<String, f64> = BTreeMap::new();
    for b in blocks {
        let id = b.def_id();
        match cat.blocks.get(&id) {
            Some((d, _)) => {
                for c in &d.components {
                    *comps.entry(c.subtype.clone()).or_default() += f64::from(c.count);
                }
            }
            None => {
                let k = format!("{}/{}", id.type_id, id.subtype_id);
                if !report.unknown_blocks.contains(&k) {
                    report.unknown_blocks.push(k);
                }
            }
        }
    }
    let eff = if input.assembler_efficiency > 0.0 { input.assembler_efficiency } else { 1.0 };
    let mut ingots: BTreeMap<String, f64> = BTreeMap::new();
    let mut ores: BTreeMap<String, f64> = BTreeMap::new();
    for (c, n) in &comps {
        match recipe_for(cat, "Component", c, None) {
            Some(r) => {
                let per = r.outputs[0].amount;
                let m = if r.ignore_efficiency { 1.0 } else { eff };
                for i in &r.inputs {
                    let amount = n * i.amount / per / m;
                    let map = if i.type_id == "Ore" { &mut ores } else { &mut ingots };
                    *map.entry(i.subtype_id.clone()).or_default() += amount;
                }
            }
            None => report.no_recipe.push(format!("Component/{c}")),
        }
    }
    let (name, y) = refinery_yield(cat, input);
    report.refinery = name;
    report.refinery_yield = y;
    for (ing, n) in &ingots {
        match recipe_for(cat, "Ingot", ing, Some("Ore")) {
            Some(r) if y > 0.0 => {
                let per_ore = r.outputs[0].amount / r.inputs[0].amount * y;
                *ores.entry(r.inputs[0].subtype_id.clone()).or_default() += n / per_ore;
            }
            _ => report.no_recipe.push(format!("Ingot/{ing}")),
        }
    }
    report.components = lines(cat, "Component", comps);
    report.ingots = lines(cat, "Ingot", ingots);
    report.ores = lines(cat, "Ore", ores);
    report
}
