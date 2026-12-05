// Vorschaubild (0.23): Bild aus einer Datei oder der 3D-Ansicht auf 682 × 383 Pixel zuschneiden (Größe der
// Vorschaubilder, die das Spiel anlegt) und als PNG-Bytes liefern; geschrieben wird es beim Speichern als thumb.png.
import { open } from "@tauri-apps/plugin-dialog";
import { api } from "../api";
import { t } from "../i18n";

export const THUMB_W = 682;
export const THUMB_H = 383;

export interface Thumb { url: string; bytes: number[] }

function loadImage(url: string): Promise<HTMLImageElement> {
  return new Promise((resolve, reject) => {
    const img = new Image();
    img.onload = () => resolve(img);
    img.onerror = () => reject(new Error("bad-image"));
    img.src = url;
  });
}

/** Bild füllend (mittig zugeschnitten) auf Vorschaugröße bringen */
export async function toThumb(src: string | HTMLCanvasElement): Promise<Thumb> {
  const img = typeof src === "string" ? await loadImage(src) : src;
  const w = img.width, h = img.height;
  const c = document.createElement("canvas");
  c.width = THUMB_W;
  c.height = THUMB_H;
  const s = Math.max(THUMB_W / w, THUMB_H / h);
  const dw = w * s, dh = h * s;
  c.getContext("2d")!.drawImage(img, (THUMB_W - dw) / 2, (THUMB_H - dh) / 2, dw, dh);
  const url = c.toDataURL("image/png");
  const bin = atob(url.slice(url.indexOf(",") + 1));
  const bytes = new Array<number>(bin.length);
  for (let i = 0; i < bin.length; i++) bytes[i] = bin.charCodeAt(i);
  return { url, bytes };
}

/** Bilddatei wählen und umrechnen; null bei Abbruch */
export async function pickImageThumb(): Promise<Thumb | null> {
  const path = await open({ multiple: false, filters: [{ name: t("thumb.images"), extensions: ["png", "jpg", "jpeg", "webp", "bmp", "gif"] }] });
  if (!path || Array.isArray(path)) return null;
  return toThumb(await api.readImage(path));
}
