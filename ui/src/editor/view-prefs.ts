// Kleine Ansichts-Einstellungen im Browser-Speicher (Fahrtrichtung, Hinweis, Ausrichtung). Im Testmodus nur im
// Arbeitsspeicher, damit Testläufe Marcels Einstellungen nicht verändern.
import { testHooks } from "../testing";

const testMem = new Map<string, string>();

export function getPref(key: string): string | null {
  if (testHooks.active) return testMem.get(key) ?? null;
  try { return localStorage.getItem(key); } catch { return null; }
}

export function setPref(key: string, value: string): void {
  if (testHooks.active) { testMem.set(key, value); return; }
  try { localStorage.setItem(key, value); } catch { /* ohne Speicher */ }
}
