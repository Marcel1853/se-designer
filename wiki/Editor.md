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

## Förderweg legen

SE Designer verlegt Förderleitungen selbst: gerade Stücke und Kurven passend gedreht, bei Bedarf mit T-Stück oder
Förderleitungsweiche, auf Wunsch auch durch Wände.

1. Den **Startblock** anklicken, dann die Ziele mit **Umschalt-Klick** dazunehmen. Alle müssen im selben Grid liegen.
   Die Reihenfolge zählt: Der zuerst angeklickte Block ist der Start.
2. Rechtsklick und im Kontextmenü **„Förderweg … legen“** wählen.
3. Im Fenster Rohrart, offene Seite und „Durch Wände führen“ einstellen (siehe unten) und **Legen** klicken.
4. Fertig: Die Leitung steht, und das Ganze ist **ein Undo-Schritt** (Strg+Z nimmt alles auf einmal zurück). Unten
   steht, wie viele Rohre, Abzweigungen und ersetzte Wandblöcke es waren.

![Förderweg legen](https://raw.githubusercontent.com/Marcel1853/se-designer/main/assets/screenshots/de/f%C3%B6rderweg.gif)

### Mehrere Ziele und Abzweigungen

- **Mehrere Ziele:** Mit mehr als zwei ausgewählten Blöcken verbindet SE Designer den Start nacheinander mit jedem
  Ziel. Jedes Ziel wird an die **nächste Stelle der Leitung** angeschlossen, die schon liegt. Beispiel: Start im Norden,
  Ziele im Westen, Osten und Süden ergeben mit einem Klick ein Leitungskreuz.
- **Abzweigung:** Wo eine neue Leitung auf ein Rohr trifft, wird dieses Rohr getauscht: ein gerades Stück oder eine
  Kurve gegen ein **T-Stück** („Förderleitung (T-Verbinder)“), wenn das passt, sonst gegen eine
  **Förderleitungsweiche**. Ein T-Stück wird bei Bedarf zur Weiche. War das alte Rohr verstärkt, nimmt SE Designer
  möglichst auch ein verstärktes Stück.
- Das klappt auch nachträglich: Rohr einer bestehenden Leitung als Start anklicken, neues Ziel dazu, legen.
  Abgezweigt wird nur an ausgewählten Rohren und an Rohren, die gerade gelegt werden, nie an anderen Leitungen.

### Die Einstellungen im Fenster

- **Gerades Stück / Kurve:** alle passenden Förderleitungen der Rastergröße, also normale, verstärkte und die neue
  „Förderleitung“, mit den Namen aus dem Spiel. DLC-Stücke nur, wenn du das DLC unter „Meine DLCs“ hast. Standard ist
  „Große Förderleitung“ bzw. „Kleine Förderleitung“. Passt die gewählte Rohrart nicht zu den Anschlüssen (klein/groß),
  nimmt SE Designer das Standardrohr.
- **Offene Seite verstärkter Rohre:** Verstärkte Förderleitungen sind auf einer Seite offen (dort sieht man das Rohr),
  die anderen Seiten sind zu. Du bestimmst, wohin die offene Seite zeigt: **zum Raum**, **nach außen**, **nach oben**
  oder **nach unten** (oben und unten nach den Achsen des Grids). Geht es nicht, etwa weil das Rohr senkrecht steht,
  nimmt SE Designer eine andere Richtung.
- **Durch Wände führen** (Standard: aus):
  - **Aus:** Die Leitung geht nur durch freie Zellen. Liegt eine Wand im Weg, führt sie drumherum, notfalls außen am
    Schiff entlang. Bestehende Blöcke bleiben, wie sie sind.
  - **An:** Panzerblöcke (1×1×1, alle Seiten dicht) im Weg dürfen durch **verstärkte Förderleitungen** ersetzt werden.
    Die Leitung geht aber nur dann durch die Wand, wenn der Weg dadurch deutlich kürzer wird. Fenster, Schrägen und
    Funktionsblöcke werden nie ersetzt. Das Rohr in der Wand bekommt die Farbe des Wandblocks.

Die Einstellungen merkt sich das Programm für das nächste Mal.

### Luft und Regeln

- Nach dem Legen vergleicht SE Designer die Luft vorher und nachher. Ist dadurch ein Raum undicht geworden, steht das
  als Hinweis da (Details im Reiter [[Luft]]). Das passiert zum Beispiel, wenn eine Leitung von innen nach draußen
  führt, denn an den Anschlussseiten sind Rohre nicht dicht.
- **Nur freie Anschlüsse:** Ein Förderanschluss zählt als frei, wenn die Zelle davor leer ist (bzw. eine ersetzbare
  Wand, wenn „Durch Wände führen“ an ist).
- **Gleiche Art:** Kleine Anschlüsse werden nur mit kleinen verbunden, große nur mit großen.
- **Kürzester Weg:** Gesucht wird bis zu 3 Zellen außerhalb der bisherigen Blaupause. Findet SE Designer keinen Weg,
  kommt eine Meldung, und es wird nichts verändert.
- Die Leitung bekommt die Farbe des Startblocks.

Ob am Ende alles zusammenhängt, zeigt **Förder-Netz** (siehe oben).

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

**Andere Grids loswerden:** Löschst du alle Blöcke eines Grids, verschwindet das Grid gleich mit (wie im Spiel, ein
Undo-Schritt). So kannst du zum Beispiel ein Schiff aus einer Station herauslösen: alles andere auswählen, löschen,
mit „Speichern unter“ als neue Blaupause speichern. Leere Grids speichert das Spiel nicht. Stammen sie noch aus einem
älteren Stand, zeigt die Grid-Liste den Knopf **Leere Grids entfernen**.

**Rechtsklick in der Grid-Liste** öffnet ein Menü für das Grid: **Umbenennen …**, Als Hauptgrid, Aus-/Einblenden und
**Grid löschen** (samt allen Blöcken; Strg+Z holt es zurück, das letzte Grid bleibt). Der Grid-Name ist unabhängig vom
Namen der Blaupause, das Spiel zeigt ihn z. B. im Terminal. Im Umbenennen-Fenster übernimmt ein Knopf den Namen der
Blaupause.

## Tasten und Maus (Blender-Steuerung)

Das ist die Standardbelegung. Im Reiter **Tastenbelegung** lässt sich jede Aktion umbelegen (bis zu zwei Tasten,
Doppelbelegungen werden rot markiert), dazu die Maus: Verschieben und Zoomen mit Umschalt oder Strg + mittlerer Taste
tauschen, Alt + links ein- oder ausschalten. Die Hinweise im Editor zeigen immer die aktuelle Belegung.

| Taste | Wirkung |
|---|---|
| Mittlere Maustaste / Alt + links | Ansicht drehen |
| Umschalt + mittlere Maustaste / Strg + links | verschieben |
| Mausrad | zoomen |
| Links / Umschalt + links / Ziehen | auswählen / hinzufügen / Rahmen |
| Strg + mittlere Maustaste | zoomen |
| Rechts | Kontextmenü (beim Platzieren: abbrechen) |
| G, dann X / Y / Z | Auswahl mit der Maus verschieben, auf eine Achse sperren (Klick/Enter übernimmt, Rechtsklick/Esc bricht ab) |
| A / Alt + A / Umschalt + A | alles / nichts auswählen / Block hinzufügen (Suche) |
| I | **Pipette**: Block unter der Maus in die Hand nehmen, gleich gedreht (auch im Kontextmenü) |
| Umschalt + Ziehen (Block in der Hand) | **Reihe oder Fläche** auf einmal setzen |
| Strg + H | **Blöcke ersetzen** (auch im Kontextmenü) |
| N (beim Einfügen) | Kopie bzw. Baustein **spiegeln** (links ↔ rechts) |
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

**Viele Blöcke auf einmal:** Mit einem Block in der Hand **Umschalt** halten und mit links ziehen. Entlang einer Achse
entsteht eine Reihe, schräg eine Fläche – auf der Schicht, in die der erste Block käme. Die Vorschau zeigt, wie viele
Blöcke dazukommen; belegte Plätze werden übersprungen. Loslassen setzt alles als einen Schritt (Strg+Z nimmt ihn
zurück), Esc bricht ab.

**Radaufhängungen:** Beim Platzieren und wenn die Maus über einer Aufhängung oder ihrem Rad ist, zeigt eine Markierung,
ob sie **richtig herum** sitzt: grünes ✓ richtig herum, rotes ✗ steht auf dem Kopf (das Rad säße oben), gelbes ! liegt
seitlich. Ist die Aufhängung ausgewählt, bekommen alle ausgewählten eine Markierung und eine gemeinsame Beschriftung,
z. B. „4 × richtig herum · 1 × auf dem Kopf“. Maßgeblich ist der Bauplatz unter der Blaupause. Baust du Aufhängungen
absichtlich anders herum, schalte die Markierung in der Ansichtsleiste mit **Radaufhängung** aus.

## Spiegeln

Spiegelmodus vergessen? In der Leiste **Spiegeln an** (Achse wählen):

- **an Ort** spiegelt die Auswahl an ihrer eigenen Mitte, **Kopie − / +** legt die gespiegelte Kopie direkt daneben.
- **an Spiegelebene** legt die gespiegelte Kopie an der Spiegelebene des Grids an (mit **M** gesetzt), z. B. die
  Triebwerke der linken Seite auf die rechte. Ohne Spiegelebene auf der Achse wird an der Mitte des Grids gespiegelt.
- Beim **Einfügen** (Kopie oder Baustein) spiegelt **N** links ↔ rechts, so wie du gerade schaust; nochmal N hebt es auf.

Gespiegelt wird wie im Spiel: Blöcke, die es als linke und rechte Variante gibt, werden gegen die andere Variante
getauscht (auch Radaufhängungen samt Rad), die Ausrichtung folgt den Spiegelregeln des Spiels.

## Blöcke ersetzen

**Strg + H** oder Rechtsklick → **Blöcke ersetzen …** öffnet ein kleines Fenster:

1. **Bereich:** ganze Blaupause, ein Grid oder die Auswahl.
2. **Block, der ersetzt wird:** Knopf drücken und den Block aus der Liste der Blöcke im Bereich suchen. Besteht die
   Auswahl aus nur einer Blockart, ist sie schon eingetragen.
3. **Ersetzen durch:** angeboten werden nur Blöcke mit gleicher Größe und Grid-Größe (und nur DLC-Blöcke, die du hast).
   Ähnliche Blöcke stehen oben, z. B. bei leichter Panzerung die schwere in derselben Form.
4. **Nicht ersetzen (Maske):** Farben anklicken, die bleiben sollen, ausgewählte Blöcke schützen oder einzelne Grids
   auslassen.

Die Treffer sind in der Ansicht markiert, darunter steht, wie viele es sind. Lage, Drehung, Farbe und Skin bleiben,
bei gleicher Blockart (z. B. ein Cockpit gegen ein anderes) auch Name und Einstellungen. Ersetzen ist ein Schritt,
Strg+Z macht ihn rückgängig. Das Fenster lässt sich an der Titelzeile verschieben.
