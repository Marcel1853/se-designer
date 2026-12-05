# Physik

Reiter **Physik** rechts im Editor. Planet, Höhe und Fracht wählen – SE Designer rechnet mit den Werten aus den
Spieldaten:

- Masse, Schwerpunkt, Schub und Beschleunigung je Richtung, Ampel „reicht / knapp / zu schwach“
- Schweben: Drossel, höchste Schwebehöhe, Diagramm Schub nach oben gegen Gewicht über der Höhe
- Strom (Erzeugung, Triebwerke, weitere Verbraucher laut Definition), Batterie- und Wasserstoff-Laufzeit
- Gyroskope: wie schnell sich das Schiff dreht, ob genug Gyros da sind
- Rover: Räder, Steigung, Höchstgeschwindigkeit
- Overlay „Schwerpunkt“ in der 3D-Ansicht

![Physik](https://raw.githubusercontent.com/Marcel1853/se-designer/main/assets/screenshots/de/physik.png)

Fehlen Werte (z. B. bei Mods), steht das als Hinweis da – es wird nichts geraten.

## Gelenke und angedockte Schiffe

Hat die Blaupause Rotoren, Scharniere oder Kolben, lassen sie sich unter **Gelenke verstellen** auf einen anderen
Winkel bzw. Hub stellen. Alles, was daran hängt, bewegt sich mit, und Schwerpunkt und Trägheit werden neu gerechnet.
**Angedockte Schiffe nicht mitrechnen** lässt Grids weg, die nicht über Gelenke mit dem ersten Grid verbunden sind.

## Probleme und Abheben

Oben im Physik-Reiter stehen die **Probleme**: rot, woran das Schiff im Spiel scheitern würde (z. B. keine
Stromquelle, kein Schub nach oben, keine Gyros), gelb, was knapp ist. **Abheben** zeigt die stärkste Schwerkraft, in
der das Schiff noch abhebt – ohne Luft und in Luft. Der weiße Strich im Balken „oben“ zeigt, wie viel Schub das
Gewicht braucht. Dazu steht die **PCU** der Blaupause bei der Masse.
