// Kategorien-Menü der Blockleiste (Phase 46): links alle Kategorien (eigene und aus dem Spiel), rechts deren Blöcke
// mit Bild und Namen. Ein Klick auf einen Block wählt ihn, springt unten zu seiner Kategorie und öffnet seine
// Variantengruppe – ohne durch die Reiter zu scrollen. Die Reiterleiste selbst bleibt unverändert.
import { h } from "../dom";
import { t } from "../i18n";
import { iconImg } from "./icons";
import type { PaletteEntry } from "./palette";
import type { Tab } from "./palette-tabs";

let open: HTMLElement | null = null;

export function closeCategoryMenu(): void {
  open?.remove();
  open = null;
}

/** Menü über dem Knopf `anchor` öffnen; `pick` bekommt Reiter und Feld */
export function openCategoryMenu(anchor: HTMLElement, tabs: Tab[], currentTab: string, pick: (tab: Tab, entry: PaletteEntry) => void): void {
  if (open) { closeCategoryMenu(); return; }
  const cats = tabs.filter((x) => x.kind === "game" || x.kind === "custom");
  if (!cats.length) return;
  let shown = cats.find((x) => x.id === currentTab) ?? cats[0];
  const list = h("div", { class: "catmenu-list", role: "listbox" });
  const items = h("div", { class: "catmenu-items" });
  const filter = h("input", { type: "search", class: "catmenu-filter", placeholder: t("palette.menuFilter") });
  const renderItems = () => {
    const q = filter.value.trim().toLowerCase();
    const entries = shown.entries.filter((e) => !q || e.name.toLowerCase().includes(q));
    items.replaceChildren(
      h("div", { class: "catmenu-head" }, shown.label, h("span", { class: "hint small" }, ` · ${shown.entries.length}`)),
      ...entries.map((e) => {
        const b = h("button", { class: `catmenu-entry${e.blocks.every((x) => x.locked) ? " locked" : ""}`, type: "button", title: e.name },
          iconImg(e.iconKey, "catmenu-icon"), h("span", {}, e.name),
          e.blocks.length > 1 ? h("span", { class: "catmenu-var" }, t("palette.variants", { count: e.blocks.length })) : "");
        b.addEventListener("click", () => { closeCategoryMenu(); pick(shown, e); });
        return b;
      }),
      entries.length ? "" : h("p", { class: "hint small" }, t("palette.none")));
  };
  const renderList = () => list.replaceChildren(...cats.map((c) => {
    const b = h("button", { class: `catmenu-cat${c.id === shown.id ? " active" : ""}`, type: "button" },
      c.iconKey ? iconImg(c.iconKey) : h("span", { class: "pal-glyph" }, c.glyph ?? "?"),
      h("span", { class: "catmenu-name" }, c.label), h("span", { class: "tab-count" }, String(c.entries.length)));
    // Zeigen beim Darüberfahren, Klick hält fest (für Touchpads ohne Hover genauso)
    const show = () => { if (shown !== c) { shown = c; renderList(); renderItems(); } };
    b.addEventListener("mouseenter", show);
    b.addEventListener("click", show);
    return b;
  }));
  filter.addEventListener("input", renderItems);
  filter.addEventListener("keydown", (e) => { if (e.key === "Escape") closeCategoryMenu(); e.stopPropagation(); });
  renderList();
  renderItems();
  const menu = h("div", { class: "catmenu", role: "dialog", "aria-label": t("palette.menu") },
    h("div", { class: "catmenu-side" }, filter, list), items);
  document.body.append(menu);
  // über dem Knopf, nach oben aufklappend (die Leiste ist unten)
  const r = anchor.getBoundingClientRect();
  menu.style.left = `${Math.max(4, Math.min(r.left, window.innerWidth - menu.offsetWidth - 4))}px`;
  menu.style.bottom = `${window.innerHeight - r.top + 4}px`;
  open = menu;
  const away = (e: Event) => {
    if (open && !open.contains(e.target as Node) && e.target !== anchor && !anchor.contains(e.target as Node)) {
      closeCategoryMenu();
      window.removeEventListener("pointerdown", away, true);
    }
  };
  setTimeout(() => window.addEventListener("pointerdown", away, true), 0);
  queueMicrotask(() => filter.focus());
}
