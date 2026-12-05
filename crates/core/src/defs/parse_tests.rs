//! Tests zu parse.rs (eigene Datei, damit parse.rs klein bleibt).

use super::*;
use crate::xml::parse;

#[test]
fn block_mit_doppelten_komponenten() {
    let root = parse(
        r#"<Definitions><CubeBlocks>
          <Definition xsi:type="MyObjectBuilder_ThrustDefinition">
            <Id><TypeId>Thrust</TypeId><SubtypeId>T</SubtypeId></Id>
            <CubeSize>Small</CubeSize><Size x="1" y="1" z="2" />
            <Components>
              <Component Subtype="SteelPlate" Count="1" />
              <Component Subtype="Thrust" Count="1" />
              <Component Subtype="SteelPlate" Count="2" />
            </Components>
            <ForceMagnitude>14400</ForceMagnitude>
          </Definition>
        </CubeBlocks></Definitions>"#,
    )
    .unwrap();
    let f = parse_definitions(&root);
    let b = &f.blocks[0];
    assert_eq!(b.size, Some([1, 1, 2]));
    assert_eq!(b.grid_size, Some(GridSize::Small));
    let t = b.component_totals();
    assert_eq!(t[0], ComponentAmount { subtype: "SteelPlate".into(), count: 3 });
    assert_eq!(b.thrust.as_ref().unwrap().force_magnitude_n, Some(14400.0));
    assert_eq!(b.thrust.as_ref().unwrap().min_planetary_influence, None);
}

#[test]
fn groesse_in_beiden_formen() {
    let root = parse(r#"<Definitions><CubeBlocks>
        <Definition><Id><TypeId>Ladder2</TypeId><SubtypeId /></Id><Size><X>1</X><Y>2</Y><Z>3</Z></Size></Definition>
        <Definition><Id><TypeId>A</TypeId><SubtypeId>B</SubtypeId></Id><Size x="3" y="2" z="1"/></Definition>
        </CubeBlocks></Definitions>"#).unwrap();
    let f = parse_definitions(&root);
    assert_eq!(f.blocks[0].id.subtype_id, "");
    assert_eq!(f.blocks[0].size, Some([1, 2, 3]));
    assert_eq!(f.blocks[1].size, Some([3, 2, 1]));
}

#[test]
fn planet_in_beiden_formen() {
    let a = parse(r#"<Definitions><Definition xsi:type="PlanetGeneratorDefinition"><Id><TypeId>PlanetGeneratorDefinition</TypeId><SubtypeId>A</SubtypeId></Id><SurfaceGravity>1.0</SurfaceGravity></Definition></Definitions>"#).unwrap();
    let b = parse(r#"<Definitions><PlanetGeneratorDefinitions><PlanetGeneratorDefinition><Id><TypeId>PlanetGeneratorDefinition</TypeId><SubtypeId>B</SubtypeId></Id></PlanetGeneratorDefinition></PlanetGeneratorDefinitions></Definitions>"#).unwrap();
    assert_eq!(parse_definitions(&a).planets[0].surface_gravity_g, Some(1.0));
    assert_eq!(parse_definitions(&b).planets[0].id.subtype_id, "B");
}

#[test]
fn rezept_alt_und_neu() {
    let root = parse(r#"<Definitions><Blueprints>
        <Blueprint><Id><TypeId>BlueprintDefinition</TypeId><SubtypeId>R</SubtypeId></Id>
          <Prerequisites><Item Amount="1000" TypeId="Ore" SubtypeId="Stone" /></Prerequisites>
          <Results><Item Amount="2.4" TypeId="Ingot" SubtypeId="Nickel" /></Results></Blueprint>
        <Blueprint><Id><TypeId>BlueprintDefinition</TypeId><SubtypeId>S</SubtypeId></Id>
          <Result Amount="1" TypeId="MyObjectBuilder_Component" SubtypeId="Construction" /></Blueprint>
        </Blueprints></Definitions>"#).unwrap();
    let f = parse_definitions(&root);
    assert_eq!(f.recipes[0].outputs[0].amount, 2.4);
    assert_eq!(f.recipes[1].outputs[0].type_id, "Component");
}
