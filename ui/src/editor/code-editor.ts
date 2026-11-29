// Skript-Editor (Phase 19): CodeMirror 6 mit C#-Hervorhebung (Legacy-Mode „csharp“), Zeilennummern, Suchen (Strg+F),
// Einrücken mit Tab, dunkles Thema. Liefert ein Element und eine Funktion für den aktuellen Text.
import { basicSetup, EditorView } from "codemirror";
import { indentWithTab } from "@codemirror/commands";
import { StreamLanguage } from "@codemirror/language";
import { csharp } from "@codemirror/legacy-modes/mode/clike";
import { keymap } from "@codemirror/view";
import { oneDark } from "@codemirror/theme-one-dark";

export interface CodeEditor {
  el: HTMLElement;
  value: () => string;
  destroy: () => void;
}

export function codeEditor(text: string): CodeEditor {
  const el = document.createElement("div");
  el.className = "bs-code-editor";
  const view = new EditorView({
    doc: text,
    parent: el,
    extensions: [
      basicSetup,
      keymap.of([indentWithTab]),
      StreamLanguage.define(csharp),
      oneDark,
      EditorView.theme({ "&": { height: "420px", fontSize: "12px" }, ".cm-scroller": { fontFamily: "var(--mono, monospace)" } }),
    ],
  });
  return { el, value: () => view.state.doc.toString(), destroy: () => view.destroy() };
}
