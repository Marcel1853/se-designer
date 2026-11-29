// Export-Bild der Bauanleitung: leeren (fast weißen) Rand abschneiden, mit etwas Luft.

export function cropWhite(full: HTMLCanvasElement): string {
  const { data, width, height } = full.getContext("2d")!.getImageData(0, 0, full.width, full.height);
  let x0 = width, y0 = height, x1 = -1, y1 = -1;
  for (let y = 0; y < height; y++) {
    for (let x = 0; x < width; x++) {
      const o = (y * width + x) * 4;
      if (data[o] < 245 || data[o + 1] < 245 || data[o + 2] < 245) {
        if (x < x0) x0 = x; if (x > x1) x1 = x; if (y < y0) y0 = y; if (y > y1) y1 = y;
      }
    }
  }
  if (x1 < 0) return full.toDataURL("image/jpeg", 0.88);
  const pad = Math.round(Math.max(x1 - x0, y1 - y0) * 0.04) + 4;
  x0 = Math.max(0, x0 - pad); y0 = Math.max(0, y0 - pad);
  x1 = Math.min(width - 1, x1 + pad); y1 = Math.min(height - 1, y1 + pad);
  const out = document.createElement("canvas");
  out.width = x1 - x0 + 1;
  out.height = y1 - y0 + 1;
  out.getContext("2d")!.drawImage(full, x0, y0, out.width, out.height, 0, 0, out.width, out.height);
  return out.toDataURL("image/jpeg", 0.88);
}
