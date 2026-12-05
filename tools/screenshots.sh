#!/usr/bin/env bash
# Bilder und GIFs für README und Wiki neu aufnehmen (deutsch und englisch).
#   [SPRACHEN="de en"] [NUR_GIFS=1] tools/screenshots.sh [AUSGABEORDNER] [--uebernehmen]
# NUR_GIFS=1 setzt die GIFs nur aus den Einzelbildern eines früheren Laufs neu zusammen.
# Spielt tools/screenshots/de.txt und en.txt mit ui-test.py ab (1400 × 900), setzt die GIFs aus den Einzelbildern
# zusammen und legt alles unter <aus>/<sprache>/fertig ab. Mit --uebernehmen werden die fertigen Bilder nach
# assets/screenshots/<sprache>/ kopiert. Braucht die Testkopien „Statische Blockkonstruktion 8549“ und
# private/test-blöcke/panzer und förder (tools/testblaupause.sh; förder-gif legt das Skript daraus an), ImageMagick (convert) und X11. Keine Pfade mit Benutzerordner
# ins Bild: Die Abläufe zeigen die Einstellungen erst ab „Meine DLCs“, die Katalog-Vorschau wird ausgeschnitten.
set -euo pipefail
cd "$(dirname "$0")/.."
OUT="${1:-${TMPDIR:-/tmp}/se-screenshots}"
[ "${1:-}" = "--uebernehmen" ] && OUT="${TMPDIR:-/tmp}/se-screenshots"
TAKE=0
# Förderweg-GIF: Kopie der Förder-Testblaupause, zweiter Block versetzt (damit der Weg Kurven bekommt)
if [ ! -f private/test-blöcke/förder-gif/bp.sbc ] && [ -f private/test-blöcke/förder/bp.sbc ]; then
  mkdir -p private/test-blöcke/förder-gif
  sed 's/<Min x="2" y="0" z="0" \/>/<Min x="-6" y="3" z="4" \/>/' private/test-blöcke/förder/bp.sbc > private/test-blöcke/förder-gif/bp.sbc
fi
for a in "$@"; do [ "$a" = "--uebernehmen" ] && TAKE=1; done

# GIF aus <name>-NN.png: verkleinert auf 60 % (840 × 540), Pause in 1/100 s, längere Pause am Ende. Jedes Bild
# vollständig (ohne „nur Änderungen, Rest durchsichtig“) – manche Vorschauen zeigen sonst weiße Flächen.
gif() {
  local dir="$1" name="$2" delay="$3" crop="${4:-}"
  local frames=("$dir/$name"-[0-9][0-9].png)
  local args=()
  if [ -n "$crop" ]; then args+=(-crop "$crop" +repage); else args+=(-resize 60%); fi
  convert -delay "$delay" "${frames[@]:0:${#frames[@]}-1}" -delay $((delay * 3)) "${frames[-1]}" \
    "${args[@]}" +dither -colors 192 -loop 0 "$dir/fertig/$name.gif"
}

for lang in ${SPRACHEN:-de en}; do
  dir="$OUT/$lang"
  if [ "${NUR_GIFS:-0}" = 1 ]; then
    gif "$dir" schnitt 90; gif "$dir" anleitung 80; gif "$dir" förderweg 110; gif "$dir" katalog-vorschau 25 300x310+1012+160
    [ $TAKE = 1 ] && cp "$dir"/fertig/*.gif "assets/screenshots/$lang/"
    echo "$lang: GIFs neu"; continue
  fi
  mkdir -p "$dir"
  # ohne Einstellungen des letzten Laufs (sonst startet er auf Englisch, ui-test.py wartet auf „Blaupausen“)
  rm -f "$dir"/*.png "$dir/settings.json"
  tools/ui-test.py "tools/screenshots/$lang.txt" --aus "$dir" > "$dir/lauf.log" 2>&1 || { tail -5 "$dir/lauf.log"; exit 1; }
  mkdir -p "$dir/fertig"
  for f in editor physik luft bauanleitung katalog mods einstellungen schnitt; do cp "$dir/$f.png" "$dir/fertig/"; done
  gif "$dir" schnitt 90
  gif "$dir" anleitung 80
  gif "$dir" förderweg 110
  gif "$dir" katalog-vorschau 25 300x310+1012+160
  echo "$lang: $(ls "$dir/fertig" | wc -l) Bilder in $dir/fertig"
  if [ $TAKE = 1 ]; then cp "$dir"/fertig/* "assets/screenshots/$lang/"; echo "$lang: nach assets/screenshots/$lang/ übernommen"; fi
done
