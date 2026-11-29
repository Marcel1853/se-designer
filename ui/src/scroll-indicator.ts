// Dünne Scroll-Anzeige statt Scrollbalken (Hinweis Marcel 29.11.2026): Die Systembalken sind ausgeblendet (zu breit,
// wachsen beim Überfahren). Beim Scrollen eines Bereichs erscheint am rechten Rand kurz ein 3 px breiter Strich, der
// Lage und Länge des sichtbaren Teils zeigt. Er lässt sich nicht greifen (pointer-events: none).

export function startScrollIndicator(): void {
  const bar = document.createElement("div");
  bar.className = "scroll-indicator";
  document.body.append(bar);
  let hide = 0;
  document.addEventListener("scroll", (e) => {
    const el = e.target instanceof HTMLElement ? e.target : document.scrollingElement as HTMLElement | null;
    if (!el || el.scrollHeight <= el.clientHeight + 1) return;
    const r = el.getBoundingClientRect();
    const ratio = el.clientHeight / el.scrollHeight;
    const h = Math.max(24, r.height * ratio);
    const top = r.top + (r.height - h) * (el.scrollTop / (el.scrollHeight - el.clientHeight));
    bar.style.left = `${r.right - 5}px`;
    bar.style.top = `${top}px`;
    bar.style.height = `${h}px`;
    bar.classList.add("show");
    clearTimeout(hide);
    hide = window.setTimeout(() => bar.classList.remove("show"), 700);
  }, { capture: true, passive: true });
}
