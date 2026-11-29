# Installation

1. Unter [Releases](https://github.com/Marcel1853/se-designer/releases) die Datei für dein System laden:
   `.deb` (Ubuntu, Debian, Mint), `.rpm` (Fedora, openSUSE), `.AppImage` (alle Linux), `.exe`/`.msi` (Windows,
   bisher ungetestet).
2. Installieren bzw. beim AppImage: Rechtsklick → Eigenschaften → „Als Programm ausführen“ (oder `chmod +x`).
3. Starten. SE Designer sucht Space Engineers in deinen Steam-Bibliotheken. Findet er es nicht, unter
   **Einstellungen → Pfade** den Ordner `SpaceEngineers/Content/Data` angeben.

Du brauchst eine installierte Kopie von Space Engineers. SE Designer liest die Spieldaten nur – es werden keine
Spieldateien mitgeliefert oder verändert. Deine Blaupausen findet er im üblichen Blaupausen-Ordner des Spiels (auch
unter Proton) und im Workshop-Ordner.

![Einstellungen](https://raw.githubusercontent.com/Marcel1853/se-designer/main/assets/screenshots/de/einstellungen.png)

## Updates

Unter **Einstellungen → Version und Updates** siehst du deine Version. SE Designer prüft beim Start, ob es auf GitHub
eine neue gibt (abschaltbar), und zeigt oben „Update x.y.z“. Mit einem Klick wird installiert: Das AppImage ersetzt
sich selbst und startet neu, `.deb`/`.rpm` öffnen sich in der Softwareverwaltung, unter Windows startet der Installer.
