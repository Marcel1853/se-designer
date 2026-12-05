//! Rad-Grid als XML (Teil von wheels.rs): Quaternion, Grid-Schnipsel, `<TopBlockId>` setzen.

use super::{cross, norm, scale};
use crate::blueprint::Pose;
use crate::defs::GridSize;
use crate::xml::lossless::{element_from_snippet, LElement, LNode};

/// Quaternion (x, y, z, w) einer Drehung mit Zeilen rechts, oben, hinten (`Quaternion.CreateFromRotationMatrix`)
pub(super) fn quat(p: &Pose) -> [f64; 4] {
    let f = norm(p.forward);
    let u = norm(p.up);
    let r = cross(f, u);
    let b = scale(f, -1.0);
    let m = [r, u, b]; // m[i][j] = M(i+1)(j+1)
    let tr = m[0][0] + m[1][1] + m[2][2];
    if tr > 0.0 {
        let s = (tr + 1.0).sqrt();
        let w = s * 0.5;
        let s = 0.5 / s;
        [(m[1][2] - m[2][1]) * s, (m[2][0] - m[0][2]) * s, (m[0][1] - m[1][0]) * s, w]
    } else if m[0][0] >= m[1][1] && m[0][0] >= m[2][2] {
        let s = (1.0 + m[0][0] - m[1][1] - m[2][2]).sqrt();
        let i = 0.5 / s;
        [0.5 * s, (m[0][1] + m[1][0]) * i, (m[0][2] + m[2][0]) * i, (m[1][2] - m[2][1]) * i]
    } else if m[1][1] > m[2][2] {
        let s = (1.0 + m[1][1] - m[0][0] - m[2][2]).sqrt();
        let i = 0.5 / s;
        [(m[1][0] + m[0][1]) * i, 0.5 * s, (m[2][1] + m[1][2]) * i, (m[2][0] - m[0][2]) * i]
    } else {
        let s = (1.0 + m[2][2] - m[0][0] - m[1][1]).sqrt();
        let i = 0.5 / s;
        [(m[2][0] + m[0][2]) * i, (m[2][1] + m[1][2]) * i, 0.5 * s, (m[0][1] - m[1][0]) * i]
    }
}

fn f(v: f64) -> String {
    format!("{}", v as f32)
}

/// XML eines Rad-Grids wie in echten Blaupausen (ohne Geschwindigkeiten).
#[allow(clippy::too_many_arguments)]
pub(super) fn wheel_grid_xml(ind: &str, grid_id: u64, block_id: u64, gs: GridSize, wheel_subtype: &str, pose: &Pose, color: &str, skin: Option<&str>) -> String {
    top_grid_xml(ind, grid_id, block_id, gs, "Wheel", wheel_subtype, pose, color, skin)
}

/// XML eines Grids mit einem Oberteil (Rad, Rotorkopf, Scharnierkopf, Kolbenkopf) bei Min 0 ohne Drehung.
#[allow(clippy::too_many_arguments)]
pub(in crate::blueprint::edit) fn top_grid_xml(ind: &str, grid_id: u64, block_id: u64, gs: GridSize, type_id: &str, wheel_subtype: &str, pose: &Pose, color: &str, skin: Option<&str>) -> String {
    let i = |n: usize| format!("{ind}{}", "  ".repeat(n));
    let q = quat(pose);
    let size = if gs == GridSize::Large { "Large" } else { "Small" };
    let skin = skin.map(|s| format!("{}<SkinSubtypeId>{s}</SkinSubtypeId>", i(4))).unwrap_or_default();
    format!(
        "<CubeGrid>{i1}<SubtypeName />{i1}<EntityId>{grid_id}</EntityId>{i1}<PersistentFlags>CastShadows InScene</PersistentFlags>{i1}<Name>{grid_id}</Name>\
{i1}<PositionAndOrientation>{i2}<Position x=\"{px}\" y=\"{py}\" z=\"{pz}\" />{i2}<Forward x=\"{fx}\" y=\"{fy}\" z=\"{fz}\" />{i2}<Up x=\"{ux}\" y=\"{uy}\" z=\"{uz}\" />\
{i2}<Orientation>{i3}<X>{qx}</X>{i3}<Y>{qy}</Y>{i3}<Z>{qz}</Z>{i3}<W>{qw}</W>{i2}</Orientation>{i1}</PositionAndOrientation>\
{i1}<LocalPositionAndOrientation xsi:nil=\"true\" />{i1}<GridSizeEnum>{size}</GridSizeEnum>{i1}<CubeBlocks>\
{i2}<MyObjectBuilder_CubeBlock xsi:type=\"MyObjectBuilder_{type_id}\">{i3}<SubtypeName>{wheel_subtype}</SubtypeName>{i3}<EntityId>{block_id}</EntityId>{i3}{color}{skin}\
{i2}</MyObjectBuilder_CubeBlock>{i1}</CubeBlocks>{i1}<DisplayName>{size} Grid {n}</DisplayName>{i1}<DestructibleBlocks>true</DestructibleBlocks>\
{i1}<CreatePhysics>false</CreatePhysics>{i1}<EnableSmallToLargeConnections>false</EnableSmallToLargeConnections>{i1}<IsRespawnGrid>false</IsRespawnGrid>\
{i1}<LocalCoordSys>0</LocalCoordSys>{i1}<TargetingTargets />{i0}</CubeGrid>",
        i0 = i(0),
        i1 = i(1),
        i2 = i(2),
        i3 = i(3),
        px = f(pose.position[0]),
        py = f(pose.position[1]),
        pz = f(pose.position[2]),
        fx = f(pose.forward[0]),
        fy = f(pose.forward[1]),
        fz = f(pose.forward[2]),
        ux = f(pose.up[0]),
        uy = f(pose.up[1]),
        uz = f(pose.up[2]),
        qx = f(q[0]),
        qy = f(q[1]),
        qz = f(q[2]),
        qw = f(q[3]),
        n = grid_id % 10000,
    )
}

/// Das Schnipsel braucht die xsi-Deklaration, damit der Parser `xsi:` akzeptiert; danach wieder auspacken.
pub(in crate::blueprint::edit) fn wrap(xml: &str) -> String {
    format!("<w xmlns:xsi=\"http://www.w3.org/2001/XMLSchema-instance\">{xml}</w>")
}

pub(in crate::blueprint::edit) fn unwrap(w: LElement) -> LElement {
    w.children.into_iter().find_map(|n| match n {
        LNode::Element(e) => Some(e),
        _ => None,
    }).expect("CubeGrid")
}

/// `<TopBlockId>` setzen (nach `Enabled`, wie in echten Blaupausen).
pub(in crate::blueprint::edit) fn set_top(doc: &crate::xml::lossless::LDoc, el: &mut LElement, id: u64) {
    if let Some(c) = el.child_mut("TopBlockId") {
        c.set_text(&id.to_string());
        return;
    }
    let ws = {
        let mut ws = format!("{}  ", doc.line_ending());
        for (i, c) in el.children.iter().enumerate() {
            if c.as_element().is_some() {
                if let Some(t) = i.checked_sub(1).and_then(|p| doc.raw_text(&el.children[p])).filter(|t| t.trim().is_empty()) {
                    ws = t.to_string();
                }
                break;
            }
        }
        ws
    };
    let after = ["SubtypeName", "EntityId", "Min", "BlockOrientation", "ColorMaskHSV", "SkinSubtypeId", "Owner", "BuiltBy", "ShareMode", "ComponentContainer", "CustomName", "ShowOnHUD", "ShowInTerminal", "ShowInToolbarConfig", "ShowInInventory", "NumberInGrid", "Enabled"];
    let pos = after.iter().filter_map(|a| el.child_index(a)).max().map_or(el.children.len(), |p| p + 1);
    let node = element_from_snippet(&format!("<TopBlockId>{id}</TopBlockId>")).expect("gültig");
    el.children.splice(pos..pos, [LNode::raw_text(ws), LNode::Element(node)]);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn quaternion_einheit() {
        let p = Pose::default();
        let q = quat(&p);
        assert!((q[3] - 1.0).abs() < 1e-9 && q[0].abs() < 1e-9);
    }
}
