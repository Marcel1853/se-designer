# SE Designer

*[English version](README.md)*

Blaupausen-Editor für **Space Engineers**: Schiffe und Stationen außerhalb des Spiels planen, bauen und
prüfen. Hebt das Schiff auf Planet X ab? Reicht der Schub in jede Richtung? Was kostet der Bau?

> **Stand: Phase 3 von 7.** Spieldaten, Blockkatalog, Mods, Blaupausen (öffnen, ansehen, verlustfrei speichern) und
> der Editor sind fertig. Berechnungen und Bauanleitung kommen in den nächsten Phasen.

## Was schon geht

- **Blaupausen**: lokale und Workshop-Blaupausen öffnen und in 3D ansehen (Platzhalterquader in richtiger Größe,
  Ausrichtung und Farbe, alle Grids und Subgrids). Speichern ist verlustfrei, mit automatischem Backup.
- **Editor**: Blöcke platzieren, löschen, drehen, spiegeln (Regeln wie im Spiel), kopieren/einfügen, Undo/Redo,
  neue Blaupausen. Kamera wie in Blender.
- **DLCs**: Lege fest, welche DLCs du hast. Katalog und Blaupausen zeigen, was du bauen kannst; Blöcke aus
  fehlenden DLCs lassen sich nicht platzieren.
- **Blockkatalog**: alle Blöcke aus dem Spiel und aus aktiven Mods, durchsuchbar, mit Grid-Größe, Abmessung,
  Masse (aus den Komponenten), Komponentenliste und Herkunft.
- **Mods**: aktivieren, Ladereihenfolge festlegen oder die Mod-Liste einer Welt übernehmen. Spätere Mods
  überschreiben frühere, genau wie im Spiel. Mods mit C#-Skripten werden gekennzeichnet: Angezeigt werden
  nur ihre Grundwerte aus den `.sbc`-Dateien.
- **Zweisprachig**: Deutsch und Englisch, umschaltbar ohne Neustart. Block- und Komponentennamen kommen aus
  den Sprachdateien des Spiels bzw. der Mods.
- **Pfade** werden automatisch erkannt (alle Steam-Bibliotheken, Proton unter Linux) und lassen sich überschreiben.

## Keine Spieldateien enthalten

Das Programm liefert nichts aus dem Spiel mit. Alles wird zur Laufzeit aus deiner Installation gelesen.

## Plattformen

- **Linux** (Steam + Proton): getestet.
- **Windows**: eingebaut, aber **ungetestet**.

## Selbst bauen

Voraussetzungen: Rust (stable), Node.js, unter Linux die Tauri-Abhängigkeiten (WebKitGTK 4.1).

```bash
npm install
npx tauri dev          # Entwicklung
npx tauri build        # Installationspaket
tools/test-all.sh      # alle Prüfungen
```

## Aufbau

- `crates/core` – Logik ohne Oberfläche (Spieldaten, Katalog, später Blaupausen und Physik)
- `crates/app` – Tauri-Anwendung
- `ui/` – Oberfläche (TypeScript, später Three.js für die 3D-Ansicht)
- `tools/` – Prüf- und Testskripte
