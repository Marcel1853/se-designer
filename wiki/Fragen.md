# Häufige Fragen

**Verändert SE Designer meine Spieldateien?** Nein. Spieldaten werden nur gelesen. Blaupausen werden erst beim
Speichern geschrieben, vorher legt SE Designer eine Sicherung an; der Zwischenspeicher des Spiels (`bp.sbcB5`) wird
gelöscht, damit das Spiel die Änderung sieht.

**Bleibt beim Speichern alles erhalten?** Ja – auch Teile, die SE Designer nicht kennt, bleiben unverändert.

**Windows?** Die Windows-Pakete werden mitgebaut, sind aber noch ungetestet. Rückmeldungen sind willkommen.

**Fehler gefunden?** Bitte als [Issue](https://github.com/Marcel1853/se-designer/issues) melden.

**Wie entferne ich SE Designer vollständig?** Unter **Einstellungen → SE Designer vollständig entfernen** alle
eigenen Ordner löschen (Einstellungen, Sicherungen, Zwischenspeicher), danach das Programm deinstallieren: `.deb` mit
`sudo apt remove se-designer`, `.rpm` mit `sudo dnf remove se-designer`, AppImage löschen; unter Windows über „Apps“
mit Häkchen „App-Daten löschen“. Deine Blaupausen bleiben erhalten.

**Geht SE Designer ins Internet?** Nur für die Update-Prüfung: Es fragt die Release-Liste auf GitHub ab, ohne
persönliche Daten. Abschaltbar unter **Einstellungen → Version und Updates**.
