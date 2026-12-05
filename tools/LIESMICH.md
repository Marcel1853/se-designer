# Werkzeuge

Prüf- und Testskripte für die Entwicklung.

| Skript | Wofür |
|---|---|
| `test-all.sh [--app]` | Alle Prüfungen: Rust-Tests (mit echten Spieldaten), Clippy, Sprachdateien, TypeScript, Katalog mit allen installierten Mods. `--app` baut zusätzlich Frontend und Tauri-App. Eine Zeile je Prüfung, Exit 1 bei Fehlern. |
| `katalog.sh [--alle-mods] [--mod ID …] [--suche TEXT]` | Lädt Spiel (+ Mods) und gibt eine Übersicht aus: Anzahl, Lesefehler, Überschreibungen, Namensquellen, Planeten, Suchtreffer. |
| `blaupause.sh <bp.sbc> [--alle-mods]` | Prüft eine Blaupause, ohne zu schreiben: Round-Trip byte-gleich?, Grids, Blöcke, Masse, doppelt belegte Zellen, unbekannte Blöcke, schwerste Blocktypen. |
| `physik.sh <bp.sbc> [Planet] [Durchmesser_m] [Höhe_m] [--alle-mods]` | Physik einer Blaupause ohne UI: Triebwerke mit Kraftrichtung, Schub und TWR je Richtung, Schweben, Strom, Wasserstoff, Annahmen; Schwerpunkt, Trägheit, Gyros mit Drehzeiten; bei Fahrzeugen Last je Rad, Antrieb, Haftung, Steigung, Tempo, Kippwinkel (fehlende Räder werden nur im Speicher ergänzt). Beispiel: `tools/physik.sh bp.sbc EarthLike 120000 0`. |
| `anleitung.sh <bp.sbc> [--achse X\|Y\|Z] [--effizienz 3] [--alle-mods]` | Bauanleitung ohne UI: Ebenen je Grid, nicht verbundene Teile (Inseln), Stückliste mit Komponenten, Barren und Erz. |
| `testblaupause.sh [ziel/bp.sbc] [--klein] [--filter Text] [--max N] [--ebenen]` | Test-Blaupause mit vielen Vanilla-Blöcken nebeneinander (Standard `private/test-blöcke/bp.sbc`, nicht eingecheckt) – zum Ansehen einzelner Modelle, z. B. `--filter Thrust`; `--ebenen` setzt Spiegelebenen X und Z (Ablauf „spiegeln“). Öffnen im Testlauf mit `öffne <Pfad>`. |
| `i18n-check.sh` | `ui/locales/de.json` und `en.json`: gleiche Schlüssel, gleiche Platzhalter. |
| `ui-test.py <ablauf.txt> [--aus ORDNER] [--behalten] [--bauen] [--sitzung]` oder `-c "Befehl"` | **Oberflächentest mit einem Aufruf**: startet Vite und die App im Testmodus (`SE_TEST_DIR`), spielt einen Ablauf ab, beendet danach alles. Befehle: `klick <Text>` (Knopf/Reiter/Karte über den sichtbaren Text), `wahl <Option>`, `feld <Beschriftung> = <Wert>`, `taste ArrowRight`/`ctrl+s`, `bis <Text>` (warten), `warte <ms>`, `zeige <Text>`, `dump [Datei]` (sichtbarer Inhalt + Feldwerte als Text), `öffne <Pfad>` (Blaupause über den Pfad öffnen), `wähle <Typ/Subtyp>` (Block zum Platzieren), `maus <x%> <y%>` (Zeiger über die Ansicht, z. B. für die Vorschau), `auswahl <Grid> <Block> [<Grid> <Block> …]` (genau diese Blöcke auswählen, Zählung ab 0), `menü` (Kontextmenü des Editors öffnen, wie rechte Maustaste), `exportziel <Datei>` (Exporte ohne Dialog in den Testordner), `kategorie <Name> = <TypeId/SubtypeId>` (eigene Kategorie der Blockauswahl anlegen und befüllen – ersetzt das Ziehen), `foto <name> [prozent]` (nur das App-Fenster, verkleinert). Bricht ab, wenn Port 5173 schon belegt ist. Abläufe liegen in `ui-abläufe/`. Der Arbeitsstand (`<aus>/sitzung`) wird bei jedem Lauf geleert, außer mit `--sitzung` (Neustart prüfen). |
| `sitzung.sh [ORDNER]` + `sitzung/` | **Arbeitsstand über Neustarts**: Lauf 1 löscht einen Block der Panzer-Testblaupause, die App wird hart beendet; Lauf 2 startet neu, der Stand ist wieder da und Strg+Z holt den Block zurück; danach mit außerhalb geänderter Datei (Zeitstempel) → Arbeitsstand verworfen. Läuft in `test-all.sh --ui`. Geht von der Einstellung „Beim Start: mit Verlauf“ aus (Standard). |
| `ui-abläufe/*.txt` | Abläufe für `ui-test.py`, alle laufen in `test-all.sh --ui`: `rauchtest` (Physik, Bauanleitung, Eigenschaften), `blockeinstellungen` (Name, Custom Data, Undo, Gruppe anlegen), `modelle` (Test-Blaupause mit echten Modellen, Umschalter), `luft` (Räume, Markierung, Türen offen), `malen` (Panzer anmalen mit Skin, Undo), `komfort` (Namen in Serie, Schub-Override, verschieben), `terminal` (Sensor-Reichweite, alle Einstellungen), `terminal-winkel` (Rotor-Untergrenze in Grad, leer = unbegrenzt), `schnitt` (Ins Innere schauen: H, Bild↓, nur eine Ebene, Umriss, alles zeigen; braucht die Testkopie `private/blueprints/Statische Blockkonstruktion 8549`), `bauanleitung` (Schritte vom Boden aus, über Montagepunkte, Ausrichtung, „Bis hier gebaut“), `blaupausen-filter` (Kurzübersicht je Karte, Filter Station/Größe), `sicherheitszone` (Zone einstellen, Undo), `verschieben` (G wie Blender, Achse X, Enter), `neu-art` (Neu-Fenster: Station und Fahrzeug, Physik je Art), `bausteine` (Auswahl als Baustein speichern, Karte wählen, Andockpunkt mit Tab; der Ordner `<aus>/bausteine` wird bei jedem Lauf geleert), `funktion` (Ansicht nach Funktion: Legende mit Anzahl, Gruppe hervorheben; Testkopie wie `schnitt`), `reichweite` (Antenne auswählen, Sendereichweite als Kugel), `förder` (Förder-Netz: Netze, Lücken auswählen, Wechsel zur Funktionsansicht; Testkopie wie `schnitt`), `lod` (LOD-Schwelle in den Einstellungen; Testkopie wie `schnitt`), `export` (Bauanleitung als HTML über `exportziel`), `gelenke` (Physik: angedockte Schiffe ausklammern, Scharnier verstellen, zurücksetzen; braucht die Testkopie `private/blueprints/workshop-2923012732 Theta Outpost`), `subgrids` (Rotorkopf über das Kontextmenü anlegen, Anschweißen scheitert am Raster, Verbindung lösen), `förderweg` (zwei Förderblöcke auswählen, Förderweg legen, Undo). `dump` schreibt Legenden über der Ansicht unter `LEGENDE:` (aktive Einträge mit `[x]`). Klickbar für `klick`: Knöpfe, Links, Reiter, Karten, Kacheln, Tabellenzeilen. |
| `x11-klick.py` | Bedient die laufende App unter Linux/X11: `maus X Y` (bewegen), `klick X Y`, `text "abc"` (auch `/ - . _ : ( )`), `taste Down` oder `taste ctrl+z`, `rad X Y N` (N Rasten scrollen, positiv nach unten), `warte 0.5`, `bild datei.png`. Koordinaten relativ zum Fensterinhalt. Mit `SE_WIN=<ID aus wmctrl -l>` wird ein bestimmtes Fenster bedient (wenn zwei Instanzen laufen). Braucht `wmctrl`, `xwininfo`, `import`. |

## App zum Testen starten

```bash
npx vite &                         # Dev-Server (Frontend mit Neuladen bei Änderungen)
./target/debug/se-designer         # App (vorher: cargo build -p se-designer)
# oder alles zusammen:
npx tauri dev
```

## Umgebung

`SE_GAME_DIR` zeigt auf `…/SpaceEngineers/Content/Data`. Ohne die Variable sucht das Werkzeug den
Ordner selbst. Fehlt Space Engineers, werden die Tests mit echten Spieldaten übersprungen.

**Testmodus und Einstellungen:** Läuft die App mit `SE_TEST_DIR`, liest sie beim ersten Start die normalen
Einstellungen als Vorlage, speichert aber nur nach `$SE_TEST_DIR/settings.json`. Den Zustand der Seitenleisten
legt sie im Testmodus nicht im Browser-Speicher ab (den teilt sie sich mit der normalen App).

| `terminal-tabelle.sh <Ausgabeordner> [--uebernehmen]` | Terminal-Einstellungen aus den Spiel-DLLs ableiten (Phase 17): `monodis` nach `<Ausgabeordner>/il` (Scratchpad, nie ins Projekt), dann `terminal-tabelle.py` → `terminal.json` und `terminal-pruefen.json` (unsichere Fälle zum Prüfen). Von Hand geprüfte Einträge mit Umrechnung stehen in `terminal-zusatz.json`, bewusst ausgelassene Fälle dort unter `_skip` (mit Begründung). Mit `--uebernehmen` wird die Tabelle nach `crates/core/data/terminal.json` kopiert. |
