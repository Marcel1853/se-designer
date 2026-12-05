# Editor

Blaupause im Reiter **Blaupausen** anklicken – sie öffnet sich im Editor. In der Mitte die 3D-Ansicht mit Rahmen und
Maßen, rechts Eigenschaften, Physik, Bauanleitung und Luft, unten die **Blockauswahl** als Leiste: Reiter (Schnellleiste,
Suche, Zuletzt, eigene und Spielkategorien) mit Anzahl, nummerierte Karten (Tasten 1–9), Blättern mit den Pfeilen oder
dem Mausrad. Rechtsklick auf eine Karte heftet den Block an die Schnellleiste.

## Neue Blaupause

**Neu** (Blaupausen-Liste, Editor-Leiste, Strg+N oder im leeren Editor) öffnet ein Fenster: Name, Art – **Raumschiff**, **Fahrzeug**
mit Rädern oder **Station** (feste Basis) – und Gridgröße. Die Art bestimmt, was der Physik-Reiter zeigt: bei der
Station nur Masse und Strom, beim Fahrzeug die Räder und Flugwerte erst, wenn Triebwerke dran sind. Ändern lässt sie
sich unter Eigenschaften. Dazu kommen Beschreibung und Vorschaubild (Bild wählen oder „Aus Ansicht“ unter
Eigenschaften → Blaupause; geschrieben als `thumb.png` beim Speichern). Im leeren Editor gibt es dafür auch den Knopf
**Neue Blaupause anlegen**.

## Weiterarbeiten nach dem Neustart

Beim Start öffnet SE Designer die zuletzt offene Blaupause wieder – mit Rückgängig/Wiederholen und allen noch nicht
gespeicherten Änderungen (auch nach einem Absturz). Wurde die Datei inzwischen woanders geändert, etwa im Spiel
gespeichert, gilt die Datei, und die Statuszeile sagt das. Unter **Einstellungen → Beim Start** lässt sich das auf
„nur die Blaupause öffnen“ oder „nichts öffnen“ umstellen.

## Bausteine

Eigene Teile wiederverwenden: Blöcke auswählen, Rechtsklick → **Als Baustein speichern …**, Name und Art wählen. Unten
schaltet **Bausteine** die Leiste um: Karte anklicken, dann dockt der orange Andockpunkt an der Fläche unter der Maus an
(R/F/V: drehen – angedockt wird dann der Punkt, der zur Fläche zeigt; Tab: anderer Punkt, D: Andocken aus und frei an
die Fläche setzen; Klick: einsetzen). Rechtsklick auf eine Karte öffnet den Baustein zum Bearbeiten –
dort setzt ein Rechtsklick auf eine Fläche einen Andockpunkt oder entfernt ihn. Bausteine sind normale Blaupausen und
liegen im Datenordner von SE Designer (`bausteine/`).

„Als Baustein speichern …“ ist ausgegraut, solange nichts ausgewählt ist oder die Auswahl auf mehreren Grids liegt.
Also zuerst auswählen (Klick, Umschalt+Klick, Rahmen ziehen oder Strg+A), dann mit Rechtsklick auf einen ausgewählten
Block das Menü öffnen.

## Ansicht nach Funktion

Der Knopf **Funktion** in der Werkzeugleiste färbt alle Blöcke nach ihrer Aufgabe: Waffen, Energie, Antrieb, Logistik,
Produktion, Steuerung, Panzerung und Sonstiges. Die Gruppen kommen aus dem Baumenü des Spiels (auch Mod-Blöcke, wenn der
Mod sie dort einsortiert). Die Legende links unten zeigt die Anzahl; ein Klick hebt eine Gruppe hervor, ein zweiter zeigt
wieder alle. Solange die Ansicht an ist, siehst du Quader statt Modelle.

## Förder-Netz

**Förder-Netz** zeigt, welche Blöcke über Förderanschlüsse verbunden sind: Jedes Netz hat eine Farbe (das größte ist
grün), nicht angeschlossene Blöcke sind rot, Blöcke ohne Förderanschluss blass. Rote Punkte markieren Lücken – dort
sitzt ein Block mit Förderanschlüssen davor, aber keiner passt (falsch gedreht, oder kleine Leitung trifft große). Klick
auf „Lücken“ wählt die Blöcke aus. Geprüft wird je Grid; Verbinder, Rotoren und Sortierer-Regeln zählen nicht.

**Förderweg legen:** Wähle zwei Blöcke eines Grids aus (Umschalt-Klick) und nimm im Kontextmenü „Förderweg zwischen
den beiden Blöcken legen“. SE Designer sucht den kürzesten freien Weg zwischen freien Anschlüssen gleicher Art
(klein/groß) und setzt gerade Rohre und Kurven passend gedreht – ein Undo-Schritt.

## Subgrids

Rechtsklick auf den Fuß eines Rotors, Scharniers oder Kolbens: **Oberteil anlegen** setzt den Kopf als eigenes Grid an
die Stelle, an die ihn das Spiel setzt, **Verbindung zum Oberteil lösen** trennt ihn (das Grid bleibt). **Als eigenes
Grid abtrennen** macht aus der Auswahl ein neues Grid in gleicher Lage. Sind Blöcke aus zwei Grids ausgewählt, schweißt
**Grid … an Grid … anschweißen** das zweite an das erste – das geht nur, wenn beide im gleichen Raster liegen.

## Wirkbereiche

Wählst du einen einzelnen Block aus, zeigt die Ansicht seinen Wirkbereich: Sensor, Safe Zone, Bohrer, Antenne und Bake
(Sendereichweite), Erzdetektor, Schwerkraftgenerator (Quader oder Kugel) und Geschützturm (Zielreichweite). Große
Bereiche (Antenne bis 50 km) siehst du erst, wenn du herauszoomst.

## Ansicht ausrichten

Die Auswahl **Ausrichten** in der Werkzeugleiste legt fest, wonach sich oben und vorn der Ansicht richten:

- **automatisch** (Standard): nach dem Hauptcockpit, wenn eins gesetzt ist, sonst nach dem größten Grid. So liegen
  Stationen mit angedockten Schiffen waagerecht, auch wenn das erste Grid in der Datei schräg hängt.
- **größtes Grid**, **Cockpit** (das Cockpit, das für die Physik vorne bestimmt: sein Blick ist vorn, sein Oben ist
  oben) oder **erstes Grid** (wie früher).

Nur die Ansicht dreht sich, die Datei bleibt unverändert. Die Wahl bleibt über Neustarts erhalten.

## Hauptgrid festlegen

Das erste Grid ist das **Hauptgrid** der Blaupause. Danach richten sich „Station“ oder „Schiff“ und die Größe in der
Blaupausen-Liste. Hängt zum Beispiel ein kleines Schiff vorne und die Station dahinter, kann man die Station nach vorn
holen: Rechts unter **Grids** beim gewünschten Grid **Als Hauptgrid** klicken. Alles Angeschlossene (Rotoren,
Verbinder, angedockte Schiffe) bleibt erhalten, Strg+Z nimmt es zurück.

Danach öffnet sich **Speichern unter** mit dem Namen des neuen Hauptgrids: So entsteht eine neue Blaupause, das Original
bleibt unverändert. (Einfaches **Speichern** würde das Original überschreiben – mit Sicherung.)

## Tasten und Maus (Blender-Steuerung)

Das ist die Standardbelegung. Im Reiter **Tastenbelegung** lässt sich jede Aktion umbelegen (bis zu zwei Tasten,
Doppelbelegungen werden rot markiert), dazu die Maus: Verschieben und Zoomen mit Umschalt oder Strg + mittlerer Taste
tauschen, Alt + links ein- oder ausschalten. Die Hinweise im Editor zeigen immer die aktuelle Belegung.

| Taste | Wirkung |
|---|---|
| Mittlere Maustaste / Alt + links | Ansicht drehen |
| Umschalt + mittlere Maustaste | verschieben |
| Mausrad | zoomen |
| Links / Umschalt + links / Ziehen | auswählen / hinzufügen / Rahmen |
| Strg + mittlere Maustaste | zoomen |
| Rechts | Kontextmenü (beim Platzieren: abbrechen) |
| G, dann X / Y / Z | Auswahl mit der Maus verschieben, auf eine Achse sperren (Klick/Enter übernimmt, Rechtsklick/Esc bricht ab) |
| A / Alt + A / Umschalt + A | alles / nichts auswählen / Block hinzufügen (Suche) |
| R / F / V | drehen um Y / X / Z (Umschalt: andersherum) |
| Strg + C / V, Umschalt + D, X / Entf | kopieren / einfügen, duplizieren, löschen |
| Strg + Z / Y | rückgängig / wiederholen |
| M | Spiegelmodus (wie im Spiel) |
| H, Bild↑ / Bild↓ | Ins Innere schauen: Ebenen ausblenden und blättern |
| Ziffernblock 1 / 3 / 7 / 5 | vorne / rechts / oben / orthografisch |
| Ziffernblock 2 / 4 / 6 / 8, 9, + / − | in 15°-Schritten drehen, Gegenseite, zoomen |
| Pos1 | alles zeigen |
| Umschalt + Leertaste | **Flugmodus**: W/A/S/D fliegen, Leertaste/C hoch/runter, Maus schaut, Umschalt schneller, Mausrad = Geschwindigkeit; Klick, Enter oder nochmal Umschalt + Leertaste bleibt dort, Esc/Rechtsklick springt zurück |
| Strg + S | speichern (vorher wird eine Sicherung angelegt) |
| Tab / Umschalt + Tab, D | Baustein einsetzen: nächster / vorheriger Andockpunkt, Andocken an/aus |

## Ins Innere schauen

Mit **H** oder dem Knopf „Schnitt“ blendest du alles über (oder unter) einer Ebene aus, z. B. das Dach. Klicks gehen
durch ausgeblendete Blöcke hindurch – so baust du innen weiter. Ausgeblendete Blöcke bleiben in der Blaupause.

![Ins Innere schauen](https://raw.githubusercontent.com/Marcel1853/se-designer/main/assets/screenshots/de/schnitt.gif)

## Platzieren

Ein Block hält nur, wo seine Montagepunkte auf passende Montagepunkte eines Nachbarn treffen – wie im Spiel. Die
grüne Vorschau zeigt die Montageflächen. DLC-Blöcke lassen sich nur setzen, wenn du das DLC unter
**Einstellungen → Meine DLCs** angehakt hast.
