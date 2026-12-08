//! Zwischenablage spiegeln (Phase 45): links/rechts-Varianten (`MirroringBlock`) werden getauscht, Lage im Quader
//! gespiegelt, zweimal spiegeln ergibt das Original.

mod common;

use se_core::blueprint::edit::{EditRules, NewBlock};
use se_core::blueprint::orient::{Mat3, Orientation};
use se_core::blueprint::Blueprint;
use se_core::catalog;
use se_core::defs::GridSize;

fn nb(s: &str, min: [i32; 3]) -> NewBlock {
    NewBlock { type_id: "CubeBlock".into(), subtype_id: s.into(), min, orientation: Orientation::default(), color_mask: [0.0, -0.8, 0.55] }
}

#[test]
fn varianten_tauschen_und_zurueck() {
    let Some(dir) = common::game_data() else { return };
    let cat = catalog::load(&dir, &[]);
    let rules = EditRules::default();
    let mut bp = Blueprint::new_empty("Spiegeln", GridSize::Large, None, None);
    bp.place(&cat, &rules, 0, &[nb("LargeBlockArmorBlock", [0, 0, 0]), nb("LargeBlockArmorSlopeTransition", [1, 0, 0])]).unwrap();
    let clip = bp.copy_blocks(&cat, 0, &[0, 1]).unwrap();
    let m = bp.mirror_clipboard(&cat, &clip, 0);
    let at = |c: &se_core::blueprint::edit::Clipboard, s: &str| c.items.iter().find(|i| i.def.subtype_id == s).map(|i| i.min);
    assert_eq!(at(&m, "LargeBlockArmorBlock"), Some([1, 0, 0]));
    assert_eq!(at(&m, "LargeBlockArmorSlopeTransitionMirrored"), Some([0, 0, 0]), "{:?}", m.items.iter().map(|i| &i.def.subtype_id).collect::<Vec<_>>());
    assert_eq!(m.size, clip.size);
    // zweimal gespiegelt = wie vorher
    let back = bp.mirror_clipboard(&cat, &m, 0);
    assert_eq!(at(&back, "LargeBlockArmorSlopeTransition"), Some([1, 0, 0]));
    assert_eq!(back.items.iter().map(|i| i.orientation).collect::<Vec<_>>(), clip.items.iter().map(|i| i.orientation).collect::<Vec<_>>());
    // eingefügt wird die gespiegelte Variante
    bp.paste(&cat, &rules, 0, &m, [0, 1, 0], Mat3::IDENTITY).unwrap();
    let s = String::from_utf8(bp.doc.to_bytes()).unwrap();
    assert!(s.contains("<SubtypeName>LargeBlockArmorSlopeTransitionMirrored</SubtypeName>"));
}
