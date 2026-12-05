# SE Designer – Projektregeln

Blaupausen-Editor für Space Engineers (Tauri 2, Rust, TypeScript + Three.js). Auftrag:
`docs/SE-Designer-Prompt.md`, Plan: `docs/PLAN.md`, Aufbau: `docs/ARCHITEKTUR.md`,
Ideen: `docs/IDEEN.md`.

## Regel 1 – Arbeitsweise

- Strikt Phase für Phase. Nach jeder Phase kurz zusammenfassen, was geht und was nicht, dann auf Marcels OK warten.
- Freigegebene Pläne nach `docs/pläne/` kopieren (`JJJJ-MM-TT_<thema>.md`) und die Tabelle in
  `docs/pläne/README.md` ergänzen.
- `docs/PLAN.md` und `docs/IDEEN.md` aktuell halten.
- Git (seit 29.11.2026): öffentliches Repo `Marcel1853/se-designer` (Code), `docs/` ist ein eigenes privates Repo
  `Marcel1853/se-designer-docs` (im Hauptrepo ignoriert). Committen/pushen nur, wenn Marcel es sagt.
  Commit-Nachrichten im Hauptrepo auf Englisch (wie README, Changelog und Release; Marcel, 05.12.2026).
- Release: Version in `Cargo.toml` und `crates/app/tauri.conf.json` hochzählen + Abschnitt in `CHANGELOG.md` (Englisch,
  wird der Release-Text) und `CHANGELOG.de.md` (Deutsch), ohne Phasen und interne Notizen (liest jeder), dann
  baut `.github/workflows/release.yml` (ohne Cache) Linux- und Windows-Pakete und legt das Release an.

## Regel 2 – Spieldaten

- Keine Spieldateien ins Projekt kopieren oder mitliefern, auch nicht als Test-Fixtures. Tests lesen
  aus der Installation (`SE_GAME_DIR`) und werden übersprungen, wenn sie fehlt.
- Keine Spielwerte, Formeln oder XML-Strukturen raten. Alles aus den echten .sbc ableiten. Fehlt etwas: Marcel fragen.
- Erfundene Werte nie ohne Kennzeichnung. Mod-Skripte (C#) werden nicht simuliert, solche Mods werden im UI gekennzeichnet.
- Marcels Blaupausen nur lesen. Testkopien liegen in `private/` (wird nicht eingecheckt).
- Spiel-DLLs (`Bin64/*.dll`) dürfen gelesen werden (Marcel, 27.11.2026), z. B. mit `monodis`. Die Ausgabe
  bleibt im Scratchpad. Ins Projekt kommen nur Formeln mit Fundstelle (`docs/analyse/physik-quellen.md`), kein Spielcode.
  Reine Datentabellen mit Fundstelle je Eintrag (z. B. Terminal-Einstellungen: Feld, Art, Grenzen, Standard,
  Beschriftungsschlüssel) sind erlaubt (Marcel, 29.11.2026).
- Windows wird eingebaut, ist aber ungetestet (kein Windows-Rechner) und im UI so gekennzeichnet.
- DLC-Blöcke darf der Spieler nur platzieren, wenn er das DLC hat (Marcel, 27.11.2026). Den Besitz legt er unter
  „Meine DLCs“ fest (Steam-Lizenzen sind offline nicht lesbar).

## Regel 3 – Blaupausen

- Verlustfrei (Round-Trip): Unbekannte Knoten bleiben unverändert. Laden und ungeändert Speichern
  ergibt eine inhaltlich identische Datei.
- Vor jedem Überschreiben ein Backup anlegen.
- Nach dem Schreiben die Cache-Datei neben `bp.sbc` löschen (bei Marcel heißt sie `bp.sbcB5`).

## Regel 4 – Sprachen

- UI komplett DE + EN über i18next (`ui/locales/de.json`, `en.json`), keine hartkodierten Texte.
  Beide Dateien mit gleichen Schlüsseln (`tools/i18n-check.sh`).
- Echte Umlaute in Texten, Kommentaren, Doku; Bezeichner bleiben ASCII.
- Block-, Komponenten- und Planetennamen aus den Spiel- bzw. Mod-`.resx` laden, nie selbst übersetzen.
- Zahlen nach Sprache formatieren (DE 1.234,5 kN · EN 1,234.5 kN).

## Regel 5 – Code

- `crates/core` enthält die ganze Logik ohne Tauri und ist mit `cargo test` prüfbar. `crates/app` ist nur die Hülle.
- Bereiche in Unterordnern, Dateien klein halten (Richtwert < 400 Zeilen).
- Crates/npm-Pakete und Rust-Komponenten dürfen installiert werden (Marcel, 27.11.2026); eine freigegebene Phase
  selbstständig fertig machen, nicht bei jedem Schritt nachfragen.

## Regel 6 – Tests

- Testskripte liegen in `tools/`, Beschreibung in `tools/LIESMICH.md`.
- `tools/test-all.sh` führt alle Prüfungen aus, gibt eine Zeile je Prüfung aus und endet bei Fehlern mit Exit 1.
  Vor jedem Phasenende mit `--app` laufen lassen.
- Oberfläche selbst prüfen: bevorzugt mit `tools/ui-test.py` (Ablauf aus Textbefehlen, Ergebnis als Text,
  Fotos verkleinert und nur bei Bedarf; startet und beendet App + Vite selbst). Für Sonderfälle
  `tools/x11-klick.py`. Fotos und Ergebnisse nur im Scratchpad (`--aus`). Danach gestartete Prozesse wieder beenden (`pkill -x se-designer`; kein
  `pkill -f`/`pgrep -f` mit dem Muster in derselben Befehlszeile – das trifft die eigene Shell). Vite über den
  Port beenden: `fuser -k 5173/tcp`.
- Marcel testet manchmal selbst mit `npx tauri dev`: Dann läuft dessen Vite schon (Port 5173), und eine eigene
  Testinstanz ergibt ein zweites Fenster. Vorher mit `wmctrl -l` prüfen und nichts von Marcel beenden.
- Spielverhalten nicht raten: Wenn die .sbc nicht reichen, in den Spiel-DLLs nachlesen (Regel 2) und den
  Befund mit Fundstelle in `docs/analyse/` festhalten.
