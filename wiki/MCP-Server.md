# MCP-Server (KI baut mit)

SE Designer enthält einen MCP-Server (Model Context Protocol). Damit kann ein KI-Programm wie **Claude Code**,
Claude Desktop oder ein anderes MCP-fähiges Programm Blaupausen öffnen, Blöcke suchen und setzen, die Physik
prüfen und speichern. Dahinter steckt dieselbe Logik wie im Editor:
- Montagepunkte werden geprüft, außer „Freies Platzieren“ ist eingeschaltet.
- DLC-Blöcke gibt es nur, wenn das DLC unter **Meine DLCs** angehakt ist.
- Jede Änderung ist ein Rückgängig-Schritt.
- Vor dem Überschreiben entsteht ein Backup.

## Zwei Wege

**Live mit der laufenden App** (empfohlen): Unter **Einstellungen → MCP-Server für KI-Programme** einschalten.
Die KI baut dann an der Blaupause, die im Editor offen ist. Du siehst jede Änderung sofort in 3D und kannst sie
mit Strg+Z zurücknehmen. Der Server ist nur vom eigenen Rechner erreichbar (`http://127.0.0.1:47863/mcp`, Port
änderbar). Die Einstellungskarte zeigt den fertigen Befehl, z. B. für Claude Code:

```sh
claude mcp add --transport http se-designer http://127.0.0.1:47863/mcp
```

**Ohne Fenster**, wenn SE Designer zu ist: `se-designer --mcp` startet denselben Server über stdin/stdout. Er
bearbeitet die Dateien direkt und nutzt die Einstellungen von SE Designer: Spielordner, aktive Mods,
Blaupausenordner und Meine DLCs. Den genauen Programmpfad zeigt ebenfalls die Einstellungskarte:

```sh
claude mcp add se-designer -- "/pfad/zu/se-designer" --mcp
```

## Was die KI kann

| Werkzeug | Wofür |
|---|---|
| `list_blueprints`, `open_blueprint`, `new_blueprint` | Blaupause finden, öffnen oder neu anlegen (Raumschiff, Fahrzeug, Station) |
| `search_blocks`, `block_info` | Blöcke suchen (Namen aus dem Spiel, DE/EN), Größe, Montageseiten, Masse, Schub |
| `place_blocks`, `fill_box` | Blöcke setzen; Quader füllen, auf Wunsch nur die Hülle |
| `remove_blocks`, `paint_blocks` | Löschen und Anmalen (nach Nummer, Quader oder alle), Farben als `#rrggbb` |
| `undo`, `redo` | Rückgängig, Wiederholen |
| `blueprint_info`, `list_blocks` | Überblick und Blockliste mit Lage und Ausrichtung |
| `list_modules`, `save_module`, `place_module` | Bausteine auflisten, die Auswahl als Baustein speichern, einen Baustein einsetzen |
| `list_planets`, `analyze_physics` | Flugprüfung wie im Physik-Reiter: Masse, Schub je Richtung, Abheben, Strom, Probleme |
| `save_blueprint_as`, `save_blueprint` | Als neue lokale Blaupause speichern bzw. die offene lokale überschreiben (mit Backup) |

Gespeichert wird nur unter `<Blaupausen>/local`, also im Ordner, den das Spiel unter „Lokal“ zeigt. Workshop-
Blaupausen werden nie überschrieben. Ungespeicherte Änderungen im Editor verwirft die KI nur, wenn sie das beim
Öffnen ausdrücklich angibt (`discard_changes`).

## Beispiel

> „Bau mir ein kleines Großgrid-Schiff: Hülle 7 × 3 × 9 aus Panzerung, Cockpit vorne, Ionen-Triebwerke in alle
> Richtungen, Gyros und Batterien. Prüf dann, ob es auf Erde abhebt, und speicher es als ‚KI Shuttle‘.“

Die KI sucht dazu Blöcke, setzt sie, liest die Probleme aus `analyze_physics` und bessert nach.
