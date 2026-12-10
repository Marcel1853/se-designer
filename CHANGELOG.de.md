# Changelog

[English](CHANGELOG.md) · Deutsch

## 0.29.0 – Ausschneiden, Verschiebe-Pfeile, Überschreiben, aufgeräumte Leiste (10.12.2026)

### Bearbeiten
- **Ausschneiden** (Strg + X oder Rechtsklick): kopiert die Auswahl und entfernt sie in einem Undo-Schritt. Räder
  gehen mit ihren Aufhängungen mit.
- **Verschieben mit Pfeilen:** Der Knopf **Verschieben** (Leiste oder Rechtsklick) zeigt drei Pfeile an der Auswahl
  (X rot, Y grün, Z blau). Ziehen an einem Pfeil verschiebt Zelle für Zelle, Loslassen übernimmt als ein
  Undo-Schritt, Esc beendet das Werkzeug. G und die Pfeiltasten gehen weiter.
- **Überschreiben beim Verschieben und Einfügen:** Blöcke im Weg halten dich nicht mehr auf. Sie werden orange
  markiert, und bevor etwas ersetzt wird, kommt die Frage „N vorhandene Blöcke werden ersetzt“. „Nicht mehr fragen“
  gilt für diese Sitzung oder für immer und lässt sich in den Einstellungen wieder einschalten. Ersetzen samt
  Verschieben oder Einfügen ist ein Undo-Schritt.
- **Neben dem Schiff einfügen:** Zeigt die Maus beim Einfügen ins Leere, schwebt die Kopie auf einer Ebene auf Höhe
  des Schiffs (Bild↑/↓ verschiebt die Ebene) und lässt sich dort auch ohne Montagepunkt setzen – danach mit den
  Pfeilen ans Schiff schieben. Beim Speichern weist SE Designer auf lose Teile hin: Im Spiel fallen sie ab, sobald
  im Grid ein Block entfernt wird.
- **Die Einfüge-Vorschau zeigt die echten Blockmodelle**, gedreht und gespiegelt, wie sie gesetzt werden.

### Spiegeln
- Neues Menü **Spiegeln an** mit der Achse oben: **Gespiegelt kopieren** nimmt die gespiegelte Auswahl als Vorschau in
  die Hand (Klick setzt, N spiegelt nochmal), **an Ort** und **an Spiegelebene**.
- Ohne Auswahl nimmt „Gespiegelt kopieren“ das, was du schon kopiert hast. Mit einer Kopie in der Hand bietet das
  Menü **Kopie in der Hand spiegeln** an.

### Werkzeugleiste und Blockleiste
- Die Werkzeugleiste ist in Gruppen sortiert: Bauwerkzeuge, Bearbeiten (Ausschneiden, Kopieren, Einfügen, Löschen,
  Verschieben), Menüs **Drehen um ▾** und **Spiegeln an ▾**. Die Tooltips zeigen die Tasten.
- Die Blockleiste unten lässt sich am oberen Rand größer und kleiner ziehen (Doppelklick: Standardhöhe). Eine höhere
  Leiste zeigt mehr Reihen statt gestreckter Karten, und eine offene Variantengruppe quetscht die Karten nicht mehr.
- Knopf **Kategorien**: ein Menü mit allen Kategorien und ihren Blöcken. Ein gewählter Block öffnet unten seine
  Variantengruppe.

### Updates
- Linux (deb/rpm): Das Update wird gleich installiert (Passwortabfrage des Systems) und SE Designer startet neu.
  Brichst du ab, öffnet sich das Paket wie bisher in der Softwareverwaltung.
- Windows: Der Installer läuft ohne Assistent und startet SE Designer danach neu (ungetestet).

## 0.28.0 – Spiegelkopien, Radaufhängung richtig herum (08.12.2026)

### Spiegeln
- **Kopie an der Spiegelebene:** neuer Knopf in der Spiegel-Leiste. Er legt eine gespiegelte Kopie der Auswahl auf
  die andere Seite der Spiegelebene des Grids – praktisch, wenn du vergessen hast, den Spiegelmodus einzuschalten.
  Ohne Spiegelebene wird an der Mitte des Grids gespiegelt.
- **N beim Einfügen** spiegelt kopierte Blöcke oder einen Baustein links ↔ rechts, bevor du sie setzt.
- Blöcke, die es als linke und rechte Variante gibt, werden wie im Spiel getauscht, auch Radaufhängungen samt Rad.

### Radaufhängungen
- Beim Platzieren und wenn die Maus über einer Aufhängung oder ihrem Rad ist, zeigt eine Markierung, ob sie richtig
  herum sitzt: grünes ✓, rotes ✗ (auf dem Kopf), gelbes ! (seitlich). Bei mehreren ausgewählten gibt es eine
  Zusammenfassung. Der Schalter **Radaufhängung** in der Ansichtsleiste blendet sie aus.

### Behoben
- Umschalt + Ziehen ohne Mausbewegung konnte mehrere große Blöcke auf einmal setzen.

## 0.27.0 – Blöcke ersetzen, Reihen und Flächen ziehen, Grid-Menü (07.12.2026)

### Bauen
- **Blöcke ersetzen** (Strg + H oder Rechtsklick): Block wählen, der ersetzt wird, und den neuen Block. Angeboten
  werden nur Blöcke mit gleicher Größe und Grid-Größe, ähnliche zuerst (z. B. schwere Panzerung in derselben Form).
  Bereich: ganze Blaupause, ein Grid oder die Auswahl. Maske: Farben behalten, Auswahl schützen, Grids auslassen. Die
  Treffer sind in der Ansicht markiert; Lage, Drehung, Farbe und Skin bleiben. Ein Undo-Schritt.
- **Reihen und Flächen ziehen:** Mit einem Block in der Hand Umschalt halten und ziehen – setzt eine Reihe oder Fläche
  auf einmal. Belegte Plätze werden übersprungen, ein Undo-Schritt.
- **Pipette:** Taste I oder das Kontextmenü nimmt den Block unter der Maus gleich gedreht in die Hand.

### Grids
- **Rechtsklick in der Grid-Liste:** Grid umbenennen (mit „Name der Blaupause übernehmen“), als Hauptgrid festlegen,
  aus-/einblenden, Grid löschen. Der Grid-Name ist unabhängig vom Namen der Blaupause.
- Wer alle Blöcke eines Grids löscht, entfernt jetzt auch das Grid – so lässt sich die Blaupause wieder speichern.
  Ältere Arbeitsstände mit leeren Grids bekommen einen Knopf **Leere Grids entfernen**.

### Steuerung
- **Strg + linke Maustaste ziehen** verschiebt die Ansicht. Umschalt + mittlere Maustaste verschiebt wieder (vorher
  drehte sie).
- Ziehen über die Oberfläche markiert keinen Text mehr aus Versehen.

## 0.26.0 – Förderweg: Rohrart, durch Wände, Abzweigungen (05.12.2026)

### Förderweg legen
- **Förderweg legen** öffnet jetzt ein Fenster mit Einstellungen. Das Programm merkt sie sich.
- **Rohrart:** gerades Stück und Kurve aus allen passenden Förderleitungen der Rastergröße wählen (normal, verstärkt,
  Förderleitung), mit den Namen aus dem Spiel. DLC-Stücke nur, wenn du das DLC hast.
- **Verstärkte Rohre:** wählbar, wohin die offene Seite zeigt (zum Raum, nach außen, oben oder unten).
- **Durch Wände führen** (standardmäßig aus): Panzerblöcke im Weg werden durch verstärkte Förderleitungen ersetzt, aber
  nur, wenn der Weg dadurch deutlich kürzer wird. Fenster, Schrägen und Funktionsblöcke werden nie ersetzt.
- **Abzweigungen:** Trifft eine neue Leitung auf ein Rohr, wird es zum T-Stück oder bei Bedarf zur
  Förderleitungsweiche.
- **Mehrere Ziele:** Startblock und beliebig viele Ziele auswählen; jedes Ziel wird an die nächste Stelle der Leitung
  angeschlossen. Alles ist ein Undo-Schritt.
- Ist danach ein Raum undicht, weist ein Hinweis auf den Reiter „Luft“ hin.

### Wiki
- Englische Startseite, mehr zur Luft-Seite und zum Förderweg, mit Screenshot und GIF.

## 0.25.0 – Fahrtrichtung, Ansicht ausrichten, Hauptgrid (05.12.2026)

### Fahrtrichtung und Hauptcockpit
- Knopf **Fahrtrichtung**: Hologramm-Pfeil auf dem Bauplatz zeigt, wo für die Physik vorne ist (Hauptcockpit, sonst
  erstes Cockpit).
- Schauen mehrere Cockpits in verschiedene Richtungen und keins ist Hauptcockpit, weist ein Hinweis darauf hin. Von dort
  lässt sich das Hauptcockpit direkt festlegen. Der Hinweis ist abschaltbar (auch in den Einstellungen).
- Passagiersitze und andere Sitze ohne Steuerung bestimmen nicht mehr, wo vorne ist.

### Ansicht ausrichten
- Blaupausen mit mehreren Grids stehen nicht mehr hochkant: Die Ansicht richtet sich jetzt automatisch nach dem
  Hauptcockpit bzw. dem größten Grid statt nach dem ersten Grid der Datei. Umstellbar in der Werkzeugleiste
  (automatisch, größtes Grid, Cockpit, erstes Grid). Nur die Ansicht dreht sich, die Datei bleibt unverändert.

### Hauptgrid festlegen
- Unter **Grids** lässt sich jedes Grid **als Hauptgrid** (erstes Grid) festlegen, z. B. die Station statt eines kleinen
  Schiffs. Alles Angeschlossene bleibt erhalten. Danach öffnet sich „Speichern unter“ mit seinem Namen, das Original
  bleibt unverändert.
- Die Blaupausen-Liste richtet die Größe (Large/Small) jetzt nach dem Hauptgrid, wie schon „Station“. Weitere Größen
  stehen in Klammern, z. B. „Large (+ Small)“.

### Behoben
- Beim Öffnen einer anderen Blaupause blieben die Maße der vorherigen stehen.
- Nach einem Sprachwechsel standen die Blocknamen in der Schnellleiste noch in der alten Sprache.

## 0.24.0 – KI-Anbindung, Tastenbelegung, Flugmodus, Logs (05.12.2026)

### KI-Programme (MCP-Server)
- SE Designer ist jetzt auch ein **MCP-Server** (Model Context Protocol). KI-Programme wie Claude Code können
  Blaupausen öffnen oder neu anlegen, Blöcke suchen, setzen, Quader füllen (auch hohl), löschen, anmalen,
  rückgängig machen, die Physik prüfen, Bausteine verwenden und speichern. Es gelten dieselben Regeln wie im Editor:
  Montagepunkte, Meine DLCs, Sicherung vor dem Überschreiben, nur lokale Blaupausen werden überschrieben.
- **Live:** Einstellungen → MCP-Server für KI-Programme (Standard aus, nur 127.0.0.1, Port 47863). Die KI baut an der
  offenen Blaupause, die Ansicht folgt sofort, Strg+Z nimmt Änderungen zurück. Ungespeicherte Änderungen verwirft sie
  nur auf ausdrücklichen Wunsch.
- **Ohne Fenster:** `se-designer --mcp` bearbeitet die Dateien direkt. Fertige Befehle zum Eintragen zeigt die
  Einstellungskarte, Einzelheiten das Wiki „MCP-Server“.

### Tastenbelegung
- Neuer Reiter **Tastenbelegung**: jede Aktion des Editors umbelegen (bis zu zwei Tasten), Doppelbelegungen werden rot
  markiert, zurücksetzen je Aktion oder alles. Die Hinweise im Editor zeigen immer die eigene Belegung.
- Maus: Verschieben und Zoomen zwischen Umschalt und Strg + mittlerer Taste tauschen, Alt + links abschaltbar.

### Flugmodus
- **Umschalt + Leertaste** wie in Blender: mit W/A/S/D durch große Stationen fliegen, Leertaste/C hoch und runter, die
  Maus schaut sich um, das Mausrad stellt die Geschwindigkeit ein, Umschalt fliegt schneller.
- Klick, Enter oder nochmal Umschalt + Leertaste bleibt dort, Esc oder Rechtsklick springt zurück. Alle Flugtasten sind
  umstellbar.

### Logs und Fehlerberichte
- Knopf **Logs** oben: Programm-Log, eigenes Log für KI-Aufrufe und Absturzberichte, live mit Filter, Kopieren und
  Ordner öffnen. Nach einem Absturz fragt SE Designer beim nächsten Start nach dem Bericht.
- **Fehlerbericht erstellen** fasst alles in einer Datei zusammen (der Benutzerordner wird dabei zu `~`).
  **Auf GitHub melden** und **Idee vorschlagen** öffnen die passende Seite im Browser.

### Bausteine
- R/F/V dreht einen Baustein beim Einsetzen jetzt wirklich; angedockt wird der Punkt, der danach zur Fläche zeigt.
  Tab wählt einen anderen Punkt, D schaltet das Andocken aus (frei an die Fläche setzen).
- Bausteine können einen deutschen und einen englischen Namen haben.

### Behoben
- Beim Start griff der Editor kurz auf noch nicht geladene Einstellungen zu.

## 0.23.0 – Werft-Funktionen (05.12.2026)

### Physik
- Probleme-Liste in Rot (scheitert im Spiel) und Gelb (knapp): keine Stromquelle, keine Triebwerke, kein Schub nach
  oben, Schub reicht auf dem Planeten nicht oder nur knapp, zu wenige Gyros, kein Cockpit, Wasserstoff-Triebwerke ohne
  Tank, Atmosphären-Triebwerke ohne Luft, Ionen-Triebwerke in dichter Luft, keine Landefüße. Stationen werden nur auf
  Strom geprüft.
- Abheben: stärkste Schwerkraft, in der das Schiff noch abhebt – ohne Luft und in Luft. Bedarfsmarke im Schub-Balken
  nach oben. PCU der Blaupause.
- **Gelenke verstellen:** Rotoren und Scharniere (Grad) und Kolben (Meter) lassen sich im Reiter Physik verstellen; was
  daran hängt, bewegt sich mit, Masse, Schwerpunkt und Trägheit werden neu gerechnet. Angedockte Schiffe lassen sich
  aus der Rechnung nehmen.
- Triebwerksflammen werden gegen die echte Form der Blöcke geprüft (auch Schrägen) statt gegen volle Würfel.

### Neue Blaupausen
- **Neu** (Blaupausen-Liste, Editor, Strg+N): Name, Art (Raumschiff, Fahrzeug, Station), Gridgröße, Beschreibung und
  Vorschaubild. Eine Station wird als statisches Grid angelegt. Beschreibung und Vorschaubild lassen sich später unter
  Eigenschaften ändern, auch „Aus Ansicht“.
- Die Physik zeigt nur, was zur Art passt (Station ohne Schub und Abheben, Fahrzeug mit Rädern).

### Bausteine
- Eine Auswahl lässt sich als **Baustein** speichern (Rechtsklick → „Als Baustein speichern …“): Name und Art
  (Cockpit, Antrieb, Rumpf, Fracht, Energie, Sonstiges). Ein Baustein ist eine normale Blaupause im Datenordner.
- Andockpunkte werden erkannt (bevorzugt auf Förder-, Verbinder- und Mergeblöcken) und lassen sich im geöffneten
  Baustein per Rechtsklick setzen oder entfernen.
- Leiste unten mit Umschalter **Blöcke / Bausteine**; einsetzen per Klick, der orange Andockpunkt dockt an der Fläche
  unter der Maus an. Karten zeigen Masse, PCU und Komponenten.

### Ansichten
- **Funktion:** Blöcke in der Farbe ihrer Aufgabe (Waffen, Energie, Antrieb, Logistik, Produktion, Steuerung,
  Panzerung) nach den Kategorien des Baumenüs im Spiel, mit Legende.
- **Förder-Netz:** Blöcke je Netz eingefärbt, nicht angeschlossene rot, Lücken (falsch gedreht, klein gegen groß) als
  rote Punkte.
- Weitere Wirkbereiche bei Auswahl: Sendereichweite von Antenne und Bake, Erzdetektor, Schwerkraftfeld,
  Zielreichweite von Geschütztürmen.
- Große Blaupausen laden einfachere Modellstufen (LOD); die Grenze steht in den Einstellungen.

### Bauen
- **Subgrids:** Rotor-, Scharnier- und Kolbenkopf anlegen, Verbindung lösen, Auswahl als eigenes Grid abtrennen, zwei
  Grids zusammenschweißen.
- **Förderweg legen:** zwei Blöcke auswählen, SE Designer legt den kürzesten freien Weg mit richtig gedrehten Rohren
  und Kurven.

### Sonstiges
- **Arbeitsstand über Neustarts:** Beim Start öffnet SE Designer die zuletzt offene Blaupause wieder, mit Verlauf und
  ungespeicherten Änderungen (einstellbar unter Einstellungen → Beim Start). Wurde die Datei inzwischen woanders
  geändert, gilt die Datei.
- **Mod-Namen aus dem Workshop:** Mods ohne Namen holen ihren Namen auf Knopfdruck von Steam; danach offline gespeichert.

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

## 0.19.0 – Offene Ideenliste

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

## 0.18.0 – Ins Innere schauen

- Knopf „Schnitt“ bzw. Taste H: blendet Blöcke eines Grids jenseits einer Ebene aus – „Darüber ausblenden“ (Dach
  weg), „Darunter ausblenden“ oder „Nur diese Ebene“, entlang X, Y oder Z. Bild↑/Bild↓ blättert Ebene für Ebene
  (bei einer Auswahl mit Umschalt, sonst verschieben die Tasten die Auswahl).
- Klicks und Rahmenauswahl gehen durch ausgeblendete Blöcke hindurch; diese bleiben in der Blaupause und belegen
  ihre Zellen. Physik, Luft, Bauanleitung und Speichern sehen weiter alle Blöcke.
- Ausgeblendete Blöcke wahlweise als durchsichtiger Umriss (ein-/ausschaltbar). Anzeige, wie viele Blöcke
  ausgeblendet sind, und „Alles zeigen“.
- Intern: 3D-Ansicht aufgeteilt (Achsenanzeige, Platzier-Vorschau, Spiegelebenen, Schnitt, Export-Rand je eigene Datei).

## 0.17.0 – Alle Blockeinstellungen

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

## 0.16.0 – Blockauswahl und Seitenleisten (29.11.2026)

- Blockauswahl wie das G-Menü bzw. das Creative-Menü: senkrechte Reiter mit Symbolen (Suche, Zuletzt, eigene
  Kategorien, Spielkategorien), daneben nur die Blöcke des gewählten Reiters; Kachelgröße per Schieber;
  Mausrad auf einer Variantengruppe blättert durch die Varianten.
- Selbst anpassen: Blöcke und Reiter per Ziehen umsortieren, eigene Kategorien anlegen/umbenennen/löschen und per
  Ziehen befüllen, Reiter ausblenden, „Zurücksetzen“; Blöcke auf die Schnellleiste ziehen. Gespeichert in den
  Einstellungen.
- Seitenleisten links/rechts ein- und ausklappbar (Knopf am Rand, Strg+B / Strg+Umschalt+B), Breite ziehbar.
- Testläufe speichern ihre Einstellungen im Testordner und verändern die eigenen Einstellungen nicht mehr.

## 0.15.0 – Inventar (29.11.2026)

- Neuer Abschnitt „Inventar“ in den Blockeinstellungen: Inhalt mit Namen aus dem Spiel, Menge, Volumen und
  Füllstand; Produktionsblöcke mit Eingang und Ausgang.
- Hinzufügen nur, was der Block im Spiel annimmt (Reaktor Uran, Generator Eis, Raffinerie Erz, Geschütz seine
  Munition …), Menge ändern, entfernen, „Auffüllen“ bis voll; mehrere gleiche Blöcke gemeinsam; rückgängig machbar.
- Vorhandene Gegenstände (Werkzeuge, Datapads …) bleiben unverändert; beim Einfügen im Spiel bleibt der Inhalt.
- Physik: Fracht „Inhalt der Blaupause“ rechnet mit dem echten Inhalt.

## 0.14.0 – Montagepunkte (29.11.2026)

- Blöcke halten nur, wo ein Montagepunkt einen passenden Montagepunkt eines Nachbarn berührt – wie im Spiel
  (Masken, Kopplungs-Tags, Blöcke ohne Montagepunkt-Liste). Die Vorschau wird sonst rot, Platzieren wird abgelehnt.
- Grüne Flächen in der Vorschau zeigen, wo der Block andocken kann (z. B. Triebwerk nur hinten).
- Spiegelmodus und Einfügen prüfen genauso; Verschieben/Drehen meldet nur einen Hinweis.
- Schalter „Montagepunkte prüfen“ in der Werkzeugkarte (für freies Entwerfen abschaltbar).
- Spiegelmodus: Beim Setzen einer Ebene per Klick zeigt eine Vorschau, wo sie landet.

## 0.13.0 – Spiegelmodus (29.11.2026)

- Spiegelmodus wie im Spiel (Taste M, Schalter „Symmetrie“): Ebenen X/Y/Z je Grid, frei versetzbar, auf einer
  Zelle oder zwischen zwei Zellen, per Zahl oder Klick auf einen Block setzbar; farbige Flächen in der Ansicht.
- Platzieren, Löschen, Anmalen und Einfügen werden an allen Ebenen mitgemacht (bis 8 Kopien, gespiegelte Varianten
  wie Aufhängung links/rechts samt Rad); die Vorschau zeigt alle Kopien; ein Rückgängig-Schritt.
- Die Ebenen stehen in der Blaupause wie beim Spiel (`XMirroxPlane` …) und erscheinen dort wieder.
- Testwerkzeuge: Umlaute in Dump- und Fotonamen erlaubt, Testordner heißt jetzt `private/test-blöcke`.
- Overlay „Schwerpunkt“ (Nachtrag): Mitte des Umrisses, Beschriftungen und Legende wie bei Raketenspielen;
  der Physik-Reiter zeigt, wie weit der Schwerpunkt von der Mitte entfernt liegt.

## 0.12.0 – Gyroskope und Schwerpunkt (28.11.2026)

- Reiter „Physik“, Abschnitt „Drehen“: Drehmoment und Strom der Gyros, Zeiten für 90°/180°, bis zur höchsten
  Drehgeschwindigkeit und zum Abbremsen je Achse; „Wunsch: 180° in … s“ zeigt, wie viele Gyros je Typ nötig sind.
- Drehmoment durch schiefen Schub je Richtung und ob die Gyros es ausgleichen.
- Fahrzeuge: Schwerpunkthöhe, Kippwinkel seitlich/längs, reichen die Gyros zum Aufrichten.
- Schalter „Schwerpunkt“: Schwerpunkt (Drehpunkt), Schubmittelpunkte als Pfeile und Radaufstandspunkte in der 3D-Ansicht.

## 0.11.0 – Fahrzeuge (28.11.2026)

Teil A – Räder bauen (28.11.2026):
- Eine Radaufhängung bekommt automatisch ihr Rad (eigenes Grid, verknüpft wie im Spiel); auch in der Vorschau.
- Löschen, Drehen, Verschieben, Spiegeln, Kopieren und die Höhe nehmen das Rad mit; alles in einem Rückgängig-Schritt.
- Einstellungen der Aufhängung: Höhe, Stärke, Reibung, Leistung, Tempolimit, Lenkwinkel, Antrieb/Lenkung/Bremsen.
- Beim Öffnen bekommen Aufhängungen ohne Rad (z. B. mit älteren Versionen gebaut) ihr Rad (rückgängig machbar).

Teil B – Rover-Physik (28.11.2026):
- Reiter „Physik“, Abschnitt „Fahrzeug“: Last je Rad (Schwerpunkt), Antrieb, Haftung je Boden, Beschleunigung,
  steilste Steigung, gebremst halten, Höchstgeschwindigkeit mit Grund, Strombedarf; Formeln aus dem Spielcode.
- Warnung, wenn ein Rad abhebt (Schwerpunkt außerhalb der Räder).

## 0.10.0 – Editor-Komfort (28.11.2026)

- Auswahl mit Pfeiltasten verschieben (Richtung nach der Kamera), Bild auf/ab = hoch/runter.
- Mehrere Blöcke auf einmal benennen („Triebwerk {n}“), ein-/ausschalten und gemeinsam einstellen.
- Terminal-Einstellungen: Schub-Override, Lampenfarbe/Radius/Intensität/Blinken, LCD-Text und Schriftgröße.

## 0.9.0 – Vorschau, Flammen, Malen (28.11.2026)

- Beim Platzieren zeigt die Vorschau das echte Modell in der gewählten Drehung (grün/rot), bei Triebwerken mit Flammenbereich.
- Schalter „Flammen“: Schadensbereich aller Triebwerke; der Reiter „Physik“ warnt, wenn Flammen eigene Blöcke treffen.
- Neues Werkzeug „Malen“ (P): Spielfarben-Palette (14 Plätze, änderbar), Pipette per Rechtsklick, Skins mit
  echten Texturen (DLC-Skins nur mit DLC), Auswahl anmalen, gleiche Farbe auswählen.

## 0.8.0 – Luftdichtheit und Belüfter (28.11.2026)

- Neuer Reiter „Luft“: dichte Räume mit Volumen, Belüftern, Füll- und Abpumpzeit, Schleusen mit Zykluszeit.
- Undichte Belüfter mit Leckstelle; Klick markiert Raum bzw. Leckweg in der 3D-Ansicht (durch den Rumpf sichtbar).
- Regeln wie im Spiel (IsAirTight, Montagepunkte, Türarten); Schalter „Türen offen“.

## 0.7.0 – echte Blockmodelle (28.11.2026)

- Die 3D-Ansicht zeigt die echten Modelle des Spiels (bzw. der Mods) mit Texturen und Lackfarbe –
  Triebwerke, Cockpits, Türen mit Flügeln usw. Umschalter „Modelle“ in der Werkzeugleiste.
- Panzerblöcke werden wie im Spiel aus Seitenplatten zusammengesetzt (Würfel, Schrägen, Ecken, Rundungen).
- Türen und andere Blöcke mit beweglichen Teilen zeigen ihre Unterteile (z. B. Türflügel).
- Behoben gegenüber dem ersten Stand: Man konnte in Triebwerke „hineinsehen“ (Drehrichtung der Dreiecke).
- Werkzeug `tools/testblaupause.sh`: viele Blöcke nebeneinander zum Ansehen.

## 0.6.0 – Blockeinstellungen und Skripte (28.11.2026)

- Name und Custom Data eines Blocks bearbeiten (Reiter „Eigenschaften“ → „Einstellungen“).
- Programmierblöcke: Skript anzeigen, bearbeiten, aus Datei einfügen, in Datei speichern, leeren;
  Standard-Argument; gespeicherten Skriptzustand optional leeren. Ausführen wird nicht unterstützt.
- Gruppen: anzeigen (Klick wählt die Blöcke), anlegen aus der Auswahl, Blöcke hinzufügen/entfernen,
  umbenennen, löschen. Liste aller Programmierblöcke.
- Alles mit Rückgängig/Wiederholen und verlustfrei gespeichert.
- Testwerkzeug `tools/ui-test.py`: Oberflächentests als Textabläufe, ohne Klick-Koordinaten.

## 0.5.0 – Bauanleitung (28.11.2026)

- Neuer Reiter „Bauanleitung“ im Editor: Ebenen-Modus (Achse und Richtung wählbar) und Schritt-Modus
  (Baureihenfolge vom Kern nach außen, jeder Block hängt an einem gebauten), Blättern mit ← → und Schieberegler.
- Stückliste für Ebene, Grid oder ganze Blaupause: Komponenten, Barren und Erz – mit Assembler-Effizienz der
  Welt, Raffinerie und Ausbeute-Modulen, alles aus Rezepten und Spielcode.
- Export als eigenständige, druckbare HTML-Datei mit Bildern je Ebene; PDF über den Browser-Druck.
- Physik: Die Inventargröße heißt jetzt richtig „Block-Inventargröße der Welt“ (Standard 1).

## 0.4.0 – Physik (28.11.2026)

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

## 0.3.0 – Editor (27.11.2026)

- Blöcke platzieren (Palette mit Suche, Vorschau grün/rot, R/F/V drehen), löschen, drehen, spiegeln (Regeln wie
  im Spiel, an Ort oder als Kopie), kopieren und einfügen – auch zwischen Blaupausen.
- Undo/Redo, Auswahl per Klick, Umschalt, Rahmen und Strg+A.
- Neue leere Blaupause (Large oder Small).
- DLC-Blöcke lassen sich nur platzieren, wenn das DLC unter „Meine DLCs“ steht.
- Blockgruppen werden beim Bearbeiten mitgeführt, die DLC-Liste der Blaupause beim Speichern angepasst.
- Kamera wie in Blender (mittlere Maustaste, Ziffernblock-Ansichten, Auswahl zentrieren).

## 0.2.0 – Blaupausen laden, anzeigen, speichern (27.11.2026)

- Blaupausen-Liste (lokal und Workshop) mit Vorschaubildern und Suche.
- 3D-Ansicht mit Platzhalterquadern in richtiger Größe, Lage, Ausrichtung und Farbe; alle Grids samt Subgrids;
  Block anklicken für Details; Grids ein-/ausblenden.
- Verlustfreies Speichern: unveränderte Teile bleiben Byte für Byte gleich. Vorher automatisches Backup,
  danach wird die Cache-Datei des Spiels gelöscht. Workshop-Blaupausen nur „Speichern unter“.
- DLCs: „Meine DLCs“ mit Vorschlag, DLC-Kennzeichnung im Katalog und in Blaupausen.
- Größenangaben in beiden XML-Formen (z. B. Leitern) werden gelesen.

## 0.1.0 – Spieldaten einlesen (27.11.2026)

- Blöcke, Komponenten, Rezepte und Planeten aus Spiel und Mods lesen, wie das Spiel: alle `.sbc` in allen
  Unterordnern, erst das Spiel, dann die Mods in Ladereihenfolge, spätere überschreiben frühere.
- Lokalisierung aus den `.resx` von Spiel und Mods (Deutsch/Englisch, Rückfall auf Englisch),
  inklusive `{LOC:…}`-Verweisen in Mod-Namen.
- Blockkatalog mit Suche, Filtern und Detailansicht; Masse aus den Komponenten.
- Mods: aktivieren, Reihenfolge, Mod-Liste aus einem Spielstand übernehmen, Namen aus den Spielständen,
  Kennzeichnung von Mods mit C#-Skripten.
- Einstellungen: Sprache ohne Neustart, Pfade automatisch erkannt (Steam-Bibliotheken, Proton) und überschreibbar.
- Tests gegen die echte Installation und Prüfskripte in `tools/`.
