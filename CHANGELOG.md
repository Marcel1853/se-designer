# Changelog

## 0.23.0 – Werft-Funktionen (05.12.2026)

Phase 23 (04.12.2026), angeregt durch den SE2-Prototyp „Virtual Shipyard“:
- Physik: Probleme-Liste in Rot (scheitert im Spiel) und Gelb (knapp): keine Stromquelle, keine Triebwerke, kein Schub
  nach oben, Schub reicht auf dem Planeten nicht bzw. nur knapp, keine Gyros bzw. zu wenige für die Wunsch-Drehzeit,
  kein Cockpit, Wasserstoff-Triebwerke ohne Tank, Atmosphären-Triebwerke ohne Luft, Ionen-Triebwerke in dichter Luft,
  keine Landefüße. Stationen werden nur auf Strom geprüft.
- Abheben: stärkste Schwerkraft, in der das Schiff noch abhebt – ohne Luft und in Luft.
- Bedarfsmarke im Schub-Balken nach oben (was das Gewicht braucht).
- PCU der Blaupause (aus `<PCU>` der Blockdefinitionen, Standard 1).

Neue Blaupause (04.12.2026):
- Im leeren Editor gibt es neben „Blaupause öffnen“ auch „Neue Blaupause anlegen“.
- Das Neu-Fenster nimmt zusätzlich eine Beschreibung (`<Description>` der Blaupause) und ein Vorschaubild (Bilddatei,
  auf 682 × 383 zugeschnitten, beim ersten Speichern als `thumb.png` geschrieben).
- Unter Eigenschaften → Blaupause lassen sich Beschreibung (mit Undo) und Vorschaubild ändern: Bild wählen oder
  „Aus Ansicht“ (aktuelle 3D-Ansicht ohne Gitter und Hilfslinien). Ein altes `thumb.png` kommt beim Speichern in die
  Sicherung.
- „Neu“ (Blaupausen-Liste, Editor-Leiste, Strg+N) öffnet ein Fenster: Name, Art (Raumschiff, Fahrzeug mit Rädern,
  Station) und Gridgröße. Eine Station wird als statisches Grid angelegt (`<IsStatic>`).
- Die Art lässt sich unter Eigenschaften ändern; ohne Angabe gilt: statisches Grid = Station, Radaufhängungen =
  Fahrzeug, sonst Raumschiff.
- Physik zeigt nur, was zur Art passt: Station ohne Ampel, Schub, Abheben, Schweben, Gyros und Räder; Fahrzeug mit
  Räder-Abschnitt, Flugwerte erst, wenn Triebwerke dran sind, Gyros erst mit Gyroskopen. Bei Stationen fehlen auch
  die Knöpfe Flammen und Schwerpunkt. Problem „keine Räder“ für Fahrzeuge.

Phase 24 – Bausteine (04.12.2026):
- Eine Auswahl lässt sich als **Baustein** speichern (Kontextmenü „Als Baustein speichern …“ oder Knopf in der
  Baustein-Leiste): Name und Art (Cockpit, Antrieb, Rumpf, Fracht, Energie, Sonstiges). Gespeichert wird eine normale
  SE-Blaupause plus `baustein.json` (Art, Andockpunkte) im Datenordner von SE Designer unter `bausteine/`.
- Andockpunkte werden erkannt: je Seite ein Punkt, bevorzugt auf Förder-, Verbinder- und Mergeblöcken, sonst nächst der
  Flächenmitte. Wer einen Baustein öffnet (Rechtsklick auf die Karte), setzt oder entfernt Punkte per Rechtsklick auf
  eine Fläche, ändert die Art und kann die Punkte neu erkennen lassen.
- Leiste unten mit Umschalter **Blöcke / Bausteine**: Reiter nach Art mit Anzahl, nummerierte Karten (Tasten 1–9),
  Karten für die andere Gridgröße gesperrt.
- Einsetzen: Karte anklicken, der orange Andockpunkt dockt an der Fläche unter der Maus an und der Baustein dreht sich
  passend; Tab wählt einen anderen Punkt, R/F/V dreht weiter. Grüne Punkte zeigen die Andockpunkte am Schiff (je Seite)
  und am Baustein. Einsetzen ist ein Undo-Schritt.
- Karten zeigen Masse und PCU, der Tooltip zusätzlich die Komponenten zum Bauen.
- Intern: Werkzeugleiste, Fehlertexte, Infos rechts, Tasten und Kontextmenü des Editors in eigene Dateien aufgeteilt.

Phase 25 – Ansicht nach Funktion (05.12.2026):
- Knopf **Funktion** in der Werkzeugleiste: Blöcke in der Farbe ihrer Aufgabe – Waffen, Energie, Antrieb, Logistik,
  Produktion, Steuerung, Panzerung, Sonstiges. Die Gruppen und ihre Namen stammen aus den Kategorien des Baumenüs im
  Spiel (`BlockCategories.sbc`, auch von Mods). Legende links unten mit Anzahl je Gruppe; Klick hebt eine Gruppe
  hervor. Solange die Ansicht an ist, zeigt der Editor Quader statt Modelle.

Phase 26 – Weitere Wirkbereiche (05.12.2026):
- Bei Auswahl eines Blocks zeigt die Ansicht jetzt auch: Sendereichweite von Antenne und Bake, Erz-Erkennung des
  Erzdetektors, Schwerkraftfeld (Quader bzw. Kugel) und Zielreichweite von Geschütztürmen. Werte aus der Blaupause,
  sonst die Standardregeln des Spiels (Antenne/Bake: Höchstwert / 10, Erzdetektor: volle Reichweite, Turm: 600 m,
  höchstens `MaxRangeMeters`), immer begrenzt wie im Spiel.

Phase 27 – Förder-Netz (05.12.2026):
- Knopf **Förder-Netz**: Blöcke je Netz eingefärbt (größtes Netz grün), nicht angeschlossene rot, Blöcke ohne
  Förderanschluss blass. Rote Punkte markieren Lücken: Der Block davor hat Förderanschlüsse, aber keiner passt (falsch
  gedreht oder kleine gegen große Leitung). Klick auf „Lücken“ wählt die betroffenen Blöcke aus.
- Die Anschlüsse liest SE Designer wie das Spiel aus den Dummies der Blockmodelle (`detector_conveyor…`). Nur innerhalb
  eines Grids; Sortierer-Regeln und abgeschaltete Blöcke werden nicht berücksichtigt.

Phase 28 – Mod-Namen aus dem Workshop (05.12.2026):
- Mods ohne Namen (kommen in keiner Welt vor) zeigen bisher nur ihre Nummer. Unter **Mods** holt der Knopf „Namen aus
  dem Workshop holen“ die Namen von Steam (öffentliche Schnittstelle, ohne Konto). Das passiert nur auf Knopfdruck; die
  Namen bleiben danach offline gespeichert (`workshop-namen.json`). Namen aus den Welten haben Vorrang.

Phase 29 – LOD-Stufen (05.12.2026):
- Große Blaupausen laden die einfacheren Modellstufen (LOD) aus den .mwm-Dateien. Ab wie vielen Blöcken, stellt man
  unter Einstellungen ein (Standard 5.000).

Bauanleitung als PDF: verworfen (die Anleitung sieht man im Editor; der HTML-Export zum Drucken bleibt).

Phase 31 – Gelenke in der Physik (05.12.2026):
- Im Reiter **Physik** lassen sich Rotoren und Scharniere (Grad) und Kolben (Meter) verstellen. Alles, was am Gelenk
  hängt, dreht bzw. verschiebt sich mit, und Masse, Schwerpunkt und Trägheit werden neu gerechnet. Drehachse,
  Drehpunkt und Drehsinn kommen aus dem Spielcode. Grenzen gelten wie im Spiel: Kolben laut Definition, Rotoren nur
  bei aktivierten Grenzen.
- **Angedockte Schiffe nicht mitrechnen:** Grids ohne Gelenk-Verbindung zum ersten Grid (über Verbinder angedockt
  oder lose) lassen sich ausklammern.

Phase 32 – Subgrids (05.12.2026):
- Kontextmenü auf dem Fuß eines Rotors, Scharniers oder Kolbens: **Oberteil anlegen** (Rotor-, Scharnier- bzw.
  Kolbenkopf als eigenes Grid, an der Stelle, an die das Spiel ihn setzt) und **Verbindung lösen**.
- **Als eigenes Grid abtrennen:** Die Auswahl wird ein neues Grid in gleicher Lage.
- **Grid an Grid anschweißen** (Idee aus „C.A.B.L.E“): Zwei Blöcke aus zwei Grids auswählen. Das zweite Grid wird
  Teil des ersten, mit allen Einstellungen und Inventaren. Das geht nur bei gleichem Raster; sonst kommt eine klare
  Meldung.

Phase 33 – Flammen-Treffer genauer (05.12.2026):
- Triebwerksflammen werden gegen die Form der Blöcke geprüft (Dreiecke des Modells, Panzer mit echten Schrägen) statt
  gegen volle Würfel. Eine Flamme, die an einer Schräge vorbeigeht, zählt nicht mehr als Treffer.

Phase 34 – Förderweg legen (05.12.2026):
- Zwei Blöcke eines Grids auswählen, Kontextmenü **Förderweg zwischen den beiden Blöcken legen**: SE Designer sucht
  den kürzesten freien Weg zwischen freien Anschlüssen gleicher Art (klein/groß) und setzt gerade Rohre und Kurven
  richtig gedreht. Das ist ein Undo-Schritt.

Arbeitsstand über Neustarts (05.12.2026):
- Beim Start öffnet SE Designer die zuletzt offene Blaupause wieder – mit Undo-/Redo-Verlauf und ungespeicherten
  Änderungen. Der Stand liegt im Datenordner (`sitzung/`) und wird nach jeder Änderung geschrieben, übersteht also auch
  einen Absturz.
- Wurde die Datei inzwischen außerhalb geändert (z. B. im Spiel gespeichert), gilt die Datei: Der alte Arbeitsstand
  wird verworfen und das in der Statuszeile gesagt.
- Einstellungen → **Beim Start**: mit Verlauf (Standard), nur die Blaupause öffnen oder nichts öffnen.

Tests: neue Testbefehle `menü` (Kontextmenü öffnen) und `auswahl` mit mehreren Blöcken; neue Abläufe `gelenke`,
`subgrids`, `förderweg`, `lod`, `export`; `tools/sitzung.sh` prüft den Arbeitsstand über einen echten Neustart
(auch in `test-all.sh --ui`).

Intern: große Dateien weiter aufgeteilt (Räder, Flugauswertung, 3D-Ansicht), keine Datei über 420 Zeilen.

## 0.22.0 – Werft-Stil, Blockauswahl unten, Blender-Steuerung

Hinweis: 0.21.1 (Sicherheitszone einstellen, Einstellungsseite) war nicht einzeln veröffentlicht und ist hier enthalten.

- Neues Aussehen, angelehnt an den SE2-Prototyp „Virtual Shipyard“ – Nachtblau, feine
Cyan-Linien, Orange als Akzent; 3D-Ansicht mit blauem Gitter, rundem Bauplatz und Rahmen mit Eckwinkeln und Maßen in
Metern (Knopf „Maße“); Abschnittsüberschriften wie Anzeigetafeln, Zahlen rechtsbündig.
- Blockauswahl als Leiste unten (statt Seitenleiste links), angelehnt an die Modul-Leiste der Werft: Reiter mit Anzahl,
  Blättern „‹ 1/3 ›“ (auch Mausrad), nummerierte Karten mit Bild, Name und Größe bzw. Varianten; Tasten 1–9 wählen die
  Karte. Die frühere Schnellleiste ist jetzt der Reiter „Schnellleiste“ (Rechtsklick heftet an bzw. löst). Strg+B
  blendet die Leiste aus. Kartenköpfe und aktiver Reiter in der Farbe der Kategorie.
- Blender-Steuerung: Strg+mittlere Maustaste zoomt, Alt+links (mit Umschalt/Strg) ersetzt die mittlere Taste;
  Ziffernblock 2/4/6/8 dreht in 15°-Schritten, 9 Gegenseite, +/− zoomt; A / Alt+A alles bzw. nichts auswählen,
  Umschalt+A Block hinzufügen (Suche), Umschalt+D duplizieren. Die rechte Maustaste öffnet ein Kontextmenü (Löschen,
  Kopieren, Duplizieren, Drehen, Zentrieren, Auswahl) statt sofort zu löschen; beim Platzieren bricht sie ab.
- G verschiebt die Auswahl mit der Maus (Vorschau), X/Y/Z sperrt auf eine Achse, Linksklick/Enter übernimmt,
  Rechtsklick/Esc bricht ab.

## 0.21.1 – Sicherheitszone einstellen, Einstellungsseite

- Sicherheitszone: Form (Kugel/Quader), Radius (10–500 m) und Breite/Höhe/Tiefe (10–1.000 m) in den Eigenschaften
  einstellen – gespeichert im Block wie vom Spiel (Grenzen wie die Regler im Spiel). Neue Zonen starten mit dem
  Standardradius 10 m, wie beim Bauen im Spiel.
- Einstellungen als Karten über die ganze Breite (Sprache und Updates, Pfade, Entfernen; DLCs darunter), DLC-Liste mit
  festem Aufbau je Eintrag.
- Lesbare Fehlermeldungen statt Code, z. B. „Das passt nicht mehr hinein – das Inventar ist voll (5,2 / 5,0 L)“.

## 0.21.0 – Wirkbereiche und Deinstallation ohne Reste

- Sensor: Erfassungsbereich als blauer Quader in der 3D-Ansicht, sobald der Sensor ausgewählt ist; wächst beim
  Einstellen der Reichweiten mit.
- Safe Zone: Zone als orange Kugel bzw. Quader – Größe und Form, wie sie im Block gespeichert sind, sonst der
  Standardradius der Definition.
- Bohrer: Abbaubereich vor dem Bohrkopf – Linksklick (mit Einsammeln) kräftig rot, Rechtsklick (ohne Einsammeln,
  `DiscardingMultiplier`-mal größer) blass rot, Erz-Erkennung als gelbes Gitter.
- Version und Updates unter Einstellungen: zeigt die Version, prüft auf GitHub, ob es eine neue gibt (beim Start
  abschaltbar), und installiert sie – AppImage ersetzt sich selbst und startet neu, .deb/.rpm öffnen sich in der
  Softwareverwaltung, unter Windows startet der Installer. Hinweis „Update x.y.z“ oben in der Kopfleiste.
- „SE Designer vollständig entfernen“ unter Einstellungen: zeigt alle Ordner, die SE Designer angelegt hat
  (Einstellungen, Sicherungen, gemerkte Ansichten, Zwischenspeicher), und löscht sie auf einmal; Blaupausen und
  Spieldateien bleiben unberührt.
- Alle eigenen Daten liegen jetzt unter der App-Kennung `de.marcel.sedesigner` (bestehende Einstellungen und
  Sicherungen ziehen beim ersten Start um). Der Windows-Deinstaller entfernt sie mit „App-Daten löschen“.

## 0.20.0 – Ladeanzeige

- Startbild beim Programmstart: SE Designer zeigt, was gerade geladen wird (Mods, Blaupausen, Spieldaten), und
  blendet die Oberfläche erst ein, wenn alles bereit ist.
- Schmaler Ladebalken oben, solange etwas lädt: Spieldaten neu laden, Blaupause öffnen, 3D-Modelle (mit Fortschritt
  „geladen / gesamt“).

## 0.19.0 – Phase 19: Offene Ideenliste

- Orthografische Ansicht: Ziffernblock 5 oder Knopf „Ortho“ (ohne Fluchtpunkt, gut für Grundrisse mit dem Schnitt).
- Blockkatalog mit Blockbildern in der Liste und groß in den Details.
- Liste der Überschreibungen: im Katalog aufklappbar, nach Mod gruppiert („Mod X: 12 Ersetzungen“, je Eintrag
  Art, ID und was vorher galt).
- Physik merkt sich Planet, Höhe, Fracht usw. je Blaupause.
- Physik: Diagramm „Schub nach oben und Gewicht über der Höhe“ (mit Fadenkreuz und Tabellenansicht).
- Bauanleitung Schritt für Schritt: wahlweise „Vom Boden aus“ (für Stationen) und „Nur über Montagepunkte“ (ein
  Block hängt nur an, wo sich passende Montageflächen berühren – wie im Spiel); Pfeile „vorn“/„oben“ am aktuellen
  Block und die Ausrichtung in Worten; Fortschritt „Bis hier gebaut“ je Blaupause gemerkt, mit „Weiter bei der
  ersten offenen Stelle“.
- Blaupausen-Liste: je Karte Blockzahl, Gridgröße, Schiff/Station, nötige DLCs und unbekannte Blöcke; Filter nach
  Gridgröße, Schiff/Station und „Nur mit meinen DLCs“ (Übersicht wird im Hintergrund geprüft und zwischengespeichert). Station = Hauptgrid statisch.
- Physik: Fracht auch in Cockpits (1 m³), Verbindern und Bohrern (Größen aus dem Spielcode, s. Inventar-Quellen);
  Ladung nach Inventarvolumen auf die Blöcke verteilt. Diese Inventare lassen sich jetzt auch befüllen.
- Physik/Strom: weitere Verbraucher (Lampen, Raffinerien, Assembler, Türen, Sprungantriebe …) laut Blockdefinition –
  Höchst- und Ruhebedarf je Blockart mit Feldname, Summe „höchstens“ und „Alles auf Volllast“ gegen die Erzeugung.
- Luft: Sauerstofftanks je Grid; je Raum, wie viele Füllungen bzw. Schleusengänge volle Tanks hergeben, und Warnung,
  wenn eine Füllung mehr braucht als ein Tank fasst (1 Raum-Einheit = 1 L Tankinhalt, belegt).
- Skript-Editor mit C#-Syntaxhervorhebung, Zeilennummern, Suchen (Strg+F) und Einrücken (CodeMirror 6).
- Behoben: Einige Terminal-Schalter (z. B. „Auf HUD anzeigen“) waren ohne Standardwert und galten deshalb immer als geändert.
- Echte Modelle: innen liegende Panzerwürfel (ringsum von Panzerwürfeln umschlossen) werden nicht gezeichnet –
  schneller bei dicken Rümpfen, ohne sichtbaren Unterschied; bei Schnitt und Bauanleitung werden sie wieder gezeichnet.
- 3D-Vorschau mit dem echten Modell: in den Details des Blockkatalogs (dreht sich, mit der Maus drehbar) und in der
  Blockauswahl beim Verweilen über einer Kachel.
- Echte Modelle mit Normal-Maps (`NormalGlossTexture`/`_ng`): Fugen und Plattenkanten wirken plastisch.
- GitHub-Workflow (ohne Cache): Prüfungen bei jedem Push, Pakete für Linux (.deb, .rpm, AppImage) und Windows
  (.exe, .msi) und Release je neuer Version. Version jetzt 0.19.0 (Cargo.toml und tauri.conf.json).

## 0.18.0 – Phase 18: Ins Innere schauen

- Knopf „Schnitt“ bzw. Taste H: blendet Blöcke eines Grids jenseits einer Ebene aus – „Darüber ausblenden“ (Dach
  weg), „Darunter ausblenden“ oder „Nur diese Ebene“, entlang X, Y oder Z. Bild↑/Bild↓ blättert Ebene für Ebene
  (bei einer Auswahl mit Umschalt, sonst verschieben die Tasten die Auswahl).
- Klicks und Rahmenauswahl gehen durch ausgeblendete Blöcke hindurch; diese bleiben in der Blaupause und belegen
  ihre Zellen. Physik, Luft, Bauanleitung und Speichern sehen weiter alle Blöcke.
- Ausgeblendete Blöcke wahlweise als durchsichtiger Umriss (ein-/ausschaltbar). Anzeige, wie viele Blöcke
  ausgeblendet sind, und „Alles zeigen“.
- Intern: 3D-Ansicht aufgeteilt (Achsenanzeige, Platzier-Vorschau, Spiegelebenen, Schnitt, Export-Rand je eigene Datei).

## 0.17.0 – Phase 17: Alle Blockeinstellungen

Stufe 3 (29.11.2026): alle restlichen Fälle, Prüfliste leer – 183 Einstellungen in 59 Blocktypen.
- Lampen und Suchscheinwerfer über die Tabelle: Farbe, Radius, Intensität, Abfall, Versatz, Blinken mit Grenzen aus
  der Definition. Behoben: Beim Scheinwerfer schrieb der Radius-Regler `Radius` statt `ReflectorRadius`.
- Farbwähler (Lampen; Abluft-Farben bei minimaler/maximaler Last), Projektor-Versatz und -Drehung (in Grad, Schritt
  aus der Definition), Rotor-/Gelenkgrenzen in Grad (leer = unbegrenzt), Gyro-Übersteuerung in U/min,
  Schwerkraftfeld, Prozentwerte (Sprungweite, Lautstärke, Verbinder-Stärke, Schwelle, Leistungsabhängigkeit,
  Bremskraft), Turm-Abweichung in Grad, Erzdetektor, HUD-Text, Spawn-Name, LCD-Titel, „Auf HUD zeigen“ u. a.
- Bewusst ausgelassen, mit Begründung: Verweise auf andere Blöcke/Laufzeitlisten, Aktionen, Doppelungen.

Stufe 2 (29.11.2026): Sensor-Reichweiten, Timer-Verzögerung und Warhead-Zündzeit mit belegter Umrechnung
(Vektor-Bestandteil, Vorzeichen, s ↔ ms); 131 Einstellungen in 52 Blocktypen. Auswertung als Werkzeug
`tools/terminal-tabelle.sh`.

Stufe 1 (29.11.2026):
- Abschnitt „Terminal“ zeigt alle Einstellungen des Blocks wie im Spiel: Reihenfolge, Beschriftung (Lokalisierung
  des Spiels), Grenzen (auch aus der Blockdefinition), Standard; Abweichungen markiert, „↺“ auf Standard.
- Grundlage: Datentabelle aus dem Spielcode (112 Einstellungen in 50 Blocktypen, nur 1:1 gespeicherte Werte).
- Fehlende Felder werden an der Stelle angelegt, an der das Spiel sie speichert; mehrere gleiche Blöcke gemeinsam.
- Nachbesserungen Blockauswahl/Fenster: schlanke Scroll-Anzeige statt Scrollbalken, kein Zurückspringen nach
  Änderungen, Inventar-Auswahl bleibt stehen, Mausrad blättert keine Varianten mehr, kompaktere Blockauswahl,
  Eigenschaften neu sortiert und auf-/zuklappbar mit Gedächtnis.

## 0.16.0 – Phase 16: Blockauswahl und Seitenleisten (29.11.2026)

- Blockauswahl wie das G-Menü bzw. das Creative-Menü: senkrechte Reiter mit Symbolen (Suche, Zuletzt, eigene
  Kategorien, Spielkategorien), daneben nur die Blöcke des gewählten Reiters; Kachelgröße per Schieber;
  Mausrad auf einer Variantengruppe blättert durch die Varianten.
- Selbst anpassen: Blöcke und Reiter per Ziehen umsortieren, eigene Kategorien anlegen/umbenennen/löschen und per
  Ziehen befüllen, Reiter ausblenden, „Zurücksetzen“; Blöcke auf die Schnellleiste ziehen. Gespeichert in den
  Einstellungen.
- Seitenleisten links/rechts ein- und ausklappbar (Knopf am Rand, Strg+B / Strg+Umschalt+B), Breite ziehbar.
- Testläufe speichern ihre Einstellungen im Testordner und verändern die eigenen Einstellungen nicht mehr.

## 0.15.0 – Phase 15: Inventar (29.11.2026)

- Neuer Abschnitt „Inventar“ in den Blockeinstellungen: Inhalt mit Namen aus dem Spiel, Menge, Volumen und
  Füllstand; Produktionsblöcke mit Eingang und Ausgang.
- Hinzufügen nur, was der Block im Spiel annimmt (Reaktor Uran, Generator Eis, Raffinerie Erz, Geschütz seine
  Munition …), Menge ändern, entfernen, „Auffüllen“ bis voll; mehrere gleiche Blöcke gemeinsam; rückgängig machbar.
- Vorhandene Gegenstände (Werkzeuge, Datapads …) bleiben unverändert; beim Einfügen im Spiel bleibt der Inhalt.
- Physik: Fracht „Inhalt der Blaupause“ rechnet mit dem echten Inhalt.

## 0.14.0 – Phase 14: Montagepunkte (29.11.2026)

- Blöcke halten nur, wo ein Montagepunkt einen passenden Montagepunkt eines Nachbarn berührt – wie im Spiel
  (Masken, Kopplungs-Tags, Blöcke ohne Montagepunkt-Liste). Die Vorschau wird sonst rot, Platzieren wird abgelehnt.
- Grüne Flächen in der Vorschau zeigen, wo der Block andocken kann (z. B. Triebwerk nur hinten).
- Spiegelmodus und Einfügen prüfen genauso; Verschieben/Drehen meldet nur einen Hinweis.
- Schalter „Montagepunkte prüfen“ in der Werkzeugkarte (für freies Entwerfen abschaltbar).
- Spiegelmodus: Beim Setzen einer Ebene per Klick zeigt eine Vorschau, wo sie landet.

## 0.13.0 – Phase 13: Spiegelmodus (29.11.2026)

- Spiegelmodus wie im Spiel (Taste M, Schalter „Symmetrie“): Ebenen X/Y/Z je Grid, frei versetzbar, auf einer
  Zelle oder zwischen zwei Zellen, per Zahl oder Klick auf einen Block setzbar; farbige Flächen in der Ansicht.
- Platzieren, Löschen, Anmalen und Einfügen werden an allen Ebenen mitgemacht (bis 8 Kopien, gespiegelte Varianten
  wie Aufhängung links/rechts samt Rad); die Vorschau zeigt alle Kopien; ein Rückgängig-Schritt.
- Die Ebenen stehen in der Blaupause wie beim Spiel (`XMirroxPlane` …) und erscheinen dort wieder.
- Testwerkzeuge: Umlaute in Dump- und Fotonamen erlaubt, Testordner heißt jetzt `private/test-blöcke`.
- Overlay „Schwerpunkt“ (Nachtrag): Mitte des Umrisses, Beschriftungen und Legende wie bei Raketenspielen;
  der Physik-Reiter zeigt, wie weit der Schwerpunkt von der Mitte entfernt liegt.

## 0.12.0 – Phase 12: Gyroskope und Schwerpunkt (28.11.2026)

- Reiter „Physik“, Abschnitt „Drehen“: Drehmoment und Strom der Gyros, Zeiten für 90°/180°, bis zur höchsten
  Drehgeschwindigkeit und zum Abbremsen je Achse; „Wunsch: 180° in … s“ zeigt, wie viele Gyros je Typ nötig sind.
- Drehmoment durch schiefen Schub je Richtung und ob die Gyros es ausgleichen.
- Fahrzeuge: Schwerpunkthöhe, Kippwinkel seitlich/längs, reichen die Gyros zum Aufrichten.
- Schalter „Schwerpunkt“: Schwerpunkt (Drehpunkt), Schubmittelpunkte als Pfeile und Radaufstandspunkte in der 3D-Ansicht.

## 0.11.0 – Phase 11: Fahrzeuge (28.11.2026)

Teil A – Räder bauen (28.11.2026):
- Eine Radaufhängung bekommt automatisch ihr Rad (eigenes Grid, verknüpft wie im Spiel); auch in der Vorschau.
- Löschen, Drehen, Verschieben, Spiegeln, Kopieren und die Höhe nehmen das Rad mit; alles in einem Rückgängig-Schritt.
- Einstellungen der Aufhängung: Höhe, Stärke, Reibung, Leistung, Tempolimit, Lenkwinkel, Antrieb/Lenkung/Bremsen.
- Beim Öffnen bekommen Aufhängungen ohne Rad (z. B. mit älteren Versionen gebaut) ihr Rad (rückgängig machbar).

Teil B – Rover-Physik (28.11.2026):
- Reiter „Physik“, Abschnitt „Fahrzeug“: Last je Rad (Schwerpunkt), Antrieb, Haftung je Boden, Beschleunigung,
  steilste Steigung, gebremst halten, Höchstgeschwindigkeit mit Grund, Strombedarf; Formeln aus dem Spielcode.
- Warnung, wenn ein Rad abhebt (Schwerpunkt außerhalb der Räder).

## 0.10.0 – Phase 10: Editor-Komfort (28.11.2026)

- Auswahl mit Pfeiltasten verschieben (Richtung nach der Kamera), Bild auf/ab = hoch/runter.
- Mehrere Blöcke auf einmal benennen („Triebwerk {n}“), ein-/ausschalten und gemeinsam einstellen.
- Terminal-Einstellungen: Schub-Override, Lampenfarbe/Radius/Intensität/Blinken, LCD-Text und Schriftgröße.

## 0.9.0 – Phase 9: Vorschau, Flammen, Malen (28.11.2026)

- Beim Platzieren zeigt die Vorschau das echte Modell in der gewählten Drehung (grün/rot), bei Triebwerken mit Flammenbereich.
- Schalter „Flammen“: Schadensbereich aller Triebwerke; der Reiter „Physik“ warnt, wenn Flammen eigene Blöcke treffen.
- Neues Werkzeug „Malen“ (P): Spielfarben-Palette (14 Plätze, änderbar), Pipette per Rechtsklick, Skins mit
  echten Texturen (DLC-Skins nur mit DLC), Auswahl anmalen, gleiche Farbe auswählen.

## 0.8.0 – Phase 8: Luftdichtheit und Belüfter (28.11.2026)

- Neuer Reiter „Luft“: dichte Räume mit Volumen, Belüftern, Füll- und Abpumpzeit, Schleusen mit Zykluszeit.
- Undichte Belüfter mit Leckstelle; Klick markiert Raum bzw. Leckweg in der 3D-Ansicht (durch den Rumpf sichtbar).
- Regeln wie im Spiel (IsAirTight, Montagepunkte, Türarten); Schalter „Türen offen“.

## 0.7.0 – Phase 7: echte Blockmodelle (28.11.2026)

- Die 3D-Ansicht zeigt die echten Modelle des Spiels (bzw. der Mods) mit Texturen und Lackfarbe –
  Triebwerke, Cockpits, Türen mit Flügeln usw. Umschalter „Modelle“ in der Werkzeugleiste.
- Panzerblöcke werden wie im Spiel aus Seitenplatten zusammengesetzt (Würfel, Schrägen, Ecken, Rundungen).
- Türen und andere Blöcke mit beweglichen Teilen zeigen ihre Unterteile (z. B. Türflügel).
- Behoben gegenüber dem ersten Stand: Man konnte in Triebwerke „hineinsehen“ (Drehrichtung der Dreiecke).
- Werkzeug `tools/testblaupause.sh`: viele Blöcke nebeneinander zum Ansehen.

## 0.6.0 – Phase 6: Blockeinstellungen und Skripte (28.11.2026)

- Name und Custom Data eines Blocks bearbeiten (Reiter „Eigenschaften“ → „Einstellungen“).
- Programmierblöcke: Skript anzeigen, bearbeiten, aus Datei einfügen, in Datei speichern, leeren;
  Standard-Argument; gespeicherten Skriptzustand optional leeren. Ausführen wird nicht unterstützt.
- Gruppen: anzeigen (Klick wählt die Blöcke), anlegen aus der Auswahl, Blöcke hinzufügen/entfernen,
  umbenennen, löschen. Liste aller Programmierblöcke.
- Alles mit Rückgängig/Wiederholen und verlustfrei gespeichert.
- Testwerkzeug `tools/ui-test.py`: Oberflächentests als Textabläufe, ohne Klick-Koordinaten.

## 0.5.0 – Phase 5: Bauanleitung (28.11.2026)

- Neuer Reiter „Bauanleitung“ im Editor: Ebenen-Modus (Achse und Richtung wählbar) und Schritt-Modus
  (Baureihenfolge vom Kern nach außen, jeder Block hängt an einem gebauten), Blättern mit ← → und Schieberegler.
- Stückliste für Ebene, Grid oder ganze Blaupause: Komponenten, Barren und Erz – mit Assembler-Effizienz der
  Welt, Raffinerie und Ausbeute-Modulen, alles aus Rezepten und Spielcode.
- Export als eigenständige, druckbare HTML-Datei mit Bildern je Ebene; PDF über den Browser-Druck.
- Physik: Die Inventargröße heißt jetzt richtig „Block-Inventargröße der Welt“ (Standard 1).

## 0.4.0 – Phase 4: Physik (28.11.2026)

- Neuer Reiter „Physik“ im Editor: Planet (auch Mod-Planeten) mit Durchmesser, Höhe, Fracht (Masse oder
  Füllstand mit Gegenstand und Inventargröße der Welt) und Richtung weg vom Planeten.
- Schub, TWR und Beschleunigung für alle 6 Richtungen, bezogen auf das Hauptcockpit; Wirkungsgrad je
  Triebwerkstyp abhängig von der Luftdichte.
- Ampel (reicht / knapp / reicht nicht), Schweben auf der gewählten Höhe und maximale Schwebehöhe.
- Strom (Erzeugung gegen Bedarf im Leerlauf, beim Schweben und bei Volllast, Batterielaufzeit) und
  Wasserstoff (L/s, Tanks, Flugzeit).
- Annahmen und Formeln offen im UI; alle Werte aus den Spieldateien bzw. dem Spielcode.
- Standard-Durchmesser der Planeten aus den mitgelieferten Welten des Spiels.
- Behoben: Gyroskope galten als Triebwerke, weil sie ebenfalls `ForceMagnitude` haben.

## 0.3.2 – Editor-Oberfläche und Blockauswahl (28.11.2026)

- Editor im Aufbau anderer 3D-Editoren: Werkzeugleiste mit Symbolen (Öffnen, Speichern, Speichern unter,
  Rückgängig, Werkzeuge, Drehen, Spiegeln, Ansichten), Seitenbereiche mit Überschriften, Statusleiste
  (Meldung, Modus, Auswahl, Zelle unter der Maus), Achsenanzeige unten links, Strg+S speichert.
- Blockauswahl wie im Spiel: Bilder der Blöcke (aus den DDS-Dateien des Spiels bzw. der Mods), Kategorien des
  Baumenüs, Variantengruppen in einem Feld.
- Schnellleiste mit 9 Plätzen (Rechtsklick auf einen Block heftet ihn an, Tasten 1–9) und „zuletzt benutzt“.
- Behoben: Beim Tippen in die Blocksuche ging der Fokus verloren und Tasten lösten Editor-Befehle aus.

## 0.3.1 – Editor nach Feedback (28.11.2026)

- Editor als eigener Tab; „Blaupausen“ ist jetzt eine Übersicht mit großen Vorschaubildern (Klick öffnet im Editor).
- Rechtsklick löscht den Block unter der Maus (wie im Spiel); Kamera verschieben mit Umschalt + mittlerer Maustaste.
- Bodenraster bleibt nach dem ersten Block sichtbar und wächst mit der Blaupause.
- Rasterlinien liegen auf den Zellgrenzen – Blöcke sitzen in den Feldern statt auf den Schnittpunkten.

## 0.3.0 – Phase 3: Editor (27.11.2026)

- Blöcke platzieren (Palette mit Suche, Vorschau grün/rot, R/F/V drehen), löschen, drehen, spiegeln (Regeln wie
  im Spiel, an Ort oder als Kopie), kopieren und einfügen – auch zwischen Blaupausen.
- Undo/Redo, Auswahl per Klick, Umschalt, Rahmen und Strg+A.
- Neue leere Blaupause (Large oder Small).
- DLC-Blöcke lassen sich nur platzieren, wenn das DLC unter „Meine DLCs“ steht.
- Blockgruppen werden beim Bearbeiten mitgeführt, die DLC-Liste der Blaupause beim Speichern angepasst.
- Kamera wie in Blender (mittlere Maustaste, Ziffernblock-Ansichten, Auswahl zentrieren).

## 0.2.0 – Phase 2: Blaupausen laden, anzeigen, speichern (27.11.2026)

- Blaupausen-Liste (lokal und Workshop) mit Vorschaubildern und Suche.
- 3D-Ansicht mit Platzhalterquadern in richtiger Größe, Lage, Ausrichtung und Farbe; alle Grids samt Subgrids;
  Block anklicken für Details; Grids ein-/ausblenden.
- Verlustfreies Speichern: unveränderte Teile bleiben Byte für Byte gleich. Vorher automatisches Backup,
  danach wird die Cache-Datei des Spiels gelöscht. Workshop-Blaupausen nur „Speichern unter“.
- DLCs: „Meine DLCs“ mit Vorschlag, DLC-Kennzeichnung im Katalog und in Blaupausen.
- Größenangaben in beiden XML-Formen (z. B. Leitern) werden gelesen.

## 0.1.0 – Phase 1: Spieldaten einlesen (27.11.2026)

- Blöcke, Komponenten, Rezepte und Planeten aus Spiel und Mods lesen, wie das Spiel: alle `.sbc` in allen
  Unterordnern, erst das Spiel, dann die Mods in Ladereihenfolge, spätere überschreiben frühere.
- Lokalisierung aus den `.resx` von Spiel und Mods (Deutsch/Englisch, Rückfall auf Englisch),
  inklusive `{LOC:…}`-Verweisen in Mod-Namen.
- Blockkatalog mit Suche, Filtern und Detailansicht; Masse aus den Komponenten.
- Mods: aktivieren, Reihenfolge, Mod-Liste aus einem Spielstand übernehmen, Namen aus den Spielständen,
  Kennzeichnung von Mods mit C#-Skripten.
- Einstellungen: Sprache ohne Neustart, Pfade automatisch erkannt (Steam-Bibliotheken, Proton) und überschreibbar.
- Tests gegen die echte Installation und Prüfskripte in `tools/`.
