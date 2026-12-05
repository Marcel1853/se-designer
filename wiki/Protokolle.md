# Protokolle und Fehlerberichte

Oben rechts öffnet der Knopf **Logs** ein Fenster über der Arbeitsfläche – jederzeit, auch mitten im Editor. Esc oder ×
schließt es.

| Seite | Inhalt |
|---|---|
| **Programm** | Start mit Version und System, Warnungen und Fehler, auch Fehler der Oberfläche |
| **MCP-Server** | jeder Aufruf eines KI-Programms: Uhrzeit, Werkzeug, Argumente (gekürzt), Ergebnis, Dauer; Start und Stopp des Live-Servers, abgewiesene Aufrufe |
| **Abstürze** | ein Bericht je Absturz mit Fehlermeldung, Stelle im Code und Version |

Die Anzeige läuft live mit. Der Filter zeigt alles, nur Warnungen und Fehler oder nur Fehler. **Kopieren** nimmt die
sichtbaren Zeilen, **Ordner öffnen** zeigt die Dateien.

Ist SE Designer beim letzten Mal abgestürzt, fragt es beim nächsten Start, ob du den Bericht sehen willst; am Knopf
steht dann die Zahl der neuen Berichte.

## Fehler melden

1. **Fehlerbericht erstellen** schreibt eine Datei `fehlerbericht-<Zeit>.txt` in den Ordner der Logs: Version, System,
   wichtige Einstellungen, die letzten Absturzberichte und die letzten Zeilen beider Logs. Dein Benutzerordner wird
   dabei zu `~` und dein Benutzername zu `<user>`; Blaupausen-Inhalte kommen nicht hinein.
2. **Auf GitHub melden** öffnet im Browser die Seite für eine neue Meldung mit einer Vorlage. Absenden machst du dort
   selbst und ziehst den Fehlerbericht hinein – SE Designer lädt nichts selbst hoch.

## Dateien

Im Datenordner von SE Designer unter `logs/` (Linux: `~/.local/share/de.marcel.sedesigner/logs`):
`se-designer.log`, `mcp.log` (je höchstens etwa 1 MB, die vorige Datei bleibt als `.1`), `absturz-*.log`,
`fehlerbericht-*.txt`. Auch `se-designer --mcp` (ohne Fenster) schreibt hierhin.
