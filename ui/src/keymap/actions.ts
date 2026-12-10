// Alle belegbaren Aktionen des Editors mit der Standardbelegung (Blender-Stil, Phase 36).
// Belegung als Text: Zusatztasten „Ctrl+“, „Alt+“, „Shift+“ (in dieser Reihenfolge), dann die Taste: Buchstaben groß
// („R“), Ziffernblock mit Code („Numpad4“), sonst der Name aus KeyboardEvent.key („Delete“, „PageUp“, „Tab“).
//
// Bereich (`scope`): Aktionen verschiedener Bereiche dürfen dieselbe Taste haben, weil sie nie gleichzeitig gelten –
// „editor“ gilt immer und verträgt sich daher mit keinem anderen – außer „fly“: Im Flug bekommt der Editor keine Tasten.
// Flugtasten werden ohne Zusatztasten verglichen (Umschalt = schneller).

export type Scope = "editor" | "selection" | "cut" | "paste" | "fly";
export type Group = "select" | "edit" | "rotate" | "view" | "fly" | "modules";

export interface Action {
  id: string;
  group: Group;
  scope: Scope;
  keys: string[];
}

const a = (id: string, group: Group, keys: string[], scope: Scope = "editor"): Action => ({ id, group, scope, keys });

export const ACTIONS: Action[] = [
  a("selectAll", "select", ["A", "Ctrl+A"]),
  a("selectNone", "select", ["Alt+A"]),
  a("grab", "select", ["G"]),
  a("duplicate", "select", ["Shift+D"]),
  a("delete", "select", ["X", "Delete"]),
  a("cutBlocks", "select", ["Ctrl+X"]),
  a("copy", "select", ["Ctrl+C"]),
  a("paste", "select", ["Ctrl+V"]),
  a("cancel", "select", ["Escape"]),
  a("moveLeft", "select", ["ArrowLeft"], "selection"),
  a("moveRight", "select", ["ArrowRight"], "selection"),
  a("moveForward", "select", ["ArrowUp"], "selection"),
  a("moveBack", "select", ["ArrowDown"], "selection"),
  a("moveUp", "select", ["PageUp"], "selection"),
  a("moveDown", "select", ["PageDown"], "selection"),

  a("undo", "edit", ["Ctrl+Z"]),
  a("redo", "edit", ["Ctrl+Y", "Ctrl+Shift+Z"]),
  a("addBlock", "edit", ["Shift+A"]),
  a("pickBlock", "edit", ["I"]),
  a("replaceBlocks", "edit", ["Ctrl+H"]),
  a("paint", "edit", ["P"]),
  a("symmetry", "edit", ["M"]),
  a("save", "edit", ["Ctrl+S"]),
  a("newBlueprint", "edit", ["Ctrl+N"]),

  a("mirrorPaste", "rotate", ["N"]),
  a("rotateY", "rotate", ["R"]),
  a("rotateYBack", "rotate", ["Shift+R"]),
  a("rotateX", "rotate", ["F"]),
  a("rotateXBack", "rotate", ["Shift+F"]),
  a("rotateZ", "rotate", ["V"]),
  a("rotateZBack", "rotate", ["Shift+V"]),

  a("viewFront", "view", ["Numpad1"]),
  a("viewBack", "view", ["Ctrl+Numpad1"]),
  a("viewRight", "view", ["Numpad3"]),
  a("viewLeft", "view", ["Ctrl+Numpad3"]),
  a("viewTop", "view", ["Numpad7"]),
  a("viewBottom", "view", ["Ctrl+Numpad7"]),
  a("flipView", "view", ["Numpad9"]),
  a("orbitLeft", "view", ["Numpad4"]),
  a("orbitRight", "view", ["Numpad6"]),
  a("orbitUp", "view", ["Numpad8"]),
  a("orbitDown", "view", ["Numpad2"]),
  a("zoomIn", "view", ["NumpadAdd"]),
  a("zoomOut", "view", ["NumpadSubtract"]),
  a("ortho", "view", ["Numpad5"]),
  a("focusSelection", "view", ["NumpadDecimal", "."]),
  a("fitAll", "view", ["Home"]),
  a("toggleLeft", "view", ["Ctrl+B"]),
  a("toggleRight", "view", ["Ctrl+Shift+B"]),
  a("cutToggle", "view", ["H"]),
  a("cutUp", "view", ["PageUp", "Shift+PageUp"], "cut"),
  a("cutDown", "view", ["PageDown", "Shift+PageDown"], "cut"),

  a("flyToggle", "fly", ["Shift+Space"]),
  a("flyForward", "fly", ["W"], "fly"),
  a("flyBack", "fly", ["S"], "fly"),
  a("flyLeft", "fly", ["A"], "fly"),
  a("flyRight", "fly", ["D"], "fly"),
  a("flyUp", "fly", ["Space"], "fly"),
  a("flyDown", "fly", ["C"], "fly"),

  a("nextDock", "modules", ["Tab"], "paste"),
  a("prevDock", "modules", ["Shift+Tab"], "paste"),
  a("toggleDocking", "modules", ["D"], "paste"),
];

export const GROUPS: Group[] = ["select", "edit", "rotate", "view", "fly", "modules"];

/** Nicht umbelegbar (nur zur Anzeige im Reiter) */
export const FIXED = ["hotbar", "grabAxis", "grabConfirm", "fly", "dialogs"] as const;
