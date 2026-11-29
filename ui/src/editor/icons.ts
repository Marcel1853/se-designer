// Blockbilder: einmal vom Kern holen (DDS → PNG), danach aus dem Speicher. Lädt erst, wenn das Bild sichtbar wird.
import { api } from "../api";

const cache = new Map<string, string | null>();
const pending = new Map<string, Promise<string | null>>();

function load(key: string): Promise<string | null> {
  if (cache.has(key)) return Promise.resolve(cache.get(key)!);
  let p = pending.get(key);
  if (!p) {
    p = api.blockIcon(key).then((url) => url, () => null).then((url) => {
      cache.set(key, url);
      pending.delete(key);
      return url;
    });
    pending.set(key, p);
  }
  return p;
}

const observer = new IntersectionObserver((items) => {
  for (const it of items) {
    if (!it.isIntersecting) continue;
    const img = it.target as HTMLImageElement;
    observer.unobserve(img);
    void load(img.dataset.icon!).then((url) => {
      if (url) img.src = url;
      else img.classList.add("no-icon");
    });
  }
}, { rootMargin: "200px" });

/** Bild-Element für einen Block („TypeId/SubtypeId“) oder eine Gruppe („group:ID“). */
export function iconImg(key: string, cls = "icon"): HTMLImageElement {
  const img = document.createElement("img");
  img.className = cls;
  img.alt = "";
  img.draggable = false;
  img.dataset.icon = key;
  const known = cache.get(key);
  if (known) img.src = known;
  else if (known === null) img.classList.add("no-icon");
  else observer.observe(img);
  return img;
}

/** Nach dem Neuladen des Katalogs (andere Mods) die Bilder neu holen. */
export function clearIconCache(): void {
  cache.clear();
}
