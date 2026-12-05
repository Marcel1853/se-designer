// Export der Bauanleitung als druckbare HTML-Datei: Speicherort wählen, Inhalt sammeln (guide-doc.ts), schreiben.
import { save } from "@tauri-apps/plugin-dialog";
import { api } from "../api";
import { t } from "../i18n";
import { collectGuide, type ExportInput } from "./guide-doc";
import { renderHtml } from "./guide-html";

export type { ExportInput } from "./guide-doc";

/** Fragt nach dem Speicherort, schreibt die Datei und gibt den Pfad zurück (null = abgebrochen). */
/** `target`: fester Pfad ohne Dialog (nur Testmodus) */
export async function exportGuide(inp: ExportInput, target?: string): Promise<string | null> {
  const path = target ?? await save({
    title: t("guide.exportHtml"),
    defaultPath: `${inp.bp.name.replace(/[\\/:*?"<>|]/g, "_")} – ${t("guide.title")}.html`,
    filters: [{ name: "HTML", extensions: ["html"] }],
  });
  if (!path) return null;
  await api.writeExport(path, renderHtml(await collectGuide(inp)));
  return path;
}
