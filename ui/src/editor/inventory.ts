// Inventar (Phase 15): Inhalt je Inventar mit Füllstand, Hinzufügen nur erlaubter Gegenstände, Menge ändern,
// entfernen, auffüllen – für einen Block oder mehrere gleiche Blöcke. Regeln und Schreiben im Kern
// (inventory/mod.rs, blueprint/edit/inventory.rs).
import { api, type EditResponse, type InventoryInfo } from "../api";
import { h } from "../dom";
import { fmtNumber, fmtUnit, lang, t } from "../i18n";

/** Zuletzt gewählter Gegenstand und Menge je Inventar-Rolle (bleiben nach „Hinzufügen“ stehen) */
const lastChoice = new Map<string, { item: string; qty: string }>();

export interface InventoryContext {
  apply: (r: EditResponse, select: Array<[number, number]>) => void;
  status: (message: string, kind: "ok" | "error" | "hint") => void;
}

/** Abschnitt „Inventar“; lädt den Inhalt des ersten Blocks und ändert alle `targets` (gleicher Typ). */
export function inventoryBox(ctx: InventoryContext, targets: Array<[number, number]>): HTMLElement {
  const box = h("div", { class: "bs-script inv-box" });
  const [g0, b0] = targets[0];
  void api.blockInventory(g0, b0).then((info) => fill(box, ctx, targets, info)).catch(() => box.remove());
  return box;
}

function fill(box: HTMLElement, ctx: InventoryContext, targets: Array<[number, number]>, info: InventoryInfo): void {
  if (!info.slots.length) { box.remove(); return; }
  const l = lang();
  const set = async (slot: number, typeId: string, subtypeId: string, amount: number) => {
    try {
      ctx.apply(await api.setInventoryAmount(targets, slot, typeId, subtypeId, amount), targets);
      ctx.status(t("inventory.saved"), "ok");
    } catch (e) {
      ctx.status(String(e), "error");
    }
  };
  box.append(h("div", { class: "phys-head" }, targets.length > 1 ? t("inventory.titleMulti", { count: targets.length }) : t("inventory.title")));
  info.slots.forEach((s, slot) => {
    const capL = s.volumeM3 !== null ? s.volumeM3 * 1000 : null;
    const pct = capL ? Math.min(100, (s.usedL / capL) * 100) : 0;
    const head = h("div", { class: "inv-head" },
      info.slots.length > 1 ? h("strong", {}, t(`inventory.role.${s.role}`)) : "",
      h("span", { class: "hint small" }, capL !== null
        ? `${fmtUnit(s.usedL, "L", 0)} / ${fmtUnit(capL, "L", 0)} (${fmtNumber(pct, 0)} %) · ${fmtUnit(s.massKg, "kg", 0)}`
        : `${fmtUnit(s.usedL, "L", 0)} · ${fmtUnit(s.massKg, "kg", 0)}`),
      h("div", { class: "inv-bar" }, h("div", { style: `width:${pct}%` })));
    const rows = s.items.map((it) => {
      const name = it.name?.[l] ?? `${it.typeId}/${it.subtypeId}`;
      const amount = h("input", { type: "number", value: String(it.amount), min: "0", step: ["Ore", "Ingot"].includes(it.typeId) ? "any" : "1", disabled: !it.editable, class: "inv-amount" });
      amount.addEventListener("change", () => { const v = Number(amount.value); if (Number.isFinite(v) && v >= 0) void set(slot, it.typeId, it.subtypeId, v); });
      const del = h("button", { class: "small", disabled: !it.editable, title: t("inventory.remove") }, "✕");
      del.addEventListener("click", () => void set(slot, it.typeId, it.subtypeId, 0));
      return h("tr", { title: it.editable ? "" : t("inventory.notEditable") },
        h("td", {}, name),
        h("td", {}, amount),
        h("td", { class: "hint small" }, it.volumeL !== null ? fmtUnit(it.volumeL * it.amount, "L", 0) : "?"),
        h("td", {}, del));
    });
    // Hinzufügen: nur erlaubte Gegenstände
    const choices = info.choices[slot] ?? [];
    // Gruppen je Art (Erz, Barren, Komponente …), darin nach Namen
    const order = ["Ore", "Ingot", "Component", "AmmoMagazine", "ConsumableItem", "PhysicalObject", "SeedItem", "GasContainerObject", "OxygenContainerObject"];
    const types = [...new Set(choices.map((c) => c.typeId))].sort((a, b) => order.indexOf(a) - order.indexOf(b));
    const sel = h("select", {}, ...types.map((ty) => h("optgroup", { label: t(`inventory.type.${ty}`) },
      ...choices.filter((c) => c.typeId === ty).sort((a, b) => a.name[l].localeCompare(b.name[l], l))
        .map((c) => h("option", { value: `${c.typeId}/${c.subtypeId}` }, c.name[l])))));
    const qty = h("input", { type: "number", value: "1", min: "0", step: "any", class: "inv-amount" });
    const remembered = lastChoice.get(s.role);
    if (remembered && choices.some((c) => `${c.typeId}/${c.subtypeId}` === remembered.item)) {
      sel.value = remembered.item;
      qty.value = remembered.qty;
    }
    const remember = () => lastChoice.set(s.role, { item: sel.value, qty: qty.value });
    sel.addEventListener("change", remember);
    qty.addEventListener("change", remember);
    const current = (typeId: string, subtypeId: string) => s.items.filter((i) => i.typeId === typeId && i.subtypeId === subtypeId).reduce((a, i) => a + i.amount, 0);
    const pick = () => { const [ty, ...rest] = sel.value.split("/"); return { ty, sub: rest.join("/") }; };
    const add = h("button", { class: "small", disabled: !choices.length }, t("inventory.add"));
    add.addEventListener("click", () => { remember(); const { ty, sub } = pick(); const v = Number(qty.value); if (v > 0) void set(slot, ty, sub, current(ty, sub) + v); });
    const fillUp = h("button", { class: "small", disabled: !choices.length || capL === null, title: t("inventory.fillHint") }, t("inventory.fill"));
    fillUp.addEventListener("click", () => {
      remember();
      const { ty, sub } = pick();
      const c = choices.find((x) => x.typeId === ty && x.subtypeId === sub);
      if (!c?.volumeL || capL === null) return;
      let extra = (capL - s.usedL) / c.volumeL;
      if (!["Ore", "Ingot"].includes(ty)) extra = Math.floor(extra + 1e-9);
      if (extra > 0) void set(slot, ty, sub, current(ty, sub) + extra);
    });
    box.append(head,
      rows.length ? h("table", { class: "kv compact inv-table" }, ...rows) : h("p", { class: "hint small" }, t("inventory.empty")),
      choices.length
        ? h("div", { class: "inv-add" }, sel, qty, add, fillUp)
        : h("p", { class: "hint small" }, t("inventory.nothingAllowed")),
      s.allowed.kind === "filter" ? h("p", { class: "hint small" }, t(`inventory.rule.${s.allowed.source}`)) : "",
      s.unknown ? h("p", { class: "warn small" }, t("inventory.unknown", { count: s.unknown })) : "");
  });
  box.append(h("p", { class: "hint small" }, t("inventory.note")));
}
