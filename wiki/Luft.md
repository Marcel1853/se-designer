# Luft

Reiter **Luft** rechts im Editor. SE Designer prüft, ob deine Räume die Luft halten, und zeigt Lecks direkt in der
3D-Ansicht, ohne dass du erst ins Spiel musst.

![Luft](https://raw.githubusercontent.com/Marcel1853/se-designer/main/assets/screenshots/de/luft.png)

## Was du siehst

Oben steht eine Ampel für die ganze Blaupause:

- **Dicht** (grün): Alle Belüfter stehen in geschlossenen Räumen.
- **Undicht** (rot): Mindestens ein Belüfter ist mit draußen verbunden.
- **Keine Belüfter**: Es gibt nichts zu prüfen.

Darunter folgt eine Zeile wie „2 Räume · 3 Belüfter in dichten Räumen · 1 undicht“, dann je Grid die
**Sauerstofftanks** mit ihrem Gesamtinhalt.

### Undichte Belüfter

Für jeden Belüfter, der mit draußen verbunden ist, gibt es einen Eintrag mit ⚠:

- **Leck bei Zelle x, y, z, Richtung …**: die letzte Zelle am Schiff auf dem kürzesten Weg vom Belüfter nach
  draußen, dazu die Richtung, in die die Luft entweicht.
- **Klick auf den Eintrag** färbt diesen Weg rot ein, so siehst du sofort, wo die Lücke ist. Ein zweiter Klick
  nimmt die Markierung wieder weg.

Typische Ursachen sind Lücken in der Hülle und Blöcke ohne dichte Seiten (z. B. LCD-Vollblock oder
Einbaulichter).

### Dichte Räume

Jeder geschlossene Raum bekommt einen eigenen Eintrag. Ein Klick darauf markiert den Raum in der Ansicht. Pro Raum
siehst du:

- **Zellen und Rauminhalt**, Anzahl der Belüfter und der Türen am Raum
- **Füllen / Abpumpen**: wie lange die Belüfter dafür brauchen (Raum ÷ Summe der Belüfterleistung)
- **Sauerstoff je Füllung** und **wie viele Füllungen** volle Tanks hergeben
- Eine Warnung, wenn eine Füllung mehr braucht, als ein Tank fasst
- **Kein Belüfter in diesem Raum**, wenn der Raum zwar dicht ist, aber nie Luft bekommt

### Schleusen

Ein kleiner Raum (höchstens 12 Zellen) mit mindestens zwei Türen, von denen eine nach draußen führt, wird als
**Schleuse** erkannt. Dafür zeigt SE Designer die Dauer eines Schleusenzyklus (abpumpen + füllen) und wie viele
Schleusengänge die Tanks hergeben, wenn die Luft jedes Mal verloren geht. Wird vorher abgepumpt, kommt die Luft
in die Tanks zurück.

Die Grenze von 12 Zellen ist eine eigene Festlegung von SE Designer, kein Wert aus dem Spiel.

## Türen offen oder geschlossen

Normalerweise gelten alle Türen als **geschlossen**. Mit dem Haken **Türen offen annehmen** prüfst du, was
passiert, wenn alle Türen offen stehen, zum Beispiel ob eine Schleuse den Hauptraum dann noch abtrennt.

Welche Türseite dicht ist, ist wie im Spiel geregelt:

- Normale Tür: vorn und hinten dicht
- Schiebetür: nur vorn
- Hangartor: vorn und hinten

## Regeln und Annahmen

Unten im Reiter lassen sich die Regeln aufklappen. Kurz zusammengefasst:

- **Dicht** ist ein Block, wenn seine Definition `IsAirTight` hat, sonst jede Seite, die ein Montagepunkt ganz
  abdeckt. So rechnet auch das Spiel.
- **Jedes Grid ist ein eigenes Luftsystem.** Verbinder, Rotoren und Kolben koppeln keine Räume zusammen, auch
  das ist im Spiel so.
- **Füllzeit** = Rauminhalt ÷ Belüfterleistung aus den Spieldaten. Fürs **Abpumpen** nimmt SE Designer dieselbe
  Leistung an. Strom, Tankfüllstand, Sauerstoffgeneratoren und Wetter werden nicht berücksichtigt.
- Blöcke ohne Definition (z. B. aus fehlenden Mods) zählen als **undicht**.

Die Prüfung ist noch neu. Verhält sich etwas im Spiel anders, bitte als
[Issue](https://github.com/Marcel1853/se-designer/issues) melden.
