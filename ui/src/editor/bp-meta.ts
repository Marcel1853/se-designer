// Beschreibung und Vorschaubild der offenen Blaupause (0.23, Eigenschaften → Blaupause). Die Beschreibung ist eine
// Bearbeitung mit Undo; das Vorschaubild wird gemerkt und beim Speichern als thumb.png geschrieben.
import { api, type OpenedBlueprint } from "../api";
import { h } from "../dom";
import { t } from "../i18n";
import type { Editor } from "./editor";
import { pickImageThumb, toThumb, type Thumb } from "./thumb";

export interface BpMetaContext {
  editor: Editor;
  /** aktuelle 3D-Ansicht als Bild */
  viewCanvas: () => HTMLCanvasElement;
  status: (m: string, kind: "ok" | "error" | "hint") => void;
}

export class BpMeta {
  /** gemerktes, noch nicht gespeichertes Bild (zur Anzeige) */
  private pending: string | null = null;
  /** gelesenes thumb.png je Pfad */
  private loaded = new Map<string, string>();

  constructor(private c: BpMetaContext) {}

  /** neues Bild beim Anlegen gemerkt */
  remember(thumb: Thumb | null): void {
    this.pending = thumb?.url ?? null;
  }

  private async setThumb(th: Thumb | null): Promise<void> {
    try {
      await api.setThumbnail(th?.bytes ?? null);
      this.pending = th?.url ?? null;
      const fresh = await api.currentBlueprint();
      if (fresh) this.c.editor.setBlueprint(fresh, true);
      if (th) this.c.status(t("thumb.pendingHint"), "hint");
    } catch (e) {
      this.c.status(t("thumb.failed", { error: String(e) }), "error");
    }
  }

  section(bp: OpenedBlueprint): Array<Node | string> {
    const desc = h("textarea", { class: "bp-desc", rows: 3, placeholder: t("newBp.descPlaceholder") }, bp.description ?? "");
    desc.addEventListener("change", () => {
      if (desc.value.trim() !== (bp.description ?? "")) void this.c.editor.runEdit(() => api.setDescription(desc.value));
    });
    desc.addEventListener("keydown", (e) => e.stopPropagation()); // Tasten nicht an den Editor
    if (!bp.thumbPending) this.pending = null;
    const img = h("img", { class: "bp-thumb", alt: "" });
    const url = bp.thumbPending ? this.pending : bp.thumb ? this.loaded.get(bp.thumb) ?? null : null;
    if (url) img.src = url;
    else if (bp.thumb && !bp.thumbPending) {
      const path = bp.thumb;
      void api.blueprintThumb(path).then((u) => { this.loaded.set(path, u); img.src = u; }).catch(() => {});
    }
    const pick = async () => {
      try { const th = await pickImageThumb(); if (th) await this.setThumb(th); } catch (e) { this.c.status(t("thumb.failed", { error: String(e) }), "error"); }
    };
    const fromView = async () => this.setThumb(await toThumb(this.c.viewCanvas()));
    return [
      h("label", { class: "phys-field" }, h("span", { class: "hint small" }, t("newBp.desc")), desc),
      h("div", { class: "hint small" }, t("newBp.thumb")),
      bp.thumb || bp.thumbPending ? img : h("p", { class: "hint small" }, t("newBp.noThumb")),
      h("div", { class: "row wrap" },
        h("button", { type: "button", onclick: () => void pick() }, t("thumb.pick")),
        h("button", { type: "button", disabled: !bp.blockCount, onclick: () => void fromView() }, t("thumb.fromView")),
        bp.thumbPending ? h("button", { type: "button", onclick: () => void this.setThumb(null) }, t("thumb.discard")) : ""),
      bp.thumbPending ? h("p", { class: "hint small" }, t("thumb.pendingHint")) : "",
    ];
  }
}
