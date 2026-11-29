// Übersetzungen (i18next) und Zahlenformat passend zur Sprache.
import i18next from "i18next";
import de from "../../locales/de.json";
import en from "../../locales/en.json";

export type Lang = "de" | "en";
export const LANGS: Lang[] = ["de", "en"];

const listeners: Array<() => void> = [];

/** Systemsprache: Deutsch, wenn das System Deutsch ist, sonst Englisch. */
export function systemLanguage(): Lang {
  return navigator.language.toLowerCase().startsWith("de") ? "de" : "en";
}

export async function initI18n(preferred: string | null | undefined): Promise<void> {
  await i18next.init({
    lng: resolveLang(preferred),
    fallbackLng: "en",
    resources: { de: { translation: de }, en: { translation: en } },
    interpolation: { escapeValue: false },
    // Fehlende Schlüssel im Entwicklungsmodus als Warnung melden
    saveMissing: import.meta.env.DEV,
    missingKeyHandler: (lngs, _ns, key) => {
      console.warn(`[i18n] fehlender Schlüssel "${key}" für ${lngs.join(", ")}`);
    },
  });
}

export function resolveLang(preferred: string | null | undefined): Lang {
  return preferred === "de" || preferred === "en" ? preferred : systemLanguage();
}

export function lang(): Lang {
  return (i18next.language as Lang) ?? "en";
}

export async function setLanguage(preferred: string | null | undefined): Promise<void> {
  await i18next.changeLanguage(resolveLang(preferred));
  document.documentElement.lang = lang();
  listeners.forEach((f) => f());
}

/** Wird nach jedem Sprachwechsel aufgerufen (ohne Neustart neu zeichnen). */
export function onLanguageChange(f: () => void): void {
  listeners.push(f);
}

export function t(key: string, options: Record<string, unknown> = {}): string {
  return i18next.t(key, options) as string;
}

/** Zahl nach Sprache: DE 1.234,5 · EN 1,234.5 */
export function fmtNumber(value: number, maxDigits = 1): string {
  // kein „-0“ bei Werten, die auf null gerundet werden
  const f = 10 ** maxDigits;
  const v = Math.round(value * f) / f === 0 ? 0 : value;
  return new Intl.NumberFormat(lang(), { maximumFractionDigits: maxDigits }).format(v);
}

export function fmtUnit(value: number, unit: string, maxDigits = 1): string {
  return `${fmtNumber(value, maxDigits)} ${unit}`;
}
