// Ladeanzeige (0.20): Startbild mit Fortschritt beim Programmstart und ein schmaler Balken oben, solange etwas lädt
// (Spieldaten, Blaupause, 3D-Modelle). Mehrere Aufgaben gleichzeitig: Fortschritt zusammengezählt, Text der jüngsten.

interface Task { label: string; done: number; total: number | null }

const tasks = new Map<number, Task>();
let next = 1;
let hideTimer = 0;

const bar = document.createElement("div");
bar.className = "loadbar";
bar.innerHTML = `<div class="loadbar-fill"></div><div class="loadbar-label"></div>`;

function render(): void {
  clearTimeout(hideTimer);
  if (!tasks.size) {
    // kurz stehen lassen, damit schnelle Ladevorgänge nicht flackern
    hideTimer = window.setTimeout(() => bar.classList.remove("show"), 250);
    return;
  }
  if (!bar.isConnected) document.body.append(bar);
  bar.classList.add("show");
  const list = [...tasks.values()];
  const last = list[list.length - 1];
  const fill = bar.firstElementChild as HTMLElement;
  const known = list.every((x) => x.total);
  if (known) {
    const done = list.reduce((s, x) => s + x.done, 0);
    const total = list.reduce((s, x) => s + (x.total ?? 0), 0);
    fill.classList.remove("indeterminate");
    fill.style.width = `${Math.round((done / Math.max(1, total)) * 100)}%`;
  } else {
    fill.classList.add("indeterminate");
    fill.style.width = "";
  }
  (bar.lastElementChild as HTMLElement).textContent = last.total ? `${last.label} ${last.done} / ${last.total}` : last.label;
  splashUpdate(last.label, known ? fill.style.width : null);
}

export interface LoadTask {
  step: (n?: number) => void;
  end: () => void;
}

/** Ladeaufgabe anmelden; `total` = Anzahl Teilschritte (null = unbestimmt) */
export function loadTask(label: string, total: number | null = null): LoadTask {
  const id = next++;
  tasks.set(id, { label, done: 0, total: total && total > 0 ? total : null });
  render();
  return {
    step: (n = 1) => { const x = tasks.get(id); if (x) { x.done = Math.min(x.total ?? Infinity, x.done + n); render(); } },
    end: () => { tasks.delete(id); render(); },
  };
}

/** Ladeaufgabe um ein Versprechen herum */
export async function withLoading<T>(label: string, p: Promise<T>): Promise<T> {
  const t = loadTask(label);
  try { return await p; } finally { t.end(); }
}

// ---------- Startbild ----------

let splash: HTMLElement | null = null;

/** Startbild zeigen (beim Programmstart, deckt die Oberfläche ab, bis alles geladen ist) */
export function showSplash(title: string): void {
  splash = document.createElement("div");
  splash.className = "splash";
  splash.innerHTML = `<div class="splash-box"><div class="splash-title"></div><div class="splash-bar"><div class="splash-fill indeterminate"></div></div><div class="splash-label"></div></div>`;
  (splash.querySelector(".splash-title") as HTMLElement).textContent = title;
  document.body.append(splash);
}

function splashUpdate(label: string, width: string | null): void {
  if (!splash) return;
  (splash.querySelector(".splash-label") as HTMLElement).textContent = label;
  const fill = splash.querySelector(".splash-fill") as HTMLElement;
  fill.classList.toggle("indeterminate", width === null);
  fill.style.width = width ?? "";
}

/** Startbild ausblenden */
export function hideSplash(): void {
  const s = splash;
  splash = null;
  if (!s) return;
  s.classList.add("gone");
  setTimeout(() => s.remove(), 400);
}
