// Kontextmenü der rechten Maustaste (Blender-Steuerung): Einträge mit Tastenkürzel, schließt bei Klick daneben,
// Esc oder nach der Auswahl.
import { h } from "../dom";

export interface MenuItem {
  label: string;
  keys?: string;
  disabled?: boolean;
  run: () => void;
}

let open: HTMLElement | null = null;

export function closeMenu(): void {
  open?.remove();
  open = null;
}

/** Menü an der Mausposition (Bildschirmkoordinaten) im Element `host` zeigen */
export function showMenu(host: HTMLElement, x: number, y: number, title: string, items: Array<MenuItem | "sep">): void {
  closeMenu();
  const r = host.getBoundingClientRect();
  const menu = h("div", { class: "ctx-menu", role: "menu" }, h("div", { class: "ctx-title" }, title),
    ...items.map((it) => it === "sep" ? h("div", { class: "ctx-sep" }) : (() => {
      const b = h("button", { class: "ctx-item", role: "menuitem", disabled: !!it.disabled }, h("span", {}, it.label), it.keys ? h("span", { class: "ctx-keys" }, it.keys) : "");
      b.addEventListener("click", () => { closeMenu(); it.run(); });
      return b;
    })()));
  host.append(menu);
  // im sichtbaren Bereich halten
  const w = menu.offsetWidth, hgt = menu.offsetHeight;
  menu.style.left = `${Math.min(x - r.left, r.width - w - 4)}px`;
  menu.style.top = `${Math.min(y - r.top, r.height - hgt - 4)}px`;
  open = menu;
  const away = (e: Event) => {
    if (open && !open.contains(e.target as Node)) { closeMenu(); window.removeEventListener("pointerdown", away, true); window.removeEventListener("keydown", esc, true); }
  };
  const esc = (e: KeyboardEvent) => {
    if (e.key === "Escape") { closeMenu(); e.stopPropagation(); window.removeEventListener("keydown", esc, true); window.removeEventListener("pointerdown", away, true); }
  };
  setTimeout(() => { window.addEventListener("pointerdown", away, true); window.addEventListener("keydown", esc, true); }, 0);
}
