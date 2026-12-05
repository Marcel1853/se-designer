# SE Designer

Blaupausen-Editor für **Space Engineers** – Schiffe, Rover und Stationen außerhalb des Spiels planen, ansehen und
bearbeiten. [English](README.md)

## Was SE Designer kann

- **Blaupausen öffnen und bearbeiten**: Blöcke setzen, drehen, spiegeln, anmalen, kopieren – mit Rückgängig.
  Gespeichert wird verlustfrei; vor dem Überschreiben wird eine Sicherung angelegt.
- **Echte 3D-Modelle** der Spielblöcke, Spiegelmodus und Montagepunkte wie im Spiel.
- **Physik**: Masse, Schwerpunkt, Schub je Richtung, Schweben auf Planeten, Strom, Wasserstoff, Gyroskope, Rover.
- **Luftdichtheit**: Räume, Lecks, Füllzeiten, Sauerstofftanks.
- **Bauanleitung**: Ebene für Ebene oder Schritt für Schritt, Stückliste, Export.
- **Alle Terminal-Einstellungen** der Blöcke, Inventare befüllen, Skripte bearbeiten.
- **Wirkbereiche** sichtbar: Sensor, Safe Zone, Abbaubereich der Bohrer.
- **Mods** werden unterstützt; DLC-Blöcke nur, wenn du das DLC besitzt.
- **MCP-Server** für KI-Programme (z. B. Claude Code): Eine KI baut an der offenen Blaupause, während du zusiehst –
  live, mit denselben Regeln und Rückgängig, oder ohne Fenster über `--mcp`
  ([Wiki](https://github.com/Marcel1853/se-designer/wiki/MCP-Server)).
- **Eigene Tastenbelegung** (Tasten und Maus) und ein **Flugmodus** (W/A/S/D), um durch große Stationen zu fliegen.
- **Logs und Fehlerberichte** eingebaut: Programm-Log, Log der KI-Aufrufe, Absturzberichte, Fehlerbericht mit einem Klick.
- **Wo ist vorne?** Ein Fahrtrichtungspfeil zeigt, was die Physik als vorne nimmt; ein Hinweis hilft, das Hauptcockpit
  festzulegen.
- **Die Ansicht richtet sich aus** – nach dem Hauptcockpit oder dem größten Grid, damit Stationen mit angedockten
  Schiffen waagerecht liegen. Jedes Grid lässt sich als **Hauptgrid** festlegen und als neue Blaupause speichern.
- Deutsch und Englisch.

## Über dieses Projekt

SE Designer ist **KI-generiert** – „Vibe-Coding“: Ich beschreibe, was das Programm können soll, und den Code schreibt
eine KI (Claude Code). Jede Funktion teste ich selbst, im Programm und im Spiel, und melde zurück, was noch nicht geht.

Das Ziel ist einfach ein Programm, das schön funktioniert. **Keine Statistiken, kein Tracking:** SE Designer schickt
nichts über dich oder deine Blaupausen irgendwohin. Online geht es nur für die Update-Prüfung beim Start (GitHub,
abschaltbar) und wenn du selbst einen Knopf dafür drückst: Mod-Namen aus dem Steam-Workshop holen (gesendet werden nur
die Workshop-IDs), ein Update herunterladen oder eine Fehlermeldung bzw. Idee auf GitHub öffnen.

## Bilder

![Editor mit echten Modellen](assets/screenshots/de/editor.png)

| | |
|---|---|
| ![Ins Innere schauen](assets/screenshots/de/schnitt.gif)<br>**Ins Innere schauen** – Ebenen ausblenden, Umriss bleibt | ![Bauanleitung](assets/screenshots/de/anleitung.gif)<br>**Bauanleitung** – Ebene für Ebene |
| ![Physik](assets/screenshots/de/physik.png)<br>**Physik** – Schub, Gewicht, Schweben, Strom | ![Blockkatalog](assets/screenshots/de/katalog-vorschau.gif)<br>**Blockkatalog** mit 3D-Vorschau |
| ![Mods](assets/screenshots/de/mods.png)<br>**Mods** – Reihenfolge wie im Spiel | ![Einstellungen](assets/screenshots/de/einstellungen.png)<br>**Einstellungen** – Sprache, eigene DLCs |

Ausführliche Anleitung im [Wiki](https://github.com/Marcel1853/se-designer/wiki/Start).

## Voraussetzungen

- Eine installierte Kopie von **Space Engineers** (Steam). SE Designer liest die Spieldaten nur und liefert keine
  Spieldateien mit.
- Linux oder Windows 10/11. **Windows ist bisher ungetestet.**

## Installation

Unter [Releases](https://github.com/Marcel1853/se-designer/releases) die passende Datei herunterladen:

| Datei | Für |
|---|---|
| `.deb` | Ubuntu, Debian, Linux Mint, Pop!_OS |
| `.rpm` | Fedora, openSUSE |
| `.AppImage` | alle Linux-Distributionen (ausführbar machen und starten) |
| `.exe` / `.msi` | Windows |

Beim ersten Start sucht SE Designer die Spielinstallation selbst; sonst unter *Einstellungen* den Pfad angeben.

## Updates

SE Designer prüft beim Start, ob es auf GitHub eine neue Version gibt, und installiert sie auf Wunsch mit einem
Klick (*Einstellungen → Version und Updates*, dort auch abschaltbar). Sonst arbeitet das Programm offline.

## Deinstallieren

Unter *Einstellungen → SE Designer vollständig entfernen* alle Daten des Programms löschen, dann das Programm
deinstallieren (`sudo apt remove se-designer`, `sudo dnf remove se-designer`, AppImage löschen, unter Windows über
„Apps“ mit „App-Daten löschen“). Es bleiben keine Reste; deine Blaupausen bleiben erhalten.

## Mitmachen

Fehlerberichte, Ideen und Pull Requests sind willkommen – bitte als
[Issue](https://github.com/Marcel1853/se-designer/issues) oder Pull Request.

## Selbst bauen

Rust (stabil), Node.js 22 und die Tauri-Voraussetzungen ([tauri.app](https://tauri.app)) installieren, dann:

```sh
npm ci
cargo install tauri-cli --version "^2" --locked
cd crates/app && cargo tauri build
```

## Lizenz

Alle Rechte vorbehalten – kein Open Source. Ansehen, benutzen, für sich selbst bauen und Beiträge einreichen ist
erlaubt; veränderte Versionen weitergeben oder als eigenes Werk ausgeben nicht. Details in [LICENSE](LICENSE) (Englisch, verbindlich) und [LICENSE.de.md](LICENSE.de.md) (deutsche Übersetzung).

Space Engineers ist eine Marke von Keen Software House. SE Designer ist ein inoffizielles Fan-Werkzeug.
